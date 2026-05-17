//! 进度上报器

use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

use biorna_core::queue::RedisQueue;

#[derive(Clone)]
pub struct ProgressReporter {
    redis: Arc<Mutex<RedisQueue>>,
    analysis_id: Uuid,
}

impl ProgressReporter {
    pub fn new(redis: Arc<Mutex<RedisQueue>>, analysis_id: Uuid) -> Self {
        Self { redis, analysis_id }
    }

    pub async fn report(&self, progress: f32, message: &str) -> Result<(), String> {
        let mut redis = self.redis.lock().await;
        redis
            .publish_progress(self.analysis_id, progress, message)
            .await
            .map_err(|e| format!("发布进度失败: {}", e))?;

        Ok(())
    }

    pub async fn report_and_update_db(
        &self,
        db: &sqlx::PgPool,
        progress: f32,
        message: &str,
    ) -> Result<(), String> {
        // 更新数据库
        biorna_core::db::analysis_repo::AnalysisRepository::new(db.clone())
            .update_progress(self.analysis_id, progress, Some(message))
            .await
            .map_err(|e| format!("更新进度失败: {}", e))?;

        // 发布到 Redis
        self.report(progress, message).await?;

        Ok(())
    }
}
