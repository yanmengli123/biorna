//! 分析引擎 trait 定义

use async_trait::async_trait;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("参数错误: {0}")]
    InvalidParams(String),

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("解析错误: {0}")]
    ParseError(String),

    #[error("执行错误: {0}")]
    ExecutionError(String),

    #[error("内存不足")]
    OutOfMemory,
}

#[derive(Debug)]
pub struct EngineOutput {
    pub summary: serde_json::Value,
    pub output_files: Vec<OutputFile>,
    /// 结构化结果数据，用于写入专用结果表（qc_results / kmer_results）
    pub structured_data: Option<serde_json::Value>,
}

#[derive(Debug)]
pub struct OutputFile {
    pub name: String,
    pub local_path: String,
    pub file_type: String,
}

#[derive(Debug)]
pub struct ResourceEstimate {
    pub estimated_memory_mb: u64,
    pub estimated_cpu_cores: u32,
    pub estimated_duration_secs: u64,
}

#[async_trait]
pub trait AnalysisEngine: Send + Sync {
    fn engine_type(&self) -> &str;

    fn validate_params(&self, params: &serde_json::Value) -> Result<(), EngineError>;

    async fn execute(
        &self,
        input_files: &[&Path],
        params: &serde_json::Value,
        progress_callback: Box<dyn Fn(f32, &str) + Send + Sync>,
    ) -> Result<EngineOutput, EngineError>;

    fn estimate_resources(&self, input_size_bytes: u64, params: &serde_json::Value) -> ResourceEstimate;
}
