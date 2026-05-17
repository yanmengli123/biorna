//! BioRNA 分析 Worker 入口

use biorna_core::config::AppConfig;
use biorna_core::db;
use biorna_core::queue::RedisQueue;
use biorna_core::storage::MinioStorage;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod dispatcher;
mod engines;
mod executor;
mod progress;

pub struct WorkerState {
    pub config: AppConfig,
    pub db: sqlx::PgPool,
    pub redis: Arc<Mutex<RedisQueue>>,
    pub storage: MinioStorage,
    pub worker_id: String,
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

    tracing::info!("Starting BioRNA Worker...");
    tracing::info!("Worker ID: {}", config.worker.id);
    tracing::info!("Concurrency: {}", config.worker.concurrency);

    // 初始化数据库连接池
    let db_pool = db::create_pool(&config.database_url, 10)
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

    // 创建 Worker 状态
    let state = Arc::new(WorkerState {
        config: config.clone(),
        db: db_pool,
        redis: Arc::new(Mutex::new(redis_queue)),
        storage,
        worker_id: config.worker.id.clone(),
    });

    // 创建临时目录
    tokio::fs::create_dir_all(&config.upload.temp_dir)
        .await
        .expect("Failed to create temp directory");

    // 启动 Worker 任务
    let concurrency = config.worker.concurrency;
    let mut handles = Vec::with_capacity(concurrency);

    for i in 0..concurrency {
        let state = state.clone();
        let consumer_name = format!("{}-{}", config.worker.id, i);

        let handle = tokio::spawn(async move {
            tracing::info!("Starting worker consumer: {}", consumer_name);
            dispatcher::dispatch_loop(state, &consumer_name).await;
        });

        handles.push(handle);
    }

    tracing::info!("All {} workers started", concurrency);

    // 等待所有 Worker 完成
    for handle in handles {
        if let Err(e) = handle.await {
            tracing::error!("Worker task panicked: {}", e);
        }
    }

    Ok(())
}
