//! 项目仓库模块

use sqlx::PgPool;
use uuid::Uuid;

use super::models::{Project, Sample};

pub struct ProjectRepository {
    pool: PgPool,
}

impl ProjectRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        name: &str,
        description: Option<&str>,
        organism: Option<&str>,
        sequencing_type: Option<&str>,
        tags: &[String],
    ) -> Result<Project, sqlx::Error> {
        let project = sqlx::query_as!(
            Project,
            r#"
            INSERT INTO projects (user_id, name, description, organism, sequencing_type, tags)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id, user_id, name, description, organism, sequencing_type,
                      is_public, tags, created_at, updated_at
            "#,
            user_id,
            name,
            description,
            organism,
            sequencing_type,
            tags
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(project)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Project>, sqlx::Error> {
        let project = sqlx::query_as!(
            Project,
            r#"
            SELECT id, user_id, name, description, organism, sequencing_type,
                   is_public, tags, created_at, updated_at
            FROM projects
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(project)
    }

    pub async fn list_by_user(&self, user_id: Uuid, limit: i64, offset: i64) -> Result<Vec<Project>, sqlx::Error> {
        let projects = sqlx::query_as!(
            Project,
            r#"
            SELECT id, user_id, name, description, organism, sequencing_type,
                   is_public, tags, created_at, updated_at
            FROM projects
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            user_id,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(projects)
    }

    pub async fn update(
        &self,
        id: Uuid,
        name: Option<&str>,
        description: Option<&str>,
        organism: Option<&str>,
        sequencing_type: Option<&str>,
        tags: Option<&[String]>,
    ) -> Result<Project, sqlx::Error> {
        let project = sqlx::query_as!(
            Project,
            r#"
            UPDATE projects
            SET name = COALESCE($2, name),
                description = COALESCE($3, description),
                organism = COALESCE($4, organism),
                sequencing_type = COALESCE($5, sequencing_type),
                tags = COALESCE($6, tags),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, user_id, name, description, organism, sequencing_type,
                      is_public, tags, created_at, updated_at
            "#,
            id,
            name,
            description,
            organism,
            sequencing_type,
            tags
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(project)
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!("DELETE FROM projects WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn create_sample(
        &self,
        project_id: Uuid,
        name: &str,
        condition_label: Option<&str>,
        replicate: Option<i32>,
        metadata: serde_json::Value,
    ) -> Result<Sample, sqlx::Error> {
        let sample = sqlx::query_as!(
            Sample,
            r#"
            INSERT INTO samples (project_id, name, condition_label, replicate, metadata)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, project_id, name, condition_label, replicate, metadata, created_at
            "#,
            project_id,
            name,
            condition_label,
            replicate,
            metadata
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(sample)
    }

    pub async fn list_samples(&self, project_id: Uuid) -> Result<Vec<Sample>, sqlx::Error> {
        let samples = sqlx::query_as!(
            Sample,
            r#"
            SELECT id, project_id, name, condition_label, replicate, metadata, created_at
            FROM samples
            WHERE project_id = $1
            ORDER BY created_at DESC
            "#,
            project_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(samples)
    }

    pub async fn get_sample_by_id(&self, id: Uuid) -> Result<Option<Sample>, sqlx::Error> {
        let sample = sqlx::query_as!(
            Sample,
            r#"
            SELECT id, project_id, name, condition_label, replicate, metadata, created_at
            FROM samples
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(sample)
    }
}
