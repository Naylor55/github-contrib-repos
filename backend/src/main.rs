mod github;
mod model;

use std::{env, sync::Arc};

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json, Response},
    routing::get,
    Router,
};
use tower_http::cors::CorsLayer;

use github::{collect_repos, build_year_ranges, GhError, GithubClient};
use model::ApiResponse;

/// 全局共享状态：复用的 HTTP 客户端 + 默认 token（来自环境变量）
#[derive(Clone)]
struct AppState {
    client: Arc<GithubClient>,
    default_token: String,
}

#[tokio::main]
async fn main() {
    let token = env::var("GITHUB_TOKEN").unwrap_or_default();
    let state = AppState {
        client: Arc::new(GithubClient::new(token.clone())),
        default_token: token,
    };

    // 前后端彻底分离：放开 CORS（含自定义头 X-GitHub-Token），前端可部署到任意静态托管
    let app = Router::new()
        .route("/api/contributions/{username}", get(contributions))
        .layer(CorsLayer::permissive())
        .with_state(state);

    // 端口：优先读取 PORT 环境变量（Render 等平台注入，默认 10000），本地默认 8080
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("无法绑定 {addr}: {e}"));
    println!("后端已启动: http://{addr}");
    axum::serve(listener, app).await.expect("服务异常退出");
}

/// GET /api/contributions/{username} → 用户作为 contributor 的仓库列表
/// token 来源优先级：请求头 X-GitHub-Token（页面输入）> 环境变量 GITHUB_TOKEN
async fn contributions(
    State(state): State<AppState>,
    Path(username): Path<String>,
    headers: HeaderMap,
) -> Result<Json<ApiResponse>, AppError> {
    let header_token = headers
        .get("x-github-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .trim()
        .to_string();
    let token = if header_token.is_empty() {
        state.default_token.clone()
    } else {
        header_token
    };
    let client = Arc::new(state.client.with_token(token));
    let user = client.fetch_user_info(&username).await?;
    let ranges = build_year_ranges(&user.created_at);
    let (repos, warnings) = collect_repos(client, user.login.clone(), ranges).await?;
    Ok(Json(ApiResponse {
        user,
        repos,
        warnings,
    }))
}

/// 把 GitHub 侧错误映射为带 JSON body 的 HTTP 响应
struct AppError(GhError);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match &self.0 {
            GhError::NotFound(m) => (StatusCode::NOT_FOUND, m.clone()),
            GhError::Auth(m) => (StatusCode::SERVICE_UNAVAILABLE, m.clone()),
            GhError::Upstream(m) => (StatusCode::BAD_GATEWAY, m.clone()),
        };
        (status, Json(serde_json::json!({ "error": msg }))).into_response()
    }
}

impl From<GhError> for AppError {
    fn from(e: GhError) -> Self {
        AppError(e)
    }
}
