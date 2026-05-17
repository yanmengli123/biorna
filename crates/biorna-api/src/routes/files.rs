//! 文件路由

use axum::{
    extract::{Multipart, Path, Query, State},
    http::header,
    response::{IntoResponse, Redirect},
    Extension, Json,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use uuid::Uuid;

use crate::error::ApiError;
use crate::middleware::auth::AuthUser;
use crate::AppState;

#[derive(Deserialize)]
pub struct ListFilesQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Serialize)]
pub struct FileResponse {
    pub id: String,
    pub user_id: String,
    pub sample_id: Option<String>,
    pub original_name: String,
    pub file_type: String,
    pub size_bytes: i64,
    pub checksum_sha256: Option<String>,
    pub upload_status: String,
    pub created_at: String,
}

impl From<biorna_core::db::models::FileRecord> for FileResponse {
    fn from(f: biorna_core::db::models::FileRecord) -> Self {
        Self {
            id: f.id.to_string(),
            user_id: f.user_id.to_string(),
            sample_id: f.sample_id.map(|id| id.to_string()),
            original_name: f.original_name,
            file_type: f.file_type,
            size_bytes: f.size_bytes,
            checksum_sha256: f.checksum_sha256,
            upload_status: f.upload_status,
            created_at: f.created_at.to_rfc3339(),
        }
    }
}

/// 上传文件 - 使用临时文件避免内存溢出
pub async fn upload_file(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    mut multipart: Multipart,
) -> Result<Json<FileResponse>, ApiError> {
    let mut file_name: Option<String> = None;
    let mut content_type: Option<String> = None;
    let mut temp_path: Option<std::path::PathBuf> = None;
    let mut file_size: u64 = 0;

    // 创建临时目录
    let temp_dir = std::path::PathBuf::from(&state.config.upload.temp_dir);
    tokio::fs::create_dir_all(&temp_dir).await
        .map_err(|e| ApiError::Internal(format!("创建临时目录失败: {}", e)))?;

    while let Some(field) = multipart.next_field().await.map_err(|e| {
        ApiError::Validation(format!("解析 multipart 失败: {}", e))
    })? {
        let name = field.name().unwrap_or("").to_string();

        if name == "file" {
            file_name = field.file_name().map(|s| s.to_string());
            content_type = field.content_type().map(|s| s.to_string());

            // 生成临时文件路径
            let temp_file = temp_dir.join(format!("upload_{}", Uuid::new_v4()));
            temp_path = Some(temp_file.clone());

            // 流式写入临时文件
            let mut stream = field;
            let mut file = tokio::fs::File::create(&temp_file).await
                .map_err(|e| ApiError::Internal(format!("创建临时文件失败: {}", e)))?;

            while let Some(chunk) = stream.next().await {
                let chunk = chunk.map_err(|e| {
                    ApiError::Validation(format!("读取文件数据失败: {}", e))
                })?;

                file_size += chunk.len() as u64;

                // 检查文件大小限制
                let max_size = state.config.upload.max_size_mb * 1024 * 1024;
                if file_size > max_size {
                    // 清理临时文件
                    let _ = tokio::fs::remove_file(&temp_file).await;
                    return Err(ApiError::Validation(format!(
                        "文件大小超过限制 (最大 {}MB)",
                        state.config.upload.max_size_mb
                    )));
                }

                use tokio::io::AsyncWriteExt;
                file.write_all(&chunk).await
                    .map_err(|e| ApiError::Internal(format!("写入文件失败: {}", e)))?;
            }
        }
    }

    let name = file_name.ok_or_else(|| ApiError::Validation("未找到文件".to_string()))?;
    let temp_file = temp_path.ok_or_else(|| ApiError::Validation("未找到文件".to_string()))?;

    // 检查用户存储配额
    let file_repo = biorna_core::db::file_repo::FileRepository::new(state.db.clone());
    let current_usage = file_repo.get_user_storage_usage(auth.user_id).await?;
    let user_repo = biorna_core::db::user_repo::UserRepository::new(state.db.clone());
    let within_quota = user_repo
        .check_quota(auth.user_id, file_size as i64)
        .await?;

    if !within_quota {
        let _ = tokio::fs::remove_file(&temp_file).await;
        return Err(ApiError::Validation("存储配额不足".to_string()));
    }

    // 计算 SHA256
    use sha2::Digest;
    let mut hasher = Sha256::new();
    let mut file = tokio::fs::File::open(&temp_file).await
        .map_err(|e| ApiError::Internal(format!("打开文件失败: {}", e)))?;

    use tokio::io::AsyncReadExt;
    let mut buffer = vec![0u8; 8192];
    loop {
        let bytes_read = file.read(&mut buffer).await
            .map_err(|e| ApiError::Internal(format!("读取文件失败: {}", e)))?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }
    let checksum = hex::encode(hasher.finalize());

    // 检测文件类型
    let file_type = biorna_core::bio::formats::detect_file_type(&name);
    let file_type_str = file_type.as_str().to_string();

    // 生成存储 key
    let storage_key = format!(
        "{}/{}/{}",
        auth.user_id,
        Uuid::new_v4(),
        name
    );

    // 上传到 MinIO（使用文件路径）
    let content_type_str = content_type.unwrap_or_else(|| {
        biorna_core::bio::formats::get_content_type(&file_type).to_string()
    });

    state.storage
        .upload_file(&storage_key, &temp_file, &content_type_str)
        .await
        .map_err(|e| ApiError::Internal(format!("文件上传失败: {}", e)))?;

    // 清理临时文件
    let _ = tokio::fs::remove_file(&temp_file).await;

    // 创建文件记录
    let file_record = file_repo
        .create(
            auth.user_id,
            None,
            &name,
            &storage_key,
            &file_type_str,
            file_size as i64,
            Some(&checksum),
        )
        .await?;

    // 更新文件状态为完成
    file_repo
        .update_status(file_record.id, "completed")
        .await?;

    // 更新用户存储使用量
    user_repo
        .update_storage_usage(auth.user_id, current_usage + file_size as i64)
        .await?;

    let mut response = FileResponse::from(file_record);
    response.upload_status = "completed".to_string();

    Ok(Json(response))
}

