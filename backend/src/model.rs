use serde::Serialize;

/// GitHub 用户基本信息（来自 REST /users/{login}）
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserInfo {
    pub login: String,
    pub name: Option<String>,
    pub avatar_url: String,
    pub html_url: String,
    pub created_at: String,
}

/// 单个仓库的静态信息（来自 GraphQL repository 节点）
#[derive(Clone)]
pub struct RepoInfo {
    pub name_with_owner: String,
    pub url: String,
    pub stars: i64,
    pub is_fork: bool,
    pub language: Option<String>,
    pub description: Option<String>,
}

/// 某年对该仓库的贡献次数
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct YearCount {
    pub year: i32,
    pub count: i64,
}

/// 聚合后的仓库：跨年份合并的查询结果行
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoAgg {
    pub name_with_owner: String,
    pub url: String,
    pub stars: i64,
    pub is_fork: bool,
    pub language: Option<String>,
    pub description: Option<String>,
    pub years: Vec<YearCount>,
    pub total: i64,
}

/// GET /api/contributions/{username} 的响应体
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponse {
    pub user: UserInfo,
    pub repos: Vec<RepoAgg>,
    pub warnings: Vec<String>,
}
