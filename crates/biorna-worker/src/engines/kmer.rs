//! K-mer 分析引擎

use async_trait::async_trait;
use needletail::parse_fastx_file;
use std::collections::HashMap;
use std::path::Path;

use biorna_core::bio::sequence::canonical_kmer;

use super::traits::{AnalysisEngine, EngineError, EngineOutput, OutputFile, ResourceEstimate};

pub struct KmerEngine;

impl KmerEngine {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl AnalysisEngine for KmerEngine {
    fn engine_type(&self) -> &str {
        "kmer"
    }

    fn validate_params(&self, params: &serde_json::Value) -> Result<(), EngineError> {
        let k = params.get("k").and_then(|v| v.as_u64()).unwrap_or(21);
        if k < 3 || k > 100 {
            return Err(EngineError::InvalidParams("k 值必须在 3-100 之间".to_string()));
        }
        if k % 2 == 0 {
            return Err(EngineError::InvalidParams("k 值必须是奇数".to_string()));
        }
        Ok(())
    }

    async fn execute(
        &self,
        input_files: &[&Path],
        params: &serde_json::Value,
        progress_callback: Box<dyn Fn(f32, &str) + Send + Sync>,
    ) -> Result<EngineOutput, EngineError> {
        let k = params.get("k").and_then(|v| v.as_u64()).unwrap_or(21) as usize;
        let mut kmer_counts: HashMap<Vec<u8>, u64> = HashMap::new();
        let mut total_kmers: u64 = 0;
        let mut total_reads: u64 = 0;

        for file_path in input_files {
            let mut reader = parse_fastx_file(file_path)
                .map_err(|e| EngineError::ParseError(format!("解析 FASTQ 失败: {}", e)))?;

            while let Some(record) = reader.next() {
                let record = record
                    .map_err(|e| EngineError::ParseError(format!("读取记录失败: {}", e)))?;

                let seq = record.seq();
                total_reads += 1;

                if seq.len() >= k {
                    for window in seq.windows(k) {
                        let canonical = canonical_kmer(window);
                        *kmer_counts.entry(canonical).or_insert(0) += 1;
                        total_kmers += 1;
                    }
                }

                if total_reads % 100_000 == 0 {
                    progress_callback(0.5, &format!("已处理 {} reads", total_reads));
                }
            }
        }

        progress_callback(0.8, "正在分析 k-mer 丰度...");

        let unique_kmers = kmer_counts.len() as u64;

        // Top 50 高频 k-mers
        let mut kmer_vec: Vec<(Vec<u8>, u64)> = kmer_counts.into_iter().collect();
        kmer_vec.sort_by(|a, b| b.1.cmp(&a.1));

        let top_kmers: Vec<serde_json::Value> = kmer_vec
            .iter()
            .take(50)
            .map(|(kmer, count)| {
                serde_json::json!({
                    "kmer": String::from_utf8_lossy(kmer).to_string(),
                    "count": count,
                })
            })
            .collect();

        // 丰度-频率分布
        let mut abundance_dist: HashMap<u64, u64> = HashMap::new();
        for (_, count) in &kmer_vec {
            *abundance_dist.entry(*count).or_insert(0) += 1;
        }

        progress_callback(0.9, "正在生成报告...");

        let summary = serde_json::json!({
            "total_kmers": total_kmers,
            "unique_kmers": unique_kmers,
            "k": k,
            "top_kmers_count": top_kmers.len(),
        });

        let report = serde_json::json!({
            "summary": summary,
            "top_kmers": top_kmers,
            "abundance_distribution": abundance_dist,
        });

        let report_path = std::env::temp_dir().join("kmer_report.json");
        tokio::fs::write(&report_path, serde_json::to_string_pretty(&report).unwrap()).await?;

        progress_callback(1.0, "K-mer 分析完成");

        // 构建结构化数据用于写入 kmer_results 表
        let structured = serde_json::json!({
            "k_value": k as i32,
            "total_kmers": total_kmers as i64,
            "unique_kmers": unique_kmers as i64,
            "top_kmers": top_kmers,
            "abundance_distribution": abundance_dist,
        });

        Ok(EngineOutput {
            summary,
            output_files: vec![OutputFile {
                name: "kmer_report.json".to_string(),
                local_path: report_path.to_string_lossy().to_string(),
                file_type: "json".to_string(),
            }],
            structured_data: Some(structured),
        })
    }

    fn estimate_resources(&self, input_size_bytes: u64, _params: &serde_json::Value) -> ResourceEstimate {
        let memory_mb = (input_size_bytes / 1024 / 1024 * 2).max(1024);
        ResourceEstimate {
            estimated_memory_mb: memory_mb,
            estimated_cpu_cores: 1,
            estimated_duration_secs: (input_size_bytes / 1024 / 1024 / 50).max(30),
        }
    }
}
