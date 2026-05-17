//! WebSocket 路由

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::error::ApiError;
use crate::AppState;

#[derive(Deserialize)]
pub struct WsQuery {
    pub token: String,
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    Path(analysis_id): Path<Uuid>,
    Query(query): Query<WsQuery>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state, analysis_id, query.token))
}

async fn handle_socket(
    socket: WebSocket,
    state: Arc<AppState>,
    analysis_id: Uuid,
    token: String,
) {
    // 验证 token
    let user_id = match state.jwt_service.extract_user_id(&token) {
        Ok(id) => id,
        Err(e) => {
            tracing::warn!("WebSocket 认证失败: {}", e);
            return;
        }
    };

    // 验证用户有权限访问该分析
    let analysis = match biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone())
        .get_by_id(analysis_id)
        .await
    {
        Ok(Some(a)) => a,
        Ok(None) => {
            tracing::warn!("分析任务不存在: {}", analysis_id);
            return;
        }
        Err(e) => {
            tracing::error!("查询分析任务失败: {}", e);
            return;
        }
    };

    if analysis.user_id != user_id {
        tracing::warn!("用户无权访问分析任务: user={}, analysis={}", user_id, analysis_id);
        return;
    }

    let (mut sender, mut receiver) = socket.split();

    // 如果分析已完成，直接发送结果
    if analysis.status == "completed" || analysis.status == "failed" {
        let msg = serde_json::json!({
            "analysis_id": analysis_id,
            "progress": analysis.progress.unwrap_or(0.0),
            "message": analysis.progress_message.unwrap_or_default(),
            "status": analysis.status,
        });

        if sender.send(Message::Text(msg.to_string())).await.is_err() {
            return;
        }
    }

    // 订阅 Redis Pub/Sub
    let redis_client = match redis::Client::open(state.config.redis_url.as_str()) {
        Ok(client) => client,
        Err(e) => {
            tracing::error!("创建 Redis 客户端失败: {}", e);
            return;
        }
    };

    let mut pubsub = match redis_client.get_async_pubsub().await {
        Ok(pubsub) => pubsub,
        Err(e) => {
            tracing::error!("获取 Redis PubSub 失败: {}", e);
            return;
        }
    };

    let channel = format!("biorna:progress:{}", analysis_id);
    if let Err(e) = pubsub.subscribe(&channel).await {
        tracing::error!("订阅频道失败: {}", e);
        return;
    }

    let mut pubsub_stream = pubsub.into_on_message();

    // 转发 Redis 消息到 WebSocket
    loop {
        tokio::select! {
            // 从 Redis 接收消息并转发到 WebSocket
            msg = pubsub_stream.next() => {
                match msg {
                    Some(msg) => {
                        if let Ok(payload) = msg.get_payload::<String>() {
                            if sender.send(Message::Text(payload)).await.is_err() {
                                break;
                            }
                        }
                    }
                    None => break,
                }
            }
            // 接收客户端消息
            ws_msg = receiver.next() => {
                match ws_msg {
                    Some(Ok(Message::Text(text))) => {
                        if text == "cancel" {
                            // 取消分析
                            let analysis_repo = biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone());
                            if let Err(e) = analysis_repo.update_status(analysis_id, "cancelled").await {
                                tracing::error!("取消分析失败: {}", e);
                            }
                        } else if text == "ping" {
                            let _ = sender.send(Message::Text("pong".to_string())).await;
                        }
                    }
                    Some(Ok(Message::Close(_))) => break,
                    Some(Err(_)) => break,
                    None => break,
                    _ => {}
                }
            }
        }
    }

    // 清理
    let _ = pubsub.unsubscribe(&channel).await;
}
