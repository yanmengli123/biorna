//! 用户仓库模块

use sqlx::PgPool;
use uuid::Uuid;

use super::models::{User, UserSession};

pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        email: &str,
        username: &str,
        password_hash: &str,
        display_name: Option<&str>,
        institution: Option<&str>,
    ) -> Result<User, sqlx::Error> {
        let user = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (email, username, password_hash, display_name, institution)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, email, username, password_hash, display_name, institution,
                      role, quota_bytes, used_bytes, is_active, created_at, updated_at
            "#,
            email,
            username,
            password_hash,
            display_name,
            institution
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<User>, sqlx::Error> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, email, username, password_hash, display_name, institution,
                   role, quota_bytes, used_bytes, is_active, created_at, updated_at
            FROM users
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn get_by_email(&self, email: &str) -> Result<Option<User>, sqlx::Error> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, email, username, password_hash, display_name, institution,
                   role, quota_bytes, used_bytes, is_active, created_at, updated_at
            FROM users
            WHERE email = $1
            "#,
            email
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn get_by_username(&self, username: &str) -> Result<Option<User>, sqlx::Error> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, email, username, password_hash, display_name, institution,
                   role, quota_bytes, used_bytes, is_active, created_at, updated_at
            FROM users
            WHERE username = $1
            "#,
            username
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn update_storage_usage(&self, user_id: Uuid, bytes_used: i64) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "UPDATE users SET used_bytes = $1, updated_at = NOW() WHERE id = $2",
            bytes_used,
            user_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn check_quota(&self, user_id: Uuid, additional_bytes: i64) -> Result<bool, sqlx::Error> {
        let result = sqlx::query!(
            r#"
            SELECT (used_bytes + $1) <= quota_bytes as "within_quota!"
            FROM users
            WHERE id = $2
            "#,
            additional_bytes,
            user_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(result.within_quota)
    }

    pub async fn create_session(
        &self,
        user_id: Uuid,
        refresh_token: &str,
        user_agent: Option<&str>,
        ip_address: Option<&str>,
        expires_at: chrono::DateTime<chrono::Utc>,
    ) -> Result<UserSession, sqlx::Error> {
        let session = sqlx::query_as!(
            UserSession,
            r#"
            INSERT INTO user_sessions (user_id, refresh_token, user_agent, ip_address, expires_at)
            VALUES ($1, $2, $3, $4::inet, $5)
            RETURNING id, user_id, refresh_token, user_agent,
                      ip_address::text as "ip_address?: String",
                      expires_at, created_at
            "#,
            user_id,
            refresh_token,
            user_agent,
            ip_address,
            expires_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(session)
    }

    pub async fn get_session_by_token(&self, refresh_token: &str) -> Result<Option<UserSession>, sqlx::Error> {
        let session = sqlx::query_as!(
            UserSession,
            r#"
            SELECT id, user_id, refresh_token, user_agent,
                   ip_address::text as "ip_address?: String",
                   expires_at, created_at
            FROM user_sessions
            WHERE refresh_token = $1 AND expires_at > NOW()
            "#,
            refresh_token
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(session)
    }

    pub async fn delete_session(&self, session_id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!("DELETE FROM user_sessions WHERE id = $1", session_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn delete_all_sessions(&self, user_id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!("DELETE FROM user_sessions WHERE user_id = $1", user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn cleanup_expired_sessions(&self) -> Result<u64, sqlx::Error> {
        let result = sqlx::query!("DELETE FROM user_sessions WHERE expires_at < NOW()")
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }

    pub async fn list(&self, limit: i64, offset: i64) -> Result<Vec<User>, sqlx::Error> {
        let users = sqlx::query_as!(
            User,
            r#"
            SELECT id, email, username, password_hash, display_name, institution,
                   role, quota_bytes, used_bytes, is_active, created_at, updated_at
            FROM users
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(users)
    }
}
