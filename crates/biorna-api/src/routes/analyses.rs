//! 分析任务路由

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
pub struct CreateAnalysisRequest {
    pub project_id: Option<Uuid>,
    pub analysis_type: String,
    pub name: Option<String>,
    pub input_file_ids: Vec<Uuid>,
    pub parameters: Option<serde_json::Value>,
    pub priority: Option<i32>,
}

#[derive(Deserialize)]
pub struct ListAnalysesQuery {
    pub status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Serialize)]
pub struct AnalysisResponse {
    pub id: String,
    pub project_id: Option<String>,
    pub user_id: String,
    pub analysis_type: String,
    pub name: Option<String>,
    pub input_file_ids: Vec<String>,
    pub parameters: serde_json::Value,
    pub status: String,
    pub progress: Option<f32>,
    pub progress_message: Option<String>,
    pub result_summary: Option<serde_json::Value>,
    pub result_files: Option<serde_json::Value>,
    pub error_message: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<biorna_core::db::models::Analysis> for AnalysisResponse {
    fn from(a: biorna_core::db::models::Analysis) -> Self {
        Self {
            id: a.id.to_string(),
            project_id: a.project_id.map(|id| id.to_string()),
            user_id: a.user_id.to_string(),
            analysis_type: a.analysis_type,
            name: a.name,
            input_file_ids: a.input_file_ids.iter().map(|id| id.to_string()).collect(),
            parameters: a.parameters,
            status: a.status,
            progress: a.progress,
            progress_message: a.progress_message,
            result_summary: a.result_summary,
            result_files: a.result_files,
            error_message: a.error_message,
            started_at: a.started_at.map(|t| t.to_rfc3339()),
            completed_at: a.completed_at.map(|t| t.to_rfc3339()),
            created_at: a.created_at.to_rfc3339(),
            updated_at: a.updated_at.to_rfc3339(),
        }
    }
}

/// 创建分析任务
pub async fn create_analysis(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<CreateAnalysisRequest>,
) -> Result<Json<AnalysisResponse>, ApiError> {
    // 验证分析类型 - MVP 阶段只支持 qc 和 kmer
    let valid_types = ["qc", "kmer"];
    if !valid_types.contains(&req.analysis_type.as_str()) {
        return Err(ApiError::Validation(format!(
            "无效的分析类型，当前支持: {}",
            valid_types.join(", ")
        )));
    }

    // 验证输入文件
    if req.input_file_ids.is_empty() {
        return Err(ApiError::Validation("至少需要一个输入文件".to_string()));
    }

    // 验证文件存在且属于当前用户
    let files = biorna_core::db::file_repo::FileRepository::new(state.db.clone())
        .get_by_ids(&req.input_file_ids)
        .await?;

    if files.len() != req.input_file_ids.len() {
        return Err(ApiError::Validation("部分文件不存在".to_string()));
    }

    for file in &files {
        if file.user_id != auth.user_id {
            return Err(ApiError::Validation("无权访问指定文件".to_string()));
        }
        if file.upload_status != "completed" {
            return Err(ApiError::Validation(format!(
                "文件 {} 尚未上传完成",
                file.original_name
            )));
        }
    }

    // 创建分析任务
    let analysis_repo = biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone());
    let analysis = analysis_repo
        .create(
            auth.user_id,
            req.project_id,
            &req.analysis_type,
            req.name.as_deref(),
            &req.input_file_ids,
            req.parameters.unwrap_or(serde_json::json!({})),
            req.priority.unwrap_or(5),
        )
        .await?;

    // 构造任务消息
    let task_message = biorna_core::queue::TaskMessage {
        analysis_id: analysis.id,
        analysis_type: req.analysis_type,
        priority: req.priority.unwrap_or(5),
        input_file_keys: files.iter().map(|f| f.storage_key.clone()).collect(),
        parameters: analysis.parameters.clone(),
        user_id: auth.user_id,
    };

    // 入队到 Redis
    let mut redis = state.redis.lock().await;
    redis
        .enqueue(&task_message)
        .await
        .map_err(|e| ApiError::Internal(format!("任务入队失败: {}", e)))?;

    // 添加事件
    analysis_repo
        .add_event(analysis.id, "created", Some("分析任务已创建"), serde_json::json!({}))
        .await?;

    Ok(Json(AnalysisResponse::from(analysis)))
}

