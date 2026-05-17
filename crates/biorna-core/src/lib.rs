//! BioRNA 核心库
//!
//! 提供共享的数据模型、队列、存储、认证等核心功能

pub mod auth;
pub mod bio;
pub mod config;
pub mod db;
pub mod queue;
pub mod storage;

pub use config::AppConfig;
pub use db::models;

/// 核心错误类型
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("数据库错误: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Redis 错误: {0}")]
    Redis(#[from] redis::RedisError),

    #[error("存储错误: {0}")]
    Storage(String),

    #[error("认证错误: {0}")]
    Auth(String),

    #[error("验证错误: {0}")]
    Validation(String),

    #[error("未找到: {0}")]
    NotFound(String),

    #[error("内部错误: {0}")]
    Internal(String),
}

impl CoreError {
    pub fn status_code(&self) -> u16 {
        match self {
            CoreError::Database(_) => 500,
            CoreError::Redis(_) => 500,
            CoreError::Storage(_) => 500,
            CoreError::Auth(_) => 401,
            CoreError::Validation(_) => 400,
            CoreError::NotFound(_) => 404,
            CoreError::Internal(_) => 500,
        }
    }

    pub fn error_code(&self) -> &'static str {
        match self {
            CoreError::Database(_) => "DATABASE_ERROR",
            CoreError::Redis(_) => "REDIS_ERROR",
            CoreError::Storage(_) => "STORAGE_ERROR",
            CoreError::Auth(_) => "AUTH_ERROR",
            CoreError::Validation(_) => "VALIDATION_ERROR",
            CoreError::NotFound(_) => "NOT_FOUND",
            CoreError::Internal(_) => "INTERNAL_ERROR",
        }
    }
}

pub type CoreResult<T> = Result<T, CoreError>;
