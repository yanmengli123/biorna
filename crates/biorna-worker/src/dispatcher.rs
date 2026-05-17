//! 任务调度器

use std::sync::Arc;
use std::time::Instant;
use uuid::Uuid;

use crate::executor::AnalysisExecutor;
use crate::progress::ProgressReporter;
use crate::WorkerState;

pub async fn dispatch_loop(state: Arc<WorkerState>, consumer_name: &str) {
    let executor = AnalysisExecutor::new();

    loop {
        match try_process_task(&state, consumer_name, &executor).await {
            Ok(true) => {
                tracing::debug!("[{}] Task processed successfully", consumer_name);
            }
            Ok(false) => {
                tracing::debug!("[{}] No tasks available", consumer_name);
            }
            Err(e) => {
                tracing::error!("[{}] Error processing task: {}", consumer_name, e);
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            }
        }
    }
}

async fn try_process_task(
    state: &Arc<WorkerState>,
    consumer_name: &str,
    executor: &AnalysisExecutor,
) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
    // 从 Redis 消费任务
    let task = {
        let mut redis = state.redis.lock().await;
        redis.dequeue(consumer_name).await?
    };

    let (msg_id, task_message) = match task {
        Some(t) => t,
        None => return Ok(false),
    };

    let analysis_id = task_message.analysis_id;
    tracing::info!(
        "[{}] Processing task: {} (type: {})",
        consumer_name,
        analysis_id,
        task_message.analysis_type
    );

    let start_time = Instant::now();

    // 创建进度上报器
    let reporter = ProgressReporter::new(state.redis.clone(), analysis_id);

    // 更新状态为 running
    let analysis_repo = biorna_core::db::analysis_repo::AnalysisRepository::new(state.db.clone());
    analysis_repo.start_execution(analysis_id, &state.worker_id).await?;

    // 添加事件
    analysis_repo
        .add_event(analysis_id, "started", Some("分析任务开始执行"), serde_json::json!({}))
        .await?;

    // 下载输入文件到临时目录
    let temp_dir = std::path::PathBuf::from(&state.config.upload.temp_dir)
        .join(analysis_id.to_string());

    tokio::fs::create_dir_all(&temp_dir).await?;

    let mut local_files = Vec::new();
    for (i, key) in task_message.input_file_keys.iter().enumerate() {
        let file_path = temp_dir.join(format!("input_{}", i));
        reporter.report(0.05 * (i as f32 / task_message.input_file_keys.len() as f32), &format!("下载文件 {}/{}", i + 1, task_message.input_file_keys.len())).await;

        state.storage.download_to_file(key, &file_path).await
            .map_err(|e| format!("下载文件失败: {}", e))?;

        local_files.push(file_path);
    }

    // 执行分析
    let result = executor.execute(
        &task_message.analysis_type,
        &local_files,
        &task_message.parameters,
        &reporter,
    ).await;

    match result {
        Ok(output) => {
            // 上传结果文件
            let mut result_files = serde_json::json!({});
            for (i, file) in output.output_files.iter().enumerate() {
                let key = format!(
                    "results/{}/{}/{}",
                    task_message.user_id,
                    analysis_id,
                    file.name
                );

                let data = tokio::fs::read(&file.local_path).await?;
                state.storage.upload(&key, &data, "application/json").await
                    .map_err(|e| format!("上传结果文件失败: {}", e))?;

                result_files[file.name.clone()] = serde_json::json!({
                    "key": key,
                    "type": file.file_type,
                });
            }

            // 更新数据库
            analysis_repo.set_result(analysis_id, output.summary, result_files).await?;

            analysis_repo
                .add_event(analysis_id, "completed", Some("分析任务执行完成"), serde_json::json!({}))
                .await?;

            // ACK Redis 消息
            let mut redis = state.redis.lock().await;
            redis.ack(&msg_id).await?;

            let duration = start_time.elapsed();
            tracing::info!(
                "[{}] Task {} completed in {:.2}s",
                consumer_name,
                analysis_id,
                duration.as_secs_f64()
            );
        }
        Err(e) => {
            tracing::error!("[{}] Task {} failed: {}", consumer_name, analysis_id, e);

            // 检查是否需要重试
            let analysis = analysis_repo.get_by_id(analysis_id).await?.unwrap();

            if analysis.retry_count < analysis.max_retries {
                analysis_repo.increment_retry(analysis_id).await?;
                analysis_repo.update_status(analysis_id, "pending").await?;

                analysis_repo
                    .add_event(analysis_id, "retry", Some(&format!("重试第 {} 次", analysis.retry_count + 1)), serde_json::json!({}))
                    .await?;

                tracing::info!("[{}] Task {} will be retried", consumer_name, analysis_id);
            } else {
                analysis_repo.set_error(analysis_id, &e).await?;

                analysis_repo
                    .add_event(analysis_id, "failed", Some(&format!("任务失败: {}", e)), serde_json::json!({}))
                    .await?;
            }

            // ACK 消息（避免重复消费）
            let mut redis = state.redis.lock().await;
            redis.ack(&msg_id).await?;
        }
    }

    // 清理临时文件
    if let Err(e) = tokio::fs::remove_dir_all(&temp_dir).await {
        tracing::warn!("清理临时文件失败: {}", e);
    }

    Ok(true)
}
