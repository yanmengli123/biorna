//! 认证路由

use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::error::ApiError;
use crate::AppState;

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub username: String,
    pub password: String,
    pub display_name: Option<String>,
    pub institution: Option<String>,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

#[derive(Serialize)]
pub struct UserInfo {
    pub id: String,
    pub email: String,
    pub username: String,
    pub display_name: Option<String>,
    pub role: String,
}

/// 用户注册
pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<UserInfo>, ApiError> {
    // 验证邮箱格式
    if !req.email.contains('@') {
        return Err(ApiError::Validation("无效的邮箱格式".to_string()));
    }

    // 验证用户名长度
    if req.username.len() < 3 || req.username.len() > 50 {
        return Err(ApiError::Validation("用户名长度必须在 3-50 之间".to_string()));
    }

    // 验证密码强度
    if req.password.len() < 8 {
        return Err(ApiError::Validation("密码长度必须至少 8 位".to_string()));
    }

    // 检查邮箱是否已存在
    let existing_user = biorna_core::db::user_repo::UserRepository::new(state.db.clone())
        .get_by_email(&req.email)
        .await?;

    if existing_user.is_some() {
        return Err(ApiError::Conflict("该邮箱已被注册".to_string()));
    }

    // 检查用户名是否已存在
    let existing_user = biorna_core::db::user_repo::UserRepository::new(state.db.clone())
        .get_by_username(&req.username)
        .await?;

    if existing_user.is_some() {
        return Err(ApiError::Conflict("该用户名已被使用".to_string()));
    }

    // 哈希密码
    let password_hash = state
        .password_service
        .hash(&req.password)
        .map_err(|e| ApiError::Internal(format!("密码哈希失败: {}", e)))?;

    // 创建用户
    let user = biorna_core::db::user_repo::UserRepository::new(state.db.clone())
        .create(
            &req.email,
            &req.username,
            &password_hash,
            req.display_name.as_deref(),
            req.institution.as_deref(),
        )
        .await?;

    Ok(Json(UserInfo {
        id: user.id.to_string(),
        email: user.email,
        username: user.username,
        display_name: user.display_name,
        role: user.role,
    }))
}

/// 用户登录
pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    // 查找用户
    let user = biorna_core::db::user_repo::UserRepository::new(state.db.clone())
        .get_by_email(&req.email)
        .await?
        .ok_or_else(|| ApiError::Unauthorized("邮箱或密码错误".to_string()))?;

    // 检查用户是否激活
    if !user.is_active {
        return Err(ApiError::Unauthorized("账户已被禁用".to_string()));
    }

    // 验证密码
    let is_valid = state
        .password_service
        .verify(&req.password, &user.password_hash)
        .map_err(|e| ApiError::Internal(format!("密码验证失败: {}", e)))?;

    if !is_valid {
        return Err(ApiError::Unauthorized("邮箱或密码错误".to_string()));
    }

    // 生成 access token
    let access_token = state
        .jwt_service
        .generate_access_token(user.id, &user.role)
        .map_err(|e| ApiError::Internal(format!("生成 token 失败: {}", e)))?;

    // 生成 refresh token
    let refresh_token = state.jwt_service.generate_refresh_token();

    // 保存 refresh token 到数据库
    let expires_at = state.jwt_service.refresh_token_expires_at();
    biorna_core::db::user_repo::UserRepository::new(state.db.clone())
        .create_session(
            user.id,
            &refresh_token,
            None,
            None,
            expires_at,
        )
        .await?;

    Ok(Json(AuthResponse {
        access_token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: state.jwt_service.access_token_expiry_secs(),
    }))
}

/// 刷新 token
pub async fn refresh(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    // 查找会话
    let session = biorna_core::db::user_repo::UserRepository::new(state.db.clone())
        .get_session_by_token(&req.refresh_token)
        .await?
        .ok_or_else(|| ApiError::Unauthorized("无效的 refresh token".to_string()))?;

    // 查找用户
    let user = biorna_core::db::user_repo::UserRepository::new(state.db.clone())
        .get_by_id(session.user_id)
        .await?
        .ok_or_else(|| ApiError::Unauthorized("用户不存在".to_string()))?;

    // 检查用户是否激活
    if !user.is_active {
        return Err(ApiError::Unauthorized("账户已被禁用".to_string()));
    }

    // 生成新的 access token
    let access_token = state
        .jwt_service
        .generate_access_token(user.id, &user.role)
        .map_err(|e| ApiError::Internal(format!("生成 token 失败: {}", e)))?;

    // 生成新的 refresh token
    let new_refresh_token = state.jwt_service.generate_refresh_token();

    // 删除旧会话，创建新会话
    let user_repo = biorna_core::db::user_repo::UserRepository::new(state.db.clone());
    user_repo.delete_session(session.id).await?;

    let expires_at = state.jwt_service.refresh_token_expires_at();
    user_repo
        .create_session(
            user.id,
            &new_refresh_token,
            None,
            None,
            expires_at,
        )
        .await?;

    Ok(Json(AuthResponse {
        access_token,
        refresh_token: new_refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: state.jwt_service.access_token_expiry_secs(),
    }))
}
