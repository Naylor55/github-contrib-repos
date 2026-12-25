use std::collections::HashMap;
use std::sync::Arc;

use serde_json::json;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::model::*;

/// 统一错误分类，handler 会映射为不同的 HTTP 状态码
#[derive(Debug)]
pub enum GhError {
    /// 用户不存在 → 404
    NotFound(String),
    /// token 未配置或无效 → 503
    Auth(String),
    /// GitHub 侧异常 → 502
    Upstream(String),
}

/// 一次年份区间的查询计划
pub struct YearRange {
    pub year: i32,
    pub from: String,
    pub to: String,
}

/// 单年查询返回的一条贡献记录
pub struct YearRepo {
    pub contributions_count: i64,
    pub repository: Option<RepoInfo>,
}

/// REST /users/{login} 的反序列化结构（只取需要的字段）
#[derive(serde::Deserialize)]
struct GhUser {
    login: String,
    name: Option<String>,
    avatar_url: String,
    html_url: String,
    created_at: String,
}

pub struct GithubClient {
    http: reqwest::Client,
    token: String,
}

impl GithubClient {
    pub fn new(token: String) -> Self {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("构建 HTTP 客户端失败");
        Self { http, token }
    }

    /// 派生一个复用同一 HTTP 连接池、但使用指定 token 的客户端（用于按请求传入 token）
    pub fn with_token(&self, token: String) -> Self {
        Self {
            http: self.http.clone(),
            token,
        }
    }

    /// 查询用户基本信息，兼做存在性校验
    pub async fn fetch_user_info(&self, login: &str) -> Result<UserInfo, GhError> {
        if self.token.is_empty() {
            return Err(GhError::Auth(
                "未提供 GitHub token：请在后端配置 GITHUB_TOKEN 环境变量，或在页面顶部的 Token 输入框中填写"
                    .into(),
            ));
        }
        let resp = self
            .http
            .get(format!("https://api.github.com/users/{login}"))
            .bearer_auth(&self.token)
            .header("User-Agent", "github-contrib-repos")
            .send()
            .await
            .map_err(|e| GhError::Upstream(format!("请求 GitHub 失败: {e}")))?;
        let status = resp.status();
        match status.as_u16() {
            200 => {}
            404 => return Err(GhError::NotFound(format!("GitHub 用户 {login} 不存在"))),
            401 | 403 => {
                return Err(GhError::Auth("GITHUB_TOKEN 无效或无权限访问 GitHub API".into()))
            }
            _ => return Err(GhError::Upstream(format!("GitHub API 返回 {status}"))),
        }
        let u: GhUser = resp
            .json()
            .await
            .map_err(|e| GhError::Upstream(format!("解析用户信息失败: {e}")))?;
        Ok(UserInfo {
            login: u.login,
            name: u.name,
            avatar_url: u.avatar_url,
            html_url: u.html_url,
            created_at: u.created_at,
        })
    }

    /// 查询单个年份区间内用户有 commit 的仓库列表
    async fn fetch_year_repos(&self, login: &str, range: &YearRange) -> Result<Vec<YearRepo>, GhError> {
        // GraphQL 的 from/to 最大跨度为一年，因此按年切分逐段查询
        // 注意：CommitContributionsByRepository 上没有数量字段，次数在 contributions.totalCount
        let query = r#"query($login: String!, $from: DateTime!, $to: DateTime!) {
  user(login: $login) {
    contributionsCollection(from: $from, to: $to) {
      commitContributionsByRepository(maxRepositories: 100) {
        contributions { totalCount }
        repository { nameWithOwner url isFork stargazerCount description primaryLanguage { name } }
      }
    }
  }
}"#;
        let resp = self
            .http
            .post("https://api.github.com/graphql")
            .bearer_auth(&self.token)
            .header("User-Agent", "github-contrib-repos")
            .json(&json!({
                "query": query,
                "variables": { "login": login, "from": range.from, "to": range.to }
            }))
            .send()
            .await
            .map_err(|e| GhError::Upstream(format!("请求 GitHub GraphQL 失败: {e}")))?;
        let status = resp.status();
        if status.as_u16() == 401 || status.as_u16() == 403 {
            return Err(GhError::Auth("GITHUB_TOKEN 无效或无权限访问 GitHub API".into()));
        }
        if !status.is_success() {
            return Err(GhError::Upstream(format!("GitHub GraphQL 返回 {status}")));
        }
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| GhError::Upstream(format!("解析 GraphQL 响应失败: {e}")))?;
        if let Some(errs) = body["errors"].as_array() {
            let msg = errs
                .iter()
                .filter_map(|e| e["message"].as_str())
                .collect::<Vec<_>>()
                .join("; ");
            return Err(GhError::Upstream(format!("GraphQL 错误: {msg}")));
        }
        let list = body["data"]["user"]["contributionsCollection"]
            ["commitContributionsByRepository"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let mut out = Vec::with_capacity(list.len());
        for item in list {
            let count = item["contributions"]["totalCount"].as_i64().unwrap_or(0);
            let r = &item["repository"];
            let repository = if r.is_null() {
                None
            } else {
                Some(RepoInfo {
                    name_with_owner: r["nameWithOwner"].as_str().unwrap_or_default().to_string(),
                    url: r["url"].as_str().unwrap_or_default().to_string(),
                    stars: r["stargazerCount"].as_i64().unwrap_or(0),
                    is_fork: r["isFork"].as_bool().unwrap_or(false),
                    language: r["primaryLanguage"]["name"].as_str().map(String::from),
                    description: r["description"].as_str().map(String::from),
                })
            };
            out.push(YearRepo {
                contributions_count: count,
                repository,
            });
        }
        Ok(out)
    }
}

