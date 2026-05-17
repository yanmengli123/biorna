//! 项目路由

use axum::{
    extract::{Path, Query, State},
    Extension, Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::error::ApiError;
use crate::middleware::auth::AuthUser;
use crate::AppState;

#[derive(Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub description: Option<String>,
    pub organism: Option<String>,
    pub sequencing_type: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Deserialize)]
pub struct UpdateProjectRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub organism: Option<String>,
    pub sequencing_type: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Deserialize)]
pub struct ListQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Deserialize)]
pub struct CreateSampleRequest {
    pub name: String,
    pub condition_label: Option<String>,
    pub replicate: Option<i32>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Serialize)]
pub struct ProjectResponse {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub description: Option<String>,
    pub organism: Option<String>,
    pub sequencing_type: Option<String>,
    pub is_public: bool,
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<biorna_core::db::models::Project> for ProjectResponse {
    fn from(p: biorna_core::db::models::Project) -> Self {
        Self {
            id: p.id.to_string(),
            user_id: p.user_id.to_string(),
            name: p.name,
            description: p.description,
            organism: p.organism,
            sequencing_type: p.sequencing_type,
            is_public: p.is_public,
            tags: p.tags,
            created_at: p.created_at.to_rfc3339(),
            updated_at: p.updated_at.to_rfc3339(),
        }
    }
}

/// 获取项目列表
pub async fn list_projects(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Query(query): Query<ListQuery>,
) -> Result<Json<Vec<ProjectResponse>>, ApiError> {
    let limit = query.limit.unwrap_or(20).min(100);
    let offset = query.offset.unwrap_or(0);

    let projects = biorna_core::db::project_repo::ProjectRepository::new(state.db.clone())
        .list_by_user(auth.user_id, limit, offset)
        .await?;

    Ok(Json(projects.into_iter().map(ProjectResponse::from).collect()))
}

/// 创建项目
pub async fn create_project(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<CreateProjectRequest>,
) -> Result<Json<ProjectResponse>, ApiError> {
    if req.name.trim().is_empty() {
        return Err(ApiError::Validation("项目名称不能为空".to_string()));
    }

    let tags = req.tags.unwrap_or_default();

    let project = biorna_core::db::project_repo::ProjectRepository::new(state.db.clone())
        .create(
            auth.user_id,
            &req.name,
            req.description.as_deref(),
            req.organism.as_deref(),
            req.sequencing_type.as_deref(),
            &tags,
        )
        .await?;

    Ok(Json(ProjectResponse::from(project)))
}

/// 获取项目详情
pub async fn get_project(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let project = biorna_core::db::project_repo::ProjectRepository::new(state.db.clone())
        .get_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound("项目不存在".to_string()))?;

    if project.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    let samples = biorna_core::db::project_repo::ProjectRepository::new(state.db.clone())
        .list_samples(id)
        .await?;

    let project_repo = biorna_core::db::project_repo::ProjectRepository::new(state.db.clone());
    let project_response = ProjectResponse::from(project.clone());

    Ok(Json(serde_json::json!({
        "project": project_response,
        "samples": samples,
    })))
}

/// 更新项目
pub async fn update_project(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateProjectRequest>,
) -> Result<Json<ProjectResponse>, ApiError> {
    let project = biorna_core::db::project_repo::ProjectRepository::new(state.db.clone())
        .get_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound("项目不存在".to_string()))?;

    if project.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    let tags_ref = req.tags.as_deref();

    let updated = biorna_core::db::project_repo::ProjectRepository::new(state.db.clone())
        .update(
            id,
            req.name.as_deref(),
            req.description.as_deref(),
            req.organism.as_deref(),
            req.sequencing_type.as_deref(),
            tags_ref,
        )
        .await?;

    Ok(Json(ProjectResponse::from(updated)))
}

/// 删除项目
pub async fn delete_project(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<axum::http::StatusCode, ApiError> {
    let project = biorna_core::db::project_repo::ProjectRepository::new(state.db.clone())
        .get_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound("项目不存在".to_string()))?;

    if project.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    biorna_core::db::project_repo::ProjectRepository::new(state.db.clone())
        .delete(id)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

/// 创建样本
pub async fn create_sample(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(project_id): Path<Uuid>,
    Json(req): Json<CreateSampleRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let project = biorna_core::db::project_repo::ProjectRepository::new(state.db.clone())
        .get_by_id(project_id)
        .await?
        .ok_or_else(|| ApiError::NotFound("项目不存在".to_string()))?;

    if project.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    if req.name.trim().is_empty() {
        return Err(ApiError::Validation("样本名称不能为空".to_string()));
    }

    let metadata = req.metadata.unwrap_or(serde_json::json!({}));

    let sample = biorna_core::db::project_repo::ProjectRepository::new(state.db.clone())
        .create_sample(
            project_id,
            &req.name,
            req.condition_label.as_deref(),
            req.replicate,
            metadata,
        )
        .await?;

    Ok(Json(serde_json::json!({
        "id": sample.id.to_string(),
        "project_id": sample.project_id.to_string(),
        "name": sample.name,
        "condition_label": sample.condition_label,
        "replicate": sample.replicate,
        "metadata": sample.metadata,
        "created_at": sample.created_at.to_rfc3339(),
    })))
}

/// 获取项目样本列表
pub async fn list_samples(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<Vec<serde_json::Value>>, ApiError> {
    let project = biorna_core::db::project_repo::ProjectRepository::new(state.db.clone())
        .get_by_id(project_id)
        .await?
        .ok_or_else(|| ApiError::NotFound("项目不存在".to_string()))?;

    if project.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    let samples = biorna_core::db::project_repo::ProjectRepository::new(state.db.clone())
        .list_samples(project_id)
        .await?;

    Ok(Json(samples.into_iter().map(|s| {
        serde_json::json!({
            "id": s.id.to_string(),
            "project_id": s.project_id.to_string(),
            "name": s.name,
            "condition_label": s.condition_label,
            "replicate": s.replicate,
            "metadata": s.metadata,
            "created_at": s.created_at.to_rfc3339(),
        })
    }).collect()))
}
