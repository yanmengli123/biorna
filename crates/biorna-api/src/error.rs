//! API 错误处理

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("未认证: {0}")]
    Unauthorized(String),

    #[error("无权限")]
    Forbidden,

    #[error("未找到: {0}")]
    NotFound(String),

    #[error("参数错误: {0}")]
    Validation(String),

    #[error("冲突: {0}")]
    Conflict(String),

    #[error("数据库错误: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Redis 错误: {0}")]
    Redis(#[from] redis::RedisError),

    #[error("内部错误: {0}")]
    Internal(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_code, message) = match &self {
            ApiError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, "UNAUTHORIZED", msg.clone()),
            ApiError::Forbidden => (StatusCode::FORBIDDEN, "FORBIDDEN", "无权限访问".to_string()),
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, "NOT_FOUND", msg.clone()),
            ApiError::Validation(msg) => (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", msg.clone()),
            ApiError::Conflict(msg) => (StatusCode::CONFLICT, "CONFLICT", msg.clone()),
            ApiError::Database(e) => {
                tracing::error!("Database error: {:?}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "DATABASE_ERROR", "数据库错误".to_string())
            }
            ApiError::Redis(e) => {
                tracing::error!("Redis error: {:?}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "REDIS_ERROR", "缓存错误".to_string())
            }
            ApiError::Internal(msg) => {
                tracing::error!("Internal error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR", "内部错误".to_string())
            }
        };

        let request_id = Uuid::new_v4().to_string();

        let body = json!({
            "error": message,
            "code": error_code,
            "request_id": request_id,
        });

        (status, Json(body)).into_response()
    }
}

impl From<biorna_core::CoreError> for ApiError {
    fn from(err: biorna_core::CoreError) -> Self {
        match err {
            biorna_core::CoreError::Database(e) => ApiError::Database(e),
            biorna_core::CoreError::Redis(e) => ApiError::Redis(e),
            biorna_core::CoreError::Storage(msg) => ApiError::Internal(msg),
            biorna_core::CoreError::Auth(msg) => ApiError::Unauthorized(msg),
            biorna_core::CoreError::Validation(msg) => ApiError::Validation(msg),
            biorna_core::CoreError::NotFound(msg) => ApiError::NotFound(msg),
            biorna_core::CoreError::Internal(msg) => ApiError::Internal(msg),
        }
    }
}
