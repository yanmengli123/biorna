//! 分析执行器

use std::collections::HashMap;
use std::path::Path;

use crate::engines::traits::{AnalysisEngine, EngineError, EngineOutput};
use crate::engines::{qc::QcEngine, kmer::KmerEngine};
use crate::progress::ProgressReporter;

pub struct AnalysisExecutor {
    engines: HashMap<String, Box<dyn AnalysisEngine>>,
}

impl AnalysisExecutor {
    pub fn new() -> Self {
        let mut engines: HashMap<String, Box<dyn AnalysisEngine>> = HashMap::new();

        engines.insert("qc".to_string(), Box::new(QcEngine::new()));
        engines.insert("kmer".to_string(), Box::new(KmerEngine::new()));

        Self { engines }
    }

    pub async fn execute(
        &self,
        analysis_type: &str,
        input_files: &[&Path],
        params: &serde_json::Value,
        reporter: &ProgressReporter,
    ) -> Result<EngineOutput, EngineError> {
        let engine = self.engines.get(analysis_type)
            .ok_or_else(|| EngineError::InvalidParams(format!("未知的分析类型: {}", analysis_type)))?;

        // 验证参数
        engine.validate_params(params)?;

        // 执行分析
        let reporter_clone = reporter.clone();
        let progress_callback = Box::new(move |progress: f32, message: &str| {
            let reporter = reporter_clone.clone();
            let message = message.to_string();
            tokio::spawn(async move {
                let _ = reporter.report(progress, &message).await;
            });
        });

        engine.execute(input_files, params, progress_callback).await
    }
}