/// 获取分析列表
pub async fn list_analyses(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Query(query): Query<ListAnalysesQuery>,
) -> Result<Json<Vec<AnalysisResponse>>, ApiError> {
    let limit = query.limit.unwrap_or(20).min(100);
    let offset = query.offset.unwrap_or(0);

    let analyses = biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone())
        .list_by_user(auth.user_id, query.status.as_deref(), limit, offset)
        .await?;

    Ok(Json(analyses.into_iter().map(AnalysisResponse::from).collect()))
}

/// 获取分析详情
pub async fn get_analysis(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<AnalysisResponse>, ApiError> {
    let analysis = biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone())
        .get_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound("分析任务不存在".to_string()))?;

    if analysis.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    Ok(Json(AnalysisResponse::from(analysis)))
}

/// 取消分析
pub async fn cancel_analysis(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let analysis = biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone())
        .get_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound("分析任务不存在".to_string()))?;

    if analysis.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    if analysis.status == "completed" || analysis.status == "failed" || analysis.status == "cancelled" {
        return Err(ApiError::Validation("无法取消已完成的分析任务".to_string()));
    }

    let analysis_repo = biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone());
    analysis_repo.update_status(id, "cancelled").await?;

    analysis_repo
        .add_event(id, "cancelled", Some("用户取消了分析任务"), serde_json::json!({}))
        .await?;

    Ok(Json(serde_json::json!({
        "status": "cancelled",
        "message": "分析任务已取消"
    })))
}

/// 获取 QC 分析详细结果
pub async fn get_qc_result(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let analysis = biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone())
        .get_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound("分析任务不存在".to_string()))?;

    if analysis.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    if analysis.analysis_type != "qc" {
        return Err(ApiError::Validation("该分析不是 QC 类型".to_string()));
    }

    // 从 qc_results 表查询
    let result = sqlx::query!(
        r#"
        SELECT id, analysis_id, total_reads, total_bases, gc_content, avg_read_length,
               n_content, quality_data, created_at
        FROM qc_results
        WHERE analysis_id = $1
        "#,
        id
    )
    .fetch_optional(&*state.db)
    .await
    .map_err(|e| ApiError::Internal(format!("查询 QC 结果失败: {}", e)))?;

    match result {
        Some(r) => Ok(Json(serde_json::json!({
            "id": r.id,
            "analysis_id": r.analysis_id,
            "total_reads": r.total_reads,
            "total_bases": r.total_bases,
            "gc_content": r.gc_content,
            "avg_read_length": r.avg_read_length,
            "n_content": r.n_content,
            "quality_data": r.quality_data,
            "created_at": r.created_at.map(|t| t.to_rfc3339()),
        }))),
        None => Err(ApiError::NotFound("QC 结果不存在".to_string())),
    }
}

/// 获取 K-mer 分析详细结果
pub async fn get_kmer_result(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let analysis = biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone())
        .get_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound("分析任务不存在".to_string()))?;

    if analysis.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    if analysis.analysis_type != "kmer" {
        return Err(ApiError::Validation("该分析不是 K-mer 类型".to_string()));
    }

    // 从 kmer_results 表查询
    let result = sqlx::query!(
        r#"
        SELECT id, analysis_id, k_value, total_kmers, unique_kmers,
               top_kmers, abundance_dist, gc_distribution, created_at
        FROM kmer_results
        WHERE analysis_id = $1
        "#,
        id
    )
    .fetch_optional(&*state.db)
    .await
    .map_err(|e| ApiError::Internal(format!("查询 K-mer 结果失败: {}", e)))?;

    match result {
        Some(r) => Ok(Json(serde_json::json!({
            "id": r.id,
            "analysis_id": r.analysis_id,
            "k_value": r.k_value,
            "total_kmers": r.total_kmers,
            "unique_kmers": r.unique_kmers,
            "top_kmers": r.top_kmers,
            "abundance_distribution": r.abundance_dist,
            "gc_distribution": r.gc_distribution,
            "created_at": r.created_at.map(|t| t.to_rfc3339()),
        }))),
        None => Err(ApiError::NotFound("K-mer 结果不存在".to_string())),
    }
}

/// 获取分析事件列表
pub async fn list_events(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<serde_json::Value>>, ApiError> {
    let analysis = biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone())
        .get_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound("分析任务不存在".to_string()))?;

    if analysis.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    let events = biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone())
        .list_events(id, 100)
        .await?;

    Ok(Json(events.into_iter().map(|e| {
        serde_json::json!({
            "id": e.id,
            "event_type": e.event_type,
            "message": e.message,
            "metadata": e.metadata,
            "created_at": e.created_at.to_rfc3339(),
        })
    }).collect()))
}
