//! BioRNA 数据库迁移工具

use sqlx::postgres::PgPoolOptions;
use std::path::Path;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 初始化日志
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new("info"))
        .with(tracing_subscriber::fmt::layer().pretty())
        .init();

    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://biorna_app:biorna_secure_password_change_me@localhost:5433/biorna".to_string());

    tracing::info!("Connecting to database...");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    tracing::info!("Connected to database");

    // 检查是否有命令行参数
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 && args[1] == "rollback" {
        tracing::info!("Rolling back migrations...");
        rollback_migrations(&pool).await?;
    } else {
        tracing::info!("Running migrations...");
        run_migrations(&pool).await?;
    }

    tracing::info!("Done!");
    Ok(())
}

async fn run_migrations(pool: &sqlx::PgPool) -> Result<(), Box<dyn std::error::Error>> {
    // 读取迁移文件
    let migrations_dir = Path::new("migrations");

    if !migrations_dir.exists() {
        return Err("migrations directory not found".into());
    }

    let mut migration_files: Vec<String> = Vec::new();

    for entry in std::fs::read_dir(migrations_dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.extension().map_or(false, |ext| ext == "sql") {
            if let Some(file_name) = path.file_name().and_then(|f| f.to_str()) {
                migration_files.push(file_name.to_string());
            }
        }
    }

    migration_files.sort();

    tracing::info!("Found {} migration files", migration_files.len());

    // 创建迁移表（如果不存在）
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS _migrations (
            id SERIAL PRIMARY KEY,
            name VARCHAR(255) NOT NULL UNIQUE,
            executed_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 执行迁移
    for file_name in &migration_files {
        let already_executed = sqlx::query!(
            "SELECT EXISTS(SELECT 1 FROM _migrations WHERE name = $1) as exists",
            file_name
        )
        .fetch_one(pool)
        .await?
        .exists
        .unwrap_or(false);

        if already_executed {
            tracing::info!("Skipping {} (already executed)", file_name);
            continue;
        }

        let file_path = migrations_dir.join(file_name);
        let sql = std::fs::read_to_string(&file_path)?;

        tracing::info!("Executing migration: {}", file_name);

        // 分割 SQL 语句（按分号分割，但要忽略注释中的分号）
        let statements: Vec<&str> = sql
            .split(';')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty() && !s.starts_with("--"))
            .collect();

        for statement in statements {
            if !statement.is_empty() {
                sqlx::query(statement).execute(pool).await?;
            }
        }

        // 记录迁移
        sqlx::query!("INSERT INTO _migrations (name) VALUES ($1)", file_name)
            .execute(pool)
            .await?;

        tracing::info!("Migration {} executed successfully", file_name);
    }

    Ok(())
}

async fn rollback_migrations(pool: &sqlx::PgPool) -> Result<(), Box<dyn std::error::Error>> {
    // 获取最后执行的迁移
    let last_migration = sqlx::query!(
        "SELECT name FROM _migrations ORDER BY id DESC LIMIT 1"
    )
    .fetch_optional(pool)
    .await?;

    match last_migration {
        Some(migration) => {
            tracing::info!("Rolling back migration: {}", migration.name);

            // 删除迁移记录
            sqlx::query!("DELETE FROM _migrations WHERE name = $1", migration.name)
                .execute(pool)
                .await?;

            tracing::info!("Migration {} rolled back", migration.name);
            tracing::warn!("Note: This tool does not automatically reverse SQL changes.");
            tracing::warn!("You may need to manually drop/revert the tables.");
        }
        None => {
            tracing::info!("No migrations to rollback");
        }
    }

    Ok(())
}
