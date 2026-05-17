//! Redis 队列实现

use redis::{aio::ConnectionManager, AsyncCommands, RedisError};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskMessage {
    pub analysis_id: Uuid,
    pub analysis_type: String,
    pub priority: i32,
    pub input_file_keys: Vec<String>,
    pub parameters: serde_json::Value,
    pub user_id: Uuid,
}

pub struct RedisQueue {
    conn: ConnectionManager,
    stream_key: String,
    group_name: String,
}

impl RedisQueue {
    pub async fn new(redis_url: &str, stream_key: &str, group_name: &str) -> Result<Self, RedisError> {
        let client = redis::Client::open(redis_url)?;
        let conn = ConnectionManager::new(client).await?;

        let mut queue = Self {
            conn,
            stream_key: stream_key.to_string(),
            group_name: group_name.to_string(),
        };

        queue.ensure_group().await?;

        Ok(queue)
    }

    async fn ensure_group(&mut self) -> Result<(), RedisError> {
        let result: Result<(), RedisError> = self.conn
            .xgroup_create_mkstream(&self.stream_key, &self.group_name, 0)
            .await;

        match result {
            Ok(_) => Ok(()),
            Err(e) => {
                let err_str = e.to_string();
                if err_str.contains("BUSYGROUP") {
                    Ok(())
                } else {
                    Err(e)
                }
            }
        }
    }

    pub async fn enqueue(&mut self, task: &TaskMessage) -> Result<String, RedisError> {
        let payload = serde_json::to_string(task)
            .map_err(|e| RedisError::from((redis::ErrorKind::InvalidClientConfig, "Serialization error", e.to_string())))?;

        let msg_id: String = self.conn.xadd(
            &self.stream_key,
            "*",
            &[("payload", payload)],
        ).await?;

        Ok(msg_id)
    }

    pub async fn dequeue(&mut self, consumer_name: &str) -> Result<Option<(String, TaskMessage)>, RedisError> {
        let result: redis::streams::StreamReadReply = self.conn.xreadgroup(
            &self.group_name,
            consumer_name,
            &[(&self.stream_key, ">")],
            Some(1),
            Some(5000),
            false,
            None,
        ).await?;

        for stream_key in &result.keys {
            for msg in &stream_key.ids {
                if let Some(payload) = msg.get::<String>("payload") {
                    match serde_json::from_str::<TaskMessage>(&payload) {
                        Ok(task) => {
                            return Ok(Some((msg.id.clone(), task)));
                        }
                        Err(_) => {
                            let _: Result<(), _> = self.conn.xack(
                                &self.stream_key,
                                &self.group_name,
                                &[&msg.id],
                            ).await;
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    pub async fn ack(&mut self, msg_id: &str) -> Result<(), RedisError> {
        let _: i32 = self.conn.xack(
            &self.stream_key,
            &self.group_name,
            &[msg_id],
        ).await?;

        Ok(())
    }

    pub async fn publish_progress(
        &mut self,
        analysis_id: Uuid,
        progress: f32,
        message: &str,
    ) -> Result<(), RedisError> {
        let channel = format!("biorna:progress:{}", analysis_id);
        let payload = serde_json::json!({
            "analysis_id": analysis_id,
            "progress": progress,
            "message": message,
            "timestamp": chrono::Utc::now().to_rfc3339(),
        });

        let _: i32 = self.conn.publish(&channel, payload.to_string()).await?;

        Ok(())
    }

    pub async fn get_pending_count(&mut self) -> Result<u64, RedisError> {
        let info: String = self.conn.xinfo_groups(&self.stream_key).await?;

        let count = info
            .lines()
            .find(|line| line.contains("pending"))
            .and_then(|line| {
                line.split(':')
                    .last()
                    .and_then(|s| s.trim().parse::<u64>().ok())
            })
            .unwrap_or(0);

        Ok(count)
    }
}
