//! 分析任务仓库模块

use sqlx::PgPool;
use uuid::Uuid;

use super::models::{Analysis, AnalysisEvent, KmerResult, QcResult};

pub struct AnalysisRepository {
    pool: PgPool,
}

impl AnalysisRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        project_id: Option<Uuid>,
        analysis_type: &str,
        name: Option<&str>,
        input_file_ids: &[Uuid],
        parameters: serde_json::Value,
        priority: i32,
    ) -> Result<Analysis, sqlx::Error> {
        let analysis = sqlx::query_as!(
            Analysis,
            r#"
            INSERT INTO analyses (user_id, project_id, analysis_type, name, input_file_ids, parameters, priority)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id, project_id, user_id, analysis_type, name, input_file_ids,
                      parameters, status, progress, progress_message, result_summary,
                      result_files, error_message, worker_id, started_at, completed_at,
                      cpu_time_ms, memory_peak_mb, priority, retry_count, max_retries,
                      created_at, updated_at
            "#,
            user_id,
            project_id,
            analysis_type,
            name,
            input_file_ids,
            parameters,
            priority
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(analysis)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Analysis>, sqlx::Error> {
        let analysis = sqlx::query_as!(
            Analysis,
            r#"
            SELECT id, project_id, user_id, analysis_type, name, input_file_ids,
                   parameters, status, progress, progress_message, result_summary,
                   result_files, error_message, worker_id, started_at, completed_at,
                   cpu_time_ms, memory_peak_mb, priority, retry_count, max_retries,
                   created_at, updated_at
            FROM analyses
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(analysis)
    }

    pub async fn list_by_user(
        &self,
        user_id: Uuid,
        status: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Analysis>, sqlx::Error> {
        let analyses = sqlx::query_as!(
            Analysis,
            r#"
            SELECT id, project_id, user_id, analysis_type, name, input_file_ids,
                   parameters, status, progress, progress_message, result_summary,
                   result_files, error_message, worker_id, started_at, completed_at,
                   cpu_time_ms, memory_peak_mb, priority, retry_count, max_retries,
                   created_at, updated_at
            FROM analyses
            WHERE user_id = $1
              AND ($2::text IS NULL OR status = $2)
            ORDER BY created_at DESC
            LIMIT $3 OFFSET $4
            "#,
            user_id,
            status,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(analyses)
    }

    pub async fn list_by_project(&self, project_id: Uuid, limit: i64, offset: i64) -> Result<Vec<Analysis>, sqlx::Error> {
        let analyses = sqlx::query_as!(
            Analysis,
            r#"
            SELECT id, project_id, user_id, analysis_type, name, input_file_ids,
                   parameters, status, progress, progress_message, result_summary,
                   result_files, error_message, worker_id, started_at, completed_at,
                   cpu_time_ms, memory_peak_mb, priority, retry_count, max_retries,
                   created_at, updated_at
            FROM analyses
            WHERE project_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            project_id,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(analyses)
    }

    pub async fn update_status(&self, id: Uuid, status: &str) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE analyses SET status = $1, updated_at = NOW() WHERE id = $2", status, id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn update_progress(&self, id: Uuid, progress: f32, message: Option<&str>) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            UPDATE analyses
            SET progress = $1, progress_message = $2, updated_at = NOW()
            WHERE id = $3
            "#,
            progress,
            message,
            id
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn set_result(&self, id: Uuid, summary: serde_json::Value, files: serde_json::Value) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            UPDATE analyses
            SET status = 'completed',
                result_summary = $1,
                result_files = $2,
                completed_at = NOW(),
                progress = 1.0,
                updated_at = NOW()
            WHERE id = $3
            "#,
            summary,
            files,
            id
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn set_error(&self, id: Uuid, error_message: &str) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            UPDATE analyses
            SET status = 'failed',
                error_message = $1,
                completed_at = NOW(),
                updated_at = NOW()
            WHERE id = $2
            "#,
            error_message,
            id
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn start_execution(&self, id: Uuid, worker_id: &str) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            UPDATE analyses
            SET status = 'running',
                worker_id = $1,
                started_at = NOW(),
                updated_at = NOW()
            WHERE id = $2
            "#,
            worker_id,
            id
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn increment_retry(&self, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE analyses SET retry_count = retry_count + 1, updated_at = NOW() WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn add_event(
        &self,
        analysis_id: Uuid,
        event_type: &str,
        message: Option<&str>,
        metadata: serde_json::Value,
    ) -> Result<AnalysisEvent, sqlx::Error> {
        let event = sqlx::query_as!(
            AnalysisEvent,
            r#"
            INSERT INTO analysis_events (analysis_id, event_type, message, metadata)
            VALUES ($1, $2, $3, $4)
            RETURNING id, analysis_id, event_type, message, metadata, created_at
            "#,
            analysis_id,
            event_type,
            message,
            metadata
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(event)
    }

    pub async fn list_events(&self, analysis_id: Uuid, limit: i64) -> Result<Vec<AnalysisEvent>, sqlx::Error> {
        let events = sqlx::query_as!(
            AnalysisEvent,
            r#"
            SELECT id, analysis_id, event_type, message, metadata, created_at
            FROM analysis_events
            WHERE analysis_id = $1
            ORDER BY created_at DESC
            LIMIT $2
            "#,
            analysis_id,
            limit
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(events)
    }

    pub async fn claim_pending_task(&self, worker_id: &str) -> Result<Option<Analysis>, sqlx::Error> {
        let analysis = sqlx::query_as!(
            Analysis,
            r#"
            UPDATE analyses
            SET status = 'running',
                worker_id = $1,
                started_at = NOW(),
                updated_at = NOW()
            WHERE id = (
                SELECT id
                FROM analyses
                WHERE status = 'pending'
                ORDER BY priority DESC, created_at ASC
                LIMIT 1
                FOR UPDATE SKIP LOCKED
            )
            RETURNING id, project_id, user_id, analysis_type, name, input_file_ids,
                      parameters, status, progress, progress_message, result_summary,
                      result_files, error_message, worker_id, started_at, completed_at,
                      cpu_time_ms, memory_peak_mb, priority, retry_count, max_retries,
                      created_at, updated_at
            "#,
            worker_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(analysis)
    }

    pub async fn get_user_stats(&self, user_id: Uuid) -> Result<UserAnalysisStats, sqlx::Error> {
        let stats = sqlx::query!(
            r#"
            SELECT
                COUNT(*) as "total!",
                COUNT(*) FILTER (WHERE status = 'pending') as "pending!",
                COUNT(*) FILTER (WHERE status = 'running') as "running!",
                COUNT(*) FILTER (WHERE status = 'completed') as "completed!",
                COUNT(*) FILTER (WHERE status = 'failed') as "failed!"
            FROM analyses
            WHERE user_id = $1
            "#,
            user_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(UserAnalysisStats {
            total: stats.total,
            pending: stats.pending,
            running: stats.running,
            completed: stats.completed,
            failed: stats.failed,
        })
    }

    /// 插入 QC 分析结果
    pub async fn insert_qc_result(
        &self,
        analysis_id: Uuid,
        total_reads: i64,
        total_bases: i64,
        gc_content: f32,
        avg_read_length: f32,
        n_content: Option<f32>,
        quality_data: serde_json::Value,
    ) -> Result<QcResult, sqlx::Error> {
        let result = sqlx::query_as!(
            QcResult,
            r#"
            INSERT INTO qc_results (analysis_id, total_reads, total_bases, gc_content, avg_read_length, n_content, quality_data)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id, analysis_id, total_reads, total_bases, gc_content, avg_read_length, n_content, quality_data, created_at
            "#,
            analysis_id,
            total_reads,
            total_bases,
            gc_content,
            avg_read_length,
            n_content,
            quality_data
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(result)
    }

    /// 插入 K-mer 分析结果
    pub async fn insert_kmer_result(
        &self,
        analysis_id: Uuid,
        k_value: i32,
        total_kmers: i64,
        unique_kmers: i64,
        top_kmers: serde_json::Value,
        abundance_dist: serde_json::Value,
    ) -> Result<KmerResult, sqlx::Error> {
        let result = sqlx::query_as!(
            KmerResult,
            r#"
            INSERT INTO kmer_results (analysis_id, k_value, total_kmers, unique_kmers, top_kmers, abundance_dist)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id, analysis_id, k_value, total_kmers, unique_kmers, top_kmers, abundance_dist, gc_distribution, created_at
            "#,
            analysis_id,
            k_value,
            total_kmers,
            unique_kmers,
            top_kmers,
            abundance_dist
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(result)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UserAnalysisStats {
    pub total: i64,
    pub pending: i64,
    pub running: i64,
    pub completed: i64,
    pub failed: i64,
}
