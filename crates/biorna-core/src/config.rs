//! 应用配置模块

use std::env;

/// 应用配置
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub redis_url: String,
    pub minio: MinioConfig,
    pub jwt: JwtConfig,
    pub server: ServerConfig,
    pub worker: WorkerConfig,
    pub upload: UploadConfig,
    pub log: LogConfig,
}

#[derive(Debug, Clone)]
pub struct MinioConfig {
    pub endpoint: String,
    pub access_key: String,
    pub secret_key: String,
    pub bucket: String,
    pub region: String,
}

#[derive(Debug, Clone)]
pub struct JwtConfig {
    pub secret: String,
    pub access_token_expiry: u64,
    pub refresh_token_expiry: u64,
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: usize,
}

#[derive(Debug, Clone)]
pub struct WorkerConfig {
    pub id: String,
    pub concurrency: usize,
    pub max_memory_mb: usize,
}

#[derive(Debug, Clone)]
pub struct UploadConfig {
    pub max_size_mb: u64,
    pub chunk_size_mb: u64,
    pub temp_dir: String,
}

#[derive(Debug, Clone)]
pub struct LogConfig {
    pub level: String,
    pub format: LogFormat,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LogFormat {
    Json,
    Pretty,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        dotenvy::dotenv().ok();

        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://biorna_app:biorna_secure_password_change_me@localhost:5433/biorna".to_string());

        let redis_url = env::var("REDIS_URL")
            .unwrap_or_else(|_| "redis://:biorna_redis_pass@localhost:6380".to_string());

        let minio = MinioConfig {
            endpoint: env::var("MINIO_ENDPOINT").unwrap_or_else(|_| "http://localhost:9002".to_string()),
            access_key: env::var("MINIO_ACCESS_KEY").unwrap_or_else(|_| "biorna_admin".to_string()),
            secret_key: env::var("MINIO_SECRET_KEY").unwrap_or_else(|_| "biorna_minio_pass".to_string()),
            bucket: env::var("MINIO_BUCKET").unwrap_or_else(|_| "biorna-files".to_string()),
            region: env::var("MINIO_REGION").unwrap_or_else(|_| "us-east-1".to_string()),
        };

        let jwt = JwtConfig {
            secret: env::var("JWT_SECRET").unwrap_or_else(|_| "change-me-to-a-random-256-bit-secret".to_string()),
            access_token_expiry: env::var("JWT_ACCESS_TOKEN_EXPIRY").unwrap_or_else(|_| "3600".to_string()).parse().unwrap_or(3600),
            refresh_token_expiry: env::var("JWT_REFRESH_TOKEN_EXPIRY").unwrap_or_else(|_| "2592000".to_string()).parse().unwrap_or(2592000),
        };

        let server = ServerConfig {
            host: env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("SERVER_PORT").unwrap_or_else(|_| "8000".to_string()).parse().unwrap_or(8000),
            workers: env::var("SERVER_WORKERS").unwrap_or_else(|_| "4".to_string()).parse().unwrap_or(4),
        };

        let worker = WorkerConfig {
            id: env::var("WORKER_ID").unwrap_or_else(|_| "worker-1".to_string()),
            concurrency: env::var("WORKER_CONCURRENCY").unwrap_or_else(|_| "4".to_string()).parse().unwrap_or(4),
            max_memory_mb: env::var("WORKER_MAX_MEMORY_MB").unwrap_or_else(|_| "4096".to_string()).parse().unwrap_or(4096),
        };

        let upload = UploadConfig {
            max_size_mb: env::var("UPLOAD_MAX_SIZE_MB").unwrap_or_else(|_| "51200".to_string()).parse().unwrap_or(51200),
            chunk_size_mb: env::var("UPLOAD_CHUNK_SIZE_MB").unwrap_or_else(|_| "100".to_string()).parse().unwrap_or(100),
            temp_dir: env::var("UPLOAD_TEMP_DIR").unwrap_or_else(|_| "/tmp/biorna-uploads".to_string()),
        };

        let log = LogConfig {
            level: env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
            format: match env::var("LOG_FORMAT").as_deref() {
                Ok("json") => LogFormat::Json,
                _ => LogFormat::Pretty,
            },
        };

        Ok(AppConfig {
            database_url,
            redis_url,
            minio,
            jwt,
            server,
            worker,
            upload,
            log,
        })
    }
}
