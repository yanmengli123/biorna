//! BioRNA Web API 服务入口

use axum::Router;
use biorna_core::config::AppConfig;
use biorna_core::db;
use biorna_core::queue::RedisQueue;
use biorna_core::storage::MinioStorage;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod app;
mod error;
mod middleware;
mod routes;

/// 应用状态
pub struct AppState {
    pub config: AppConfig,
    pub db: sqlx::PgPool,
    pub redis: Arc<tokio::sync::Mutex<RedisQueue>>,
    pub storage: MinioStorage,
    pub jwt_service: biorna_core::auth::JwtService,
    pub password_service: biorna_core::auth::PasswordService,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = AppConfig::from_env().expect("Failed to load config");

    // 初始化日志
    match config.log.format {
        biorna_core::config::LogFormat::Json => {
            tracing_subscriber::registry()
                .with(tracing_subscriber::EnvFilter::new(&config.log.level))
                .with(tracing_subscriber::fmt::layer().json())
                .init();
        }
        biorna_core::config::LogFormat::Pretty => {
            tracing_subscriber::registry()
                .with(tracing_subscriber::EnvFilter::new(&config.log.level))
                .with(tracing_subscriber::fmt::layer().pretty())
                .init();
        }
    }

    tracing::info!("Starting BioRNA API server...");
    tracing::info!("Config: {}", config);

    // 初始化数据库连接池
    let db_pool = db::create_pool(&config.database_url, 20)
        .await
        .expect("Failed to create database pool");

    db::test_connection(&db_pool)
        .await
        .expect("Failed to connect to database");

    tracing::info!("Database connected");

    // 初始化 Redis 队列
    let redis_queue = RedisQueue::new(
        &config.redis_url,
        "biorna:task_queue",
        "biorna_workers",
    )
    .await
    .expect("Failed to connect to Redis");

    tracing::info!("Redis connected");

    // 初始化 MinIO 存储
    let storage = MinioStorage::new(
        &config.minio.endpoint,
        &config.minio.access_key,
        &config.minio.secret_key,
        &config.minio.bucket,
        &config.minio.region,
    )
    .expect("Failed to initialize MinIO storage");

    tracing::info!("MinIO storage initialized");

    // 初始化认证服务
    let jwt_service = biorna_core::auth::JwtService::new(
        &config.jwt.secret,
        config.jwt.access_token_expiry,
        config.jwt.refresh_token_expiry,
    );

    let password_service = biorna_core::auth::PasswordService::new();

    // 创建应用状态
    let state = Arc::new(AppState {
        config: config.clone(),
        db: db_pool,
        redis: Arc::new(tokio::sync::Mutex::new(redis_queue)),
        storage,
        jwt_service,
        password_service,
    });

    // 构建路由
    let app = app::create_router(state.clone());

    // 启动服务器
    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = TcpListener::bind(&addr).await?;

    tracing::info!("Server listening on {}", addr);

    axum::serve(listener, app)
        .await
        .expect("Server failed");

    Ok(())
}
