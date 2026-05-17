//! 文件仓库模块

use sqlx::PgPool;
use uuid::Uuid;

use super::models::FileRecord;

pub struct FileRepository {
    pool: PgPool,
}

impl FileRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        sample_id: Option<Uuid>,
        original_name: &str,
        storage_key: &str,
        file_type: &str,
        size_bytes: i64,
        checksum_sha256: Option<&str>,
    ) -> Result<FileRecord, sqlx::Error> {
        let file = sqlx::query_as!(
            FileRecord,
            r#"
            INSERT INTO files (user_id, sample_id, original_name, storage_key, file_type, size_bytes, checksum_sha256)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id, sample_id, user_id, original_name, storage_key, file_type,
                      size_bytes, checksum_sha256, upload_status, metadata, created_at
            "#,
            user_id,
            sample_id,
            original_name,
            storage_key,
            file_type,
            size_bytes,
            checksum_sha256
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(file)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<FileRecord>, sqlx::Error> {
        let file = sqlx::query_as!(
            FileRecord,
            r#"
            SELECT id, sample_id, user_id, original_name, storage_key, file_type,
                   size_bytes, checksum_sha256, upload_status, metadata, created_at
            FROM files
            WHERE id = $1 AND upload_status != 'deleted'
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(file)
    }

    pub async fn list_by_user(&self, user_id: Uuid, limit: i64, offset: i64) -> Result<Vec<FileRecord>, sqlx::Error> {
        let files = sqlx::query_as!(
            FileRecord,
            r#"
            SELECT id, sample_id, user_id, original_name, storage_key, file_type,
                   size_bytes, checksum_sha256, upload_status, metadata, created_at
            FROM files
            WHERE user_id = $1 AND upload_status != 'deleted'
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            user_id,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(files)
    }

    pub async fn list_by_sample(&self, sample_id: Uuid) -> Result<Vec<FileRecord>, sqlx::Error> {
        let files = sqlx::query_as!(
            FileRecord,
            r#"
            SELECT id, sample_id, user_id, original_name, storage_key, file_type,
                   size_bytes, checksum_sha256, upload_status, metadata, created_at
            FROM files
            WHERE sample_id = $1 AND upload_status != 'deleted'
            ORDER BY created_at DESC
            "#,
            sample_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(files)
    }

    pub async fn update_status(&self, id: Uuid, status: &str) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE files SET upload_status = $1 WHERE id = $2", status, id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn soft_delete(&self, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE files SET upload_status = 'deleted' WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_by_ids(&self, ids: &[Uuid]) -> Result<Vec<FileRecord>, sqlx::Error> {
        let files = sqlx::query_as!(
            FileRecord,
            r#"
            SELECT id, sample_id, user_id, original_name, storage_key, file_type,
                   size_bytes, checksum_sha256, upload_status, metadata, created_at
            FROM files
            WHERE id = ANY($1) AND upload_status != 'deleted'
            "#,
            ids
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(files)
    }

    pub async fn get_user_storage_usage(&self, user_id: Uuid) -> Result<i64, sqlx::Error> {
        let result = sqlx::query!(
            r#"
            SELECT COALESCE(SUM(size_bytes), 0) as "total!"
            FROM files
            WHERE user_id = $1 AND upload_status = 'completed'
            "#,
            user_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(result.total)
    }
}