/// 获取文件列表
pub async fn list_files(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Query(query): Query<ListFilesQuery>,
) -> Result<Json<Vec<FileResponse>>, ApiError> {
    let limit = query.limit.unwrap_or(20).min(100);
    let offset = query.offset.unwrap_or(0);

    let files = biorna_core::db::file_repo::FileRepository::new(state.db.clone())
        .list_by_user(auth.user_id, limit, offset)
        .await?;

    Ok(Json(files.into_iter().map(FileResponse::from).collect()))
}

/// 获取文件详情
pub async fn get_file(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<FileResponse>, ApiError> {
    let file = biorna_core::db::file_repo::FileRepository::new(state.db.clone())
        .get_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound("文件不存在".to_string()))?;

    if file.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    Ok(Json(FileResponse::from(file)))
}

/// 下载文件（重定向到预签名 URL）
pub async fn download_file(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    let file = biorna_core::db::file_repo::FileRepository::new(state.db.clone())
        .get_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound("文件不存在".to_string()))?;

    if file.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    let presigned_url = state
        .storage
        .presigned_url(&file.storage_key, 1800)
        .await
        .map_err(|e| ApiError::Internal(format!("生成下载链接失败: {}", e)))?;

    Ok(Redirect::temporary(&presigned_url))
}

/// 删除文件（软删除）
pub async fn delete_file(
    State(state): State<Arc<AppState>>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<axum::http::StatusCode, ApiError> {
    let file = biorna_core::db::file_repo::FileRepository::new(state.db.clone())
        .get_by_id(id)
        .await?
        .ok_or_else(|| ApiError::NotFound("文件不存在".to_string()))?;

    if file.user_id != auth.user_id && auth.role != "admin" {
        return Err(ApiError::Forbidden);
    }

    biorna_core::db::file_repo::FileRepository::new(state.db.clone())
        .soft_delete(id)
        .await?;

    // 更新用户存储使用量
    let user_repo = biorna_core::db::user_repo::UserRepository::new(state.db.clone());
    let current_usage = user_repo.get_user_storage_usage(auth.user_id).await?;
    user_repo
        .update_storage_usage(auth.user_id, (current_usage - file.size_bytes).max(0))
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}
