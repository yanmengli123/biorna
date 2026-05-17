//! Axum Router 构建

use axum::{
    middleware as axum_middleware,
    routing::{delete, get, post, put},
    Router,
};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::middleware::{auth, request_id};
use crate::routes;
use crate::AppState;

pub fn create_router(state: Arc<AppState>) -> Router {
    // CORS 配置
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // 公开路由（不需要认证）
    let public_routes = Router::new()
        .route("/api/health", get(routes::health::health_check))
        .route("/api/auth/register", post(routes::auth::register))
        .route("/api/auth/login", post(routes::auth::login))
        .route("/api/auth/refresh", post(routes::auth::refresh));

    // 需要认证的路由
    let protected_routes = Router::new()
        // 项目路由
        .route("/api/projects", get(routes::projects::list_projects))
        .route("/api/projects", post(routes::projects::create_project))
        .route("/api/projects/:id", get(routes::projects::get_project))
        .route("/api/projects/:id", put(routes::projects::update_project))
        .route("/api/projects/:id", delete(routes::projects::delete_project))
        .route("/api/projects/:id/samples", post(routes::projects::create_sample))
        .route("/api/projects/:id/samples", get(routes::projects::list_samples))
        // 文件路由
        .route("/api/files", get(routes::files::list_files))
        .route("/api/files/upload", post(routes::files::upload_file))
        .route("/api/files/:id", get(routes::files::get_file))
        .route("/api/files/:id", delete(routes::files::delete_file))
        .route("/api/files/:id/download", get(routes::files::download_file))
        // 分析路由
        .route("/api/analyses", get(routes::analyses::list_analyses))
        .route("/api/analyses", post(routes::analyses::create_analysis))
        .route("/api/analyses/:id", get(routes::analyses::get_analysis))
        .route("/api/analyses/:id/cancel", post(routes::analyses::cancel_analysis))
        .route("/api/analyses/:id/events", get(routes::analyses::list_events))
        .route("/api/analyses/:id/qc-result", get(routes::analyses::get_qc_result))
        .route("/api/analyses/:id/kmer-result", get(routes::analyses::get_kmer_result))
        // WebSocket 路由
        .route("/api/ws/analysis/:id", get(routes::ws::ws_handler))
        // 用户路由
        .route("/api/users/me", get(routes::users::get_current_user))
        .route("/api/users/stats", get(routes::users::get_user_stats))
        // 应用认证中间件
        .route_layer(axum_middleware::from_fn_with_state(
            state.clone(),
            auth::require_auth,
        ));

    // 组合所有路由
    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .layer(axum_middleware::from_fn(request_id::add_request_id))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