/// 并发逐年查询并聚合去重，返回按总贡献数降序的仓库列表与警告信息
pub async fn collect_repos(
    client: Arc<GithubClient>,
    login: String,
    ranges: Vec<YearRange>,
) -> Result<(Vec<RepoAgg>, Vec<String>), GhError> {
    // 限并发 4，避免触发 GitHub 的 secondary rate limit
    let sem = Arc::new(Semaphore::new(4));
    let mut set: JoinSet<Result<(YearRange, Vec<YearRepo>), GhError>> = JoinSet::new();
    for range in ranges {
        let permit_fut = sem.clone().acquire_owned();
        let client = client.clone();
        let login = login.clone();
        set.spawn(async move {
            let _permit = permit_fut.await;
            let repos = client.fetch_year_repos(&login, &range).await?;
            Ok((range, repos))
        });
    }

    let mut map: HashMap<String, RepoAgg> = HashMap::new();
    let mut warnings = Vec::new();
    while let Some(joined) = set.join_next().await {
        let (range, repos) = joined.expect("年份查询任务 panic")?;
        // 单年最多返回 100 个仓库，命中上限则该年数据可能被截断
        if repos.len() >= 100 {
            warnings.push(format!(
                "{} 年命中单年 100 仓库上限，该年数据可能被截断",
                range.year
            ));
        }
        for yr in repos {
            let Some(repo) = yr.repository else { continue };
            let agg = map
                .entry(repo.name_with_owner.clone())
                .or_insert_with(|| RepoAgg {
                    name_with_owner: repo.name_with_owner.clone(),
                    url: repo.url.clone(),
                    stars: repo.stars,
                    is_fork: repo.is_fork,
                    language: repo.language.clone(),
                    description: repo.description.clone(),
                    years: Vec::new(),
                    total: 0,
                });
            // star 数以最新一次查询为准
            agg.stars = repo.stars;
            agg.years.push(YearCount {
                year: range.year,
                count: yr.contributions_count,
            });
            agg.total += yr.contributions_count;
        }
    }

    let mut repos: Vec<RepoAgg> = map.into_values().collect();
    repos.sort_by(|a, b| b.total.cmp(&a.total).then(a.name_with_owner.cmp(&b.name_with_owner)));
    Ok((repos, warnings))
}

/// 根据账号创建时间生成年份查询区间（首段从创建日起，末段到当前时间）
pub fn build_year_ranges(created_at: &str) -> Vec<YearRange> {
    let Some((cy, cm, cd)) = parse_ymd(created_at) else {
        return Vec::new();
    };
    let (ny, nm, nd) = now_ymd();
    let mut out = Vec::new();
    for y in cy..=ny {
        let from = if y == cy {
            format!("{cy:04}-{cm:02}-{cd:02}T00:00:00Z")
        } else {
            format!("{y:04}-01-01T00:00:00Z")
        };
        let to = if y == ny {
            format!("{ny:04}-{nm:02}-{nd:02}T00:00:00Z")
        } else {
            format!("{:04}-01-01T00:00:00Z", y + 1)
        };
        if from < to {
            out.push(YearRange { year: y, from, to });
        }
    }
    out
}

/// 解析 ISO8601 日期前缀 "YYYY-MM-DD"
fn parse_ymd(s: &str) -> Option<(i32, u32, u32)> {
    let s = s.get(0..10)?;
    let mut it = s.split('-');
    let y = it.next()?.parse().ok()?;
    let m = it.next()?.parse().ok()?;
    let d = it.next()?.parse().ok()?;
    Some((y, m, d))
}

/// 当前本地日期（不引入 chrono，直接换算 unix 时间戳）
fn now_ymd() -> (i32, u32, u32) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("系统时钟异常")
        .as_secs() as i64;
    civil_from_unix(secs)
}

/// unix 秒 → 公历日期（Howard Hinnant 的 civil_from_days 算法）
fn civil_from_unix(secs: i64) -> (i32, u32, u32) {
    let days = secs.div_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe.div_euclid(1460) - doe.div_euclid(36524) + doe.div_euclid(146096)) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe.div_euclid(4) - yoe.div_euclid(100));
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year as i32, m as u32, d as u32)
}
