//! 用户路由

use axum::{extract::State, Extension, Json};
use serde::Serialize;
use std::sync::Arc;

use crate::error::ApiError;
use crate::middleware::auth::AuthUser;
use crate::AppState;

#[derive(Serialize)]
pub struct CurrentUserResponse {
    pub id: String,
    pub email: String,
    pub username: String,
    pub display_name: Option<String>,
    pub institution: Option<String>,
    pub role: String,
    pub quota_bytes: i64,
    pub used_bytes: i64,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct UserStatsResponse {
    pub total_analyses: i64,
    pub pending_analyses: i64,
    pub running_analyses: i64,
    pub completed_analyses: i64,
    pub failed_analyses: i64,
    pub storage_used: i64,
    pub storage_quota: i64,
}

/// 获取当前用户信息
pub async fn get_current_user(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
) -> Result<Json<CurrentUserResponse>, ApiError> {
    let user = biorna_core::db::user_repo::UserRepository::new(state.db.clone())
        .get_by_id(auth.user_id)
        .await?
        .ok_or_else(|| ApiError::NotFound("用户不存在".to_string()))?;

    Ok(Json(CurrentUserResponse {
        id: user.id.to_string(),
        email: user.email,
        username: user.username,
        display_name: user.display_name,
        institution: user.institution,
        role: user.role,
        quota_bytes: user.quota_bytes,
        used_bytes: user.used_bytes,
        created_at: user.created_at.to_rfc3339(),
    }))
}

/// 获取用户统计信息
pub async fn get_user_stats(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
) -> Result<Json<UserStatsResponse>, ApiError> {
    let user = biorna_core::db::user_repo::UserRepository::new(state.db.clone())
        .get_by_id(auth.user_id)
        .await?
        .ok_or_else(|| ApiError::NotFound("用户不存在".to_string()))?;

    let analysis_stats = biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone())
        .get_user_stats(auth.user_id)
        .await?;

    let storage_used = biorna_core::db::file_repo::FileRepository::new(state.db.clone())
        .get_user_storage_usage(auth.user_id)
        .await?;

    Ok(Json(UserStatsResponse {
        total_analyses: analysis_stats.total,
        pending_analyses: analysis_stats.pending,
        running_analyses: analysis_stats.running,
        completed_analyses: analysis_stats.completed,
        failed_analyses: analysis_stats.failed,
        storage_used,
        storage_quota: user.quota_bytes,
    }))
}
