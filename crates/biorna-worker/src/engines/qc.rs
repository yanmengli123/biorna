//! QC 分析引擎

use async_trait::async_trait;
use needletail::parse_fastx_file;
use std::collections::HashMap;
use std::path::Path;

use super::traits::{AnalysisEngine, EngineError, EngineOutput, OutputFile, ResourceEstimate};

pub struct QcEngine;

impl QcEngine {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl AnalysisEngine for QcEngine {
    fn engine_type(&self) -> &str {
        "qc"
    }

    fn validate_params(&self, _params: &serde_json::Value) -> Result<(), EngineError> {
        Ok(())
    }

    async fn execute(
        &self,
        input_files: &[&Path],
        _params: &serde_json::Value,
        progress_callback: Box<dyn Fn(f32, &str) + Send + Sync>,
    ) -> Result<EngineOutput, EngineError> {
        let mut total_reads: u64 = 0;
        let mut total_bases: u64 = 0;
        let mut gc_count: u64 = 0;
        let mut n_count: u64 = 0;

        // 每个位置的质量分数统计
        let mut quality_scores: HashMap<usize, Vec<u8>> = HashMap::new();

        // Read 长度分布
        let mut length_dist: HashMap<u64, u64> = HashMap::new();

        for file_path in input_files {
            let mut reader = parse_fastx_file(file_path)
                .map_err(|e| EngineError::ParseError(format!("解析 FASTQ 失败: {}", e)))?;

            while let Some(record) = reader.next() {
                let record = record
                    .map_err(|e| EngineError::ParseError(format!("读取记录失败: {}", e)))?;

                let seq = record.seq();
                let qual = record.qual().unwrap_or_default();

                total_reads += 1;
                total_bases += seq.len() as u64;

                // 统计 GC 和 N
                for &base in seq.iter() {
                    match base {
                        b'G' | b'C' | b'g' | b'c' => gc_count += 1,
                        b'N' | b'n' => n_count += 1,
                        _ => {}
                    }
                }

                // 统计质量分数
                for (pos, &q) in qual.iter().enumerate() {
                    quality_scores.entry(pos).or_default().push(q);
                }

                // 统计长度分布
                *length_dist.entry(seq.len() as u64).or_default() += 1;

                // 每 100,000 reads 更新进度
                if total_reads % 100_000 == 0 {
                    progress_callback(0.5, &format!("已处理 {} reads", total_reads));
                }
            }
        }

        progress_callback(0.8, "正在计算统计数据...");

        // 计算质量分数统计
        let mut quality_data = serde_json::json!({});
        for (pos, scores) in quality_scores.iter() {
            let mut sorted = scores.clone();
            sorted.sort();

            let len = sorted.len();
            if len > 0 {
                let mean: f64 = sorted.iter().map(|&x| x as f64).sum::<f64>() / len as f64;
                let median = sorted[len / 2] as f64;
                let q25 = sorted[len / 4] as f64;
                let q75 = sorted[3 * len / 4] as f64;

                quality_data[pos.to_string()] = serde_json::json!({
                    "mean": mean,
                    "median": median,
                    "q25": q25,
                    "q75": q75,
                    "min": sorted[0],
                    "max": sorted[len - 1],
                });
            }
        }

        // 计算平均值
        let gc_content = if total_bases > 0 {
            gc_count as f64 / total_bases as f64
        } else {
            0.0
        };

        let n_content = if total_bases > 0 {
            n_count as f64 / total_bases as f64
        } else {
            0.0
        };

        let avg_read_length = if total_reads > 0 {
            total_bases as f64 / total_reads as f64
        } else {
            0.0
        };

        progress_callback(0.9, "正在生成报告...");

        // 构建摘要
        let summary = serde_json::json!({
            "total_reads": total_reads,
            "total_bases": total_bases,
            "gc_content": gc_content,
            "n_content": n_content,
            "avg_read_length": avg_read_length,
        });

        // 生成报告文件
        let report = serde_json::json!({
            "summary": summary,
            "quality_by_position": quality_data,
            "read_length_distribution": length_dist,
        });

        let report_path = std::env::temp_dir().join("qc_report.json");
        tokio::fs::write(&report_path, serde_json::to_string_pretty(&report).unwrap()).await?;

        progress_callback(1.0, "QC 分析完成");

        // 构建结构化数据用于写入 qc_results 表
        let structured = serde_json::json!({
            "total_reads": total_reads as i64,
            "total_bases": total_bases as i64,
            "gc_content": gc_content as f32,
            "avg_read_length": avg_read_length as f32,
            "n_content": n_content as f32,
            "quality_data": quality_data,
        });

        Ok(EngineOutput {
            summary,
            output_files: vec![OutputFile {
                name: "qc_report.json".to_string(),
                local_path: report_path.to_string_lossy().to_string(),
                file_type: "json".to_string(),
            }],
            structured_data: Some(structured),
        })
    }

    fn estimate_resources(&self, input_size_bytes: u64, _params: &serde_json::Value) -> ResourceEstimate {
        ResourceEstimate {
            estimated_memory_mb: (input_size_bytes / 1024 / 1024).max(512),
            estimated_cpu_cores: 1,
            estimated_duration_secs: (input_size_bytes / 1024 / 1024 / 100).max(10),
        }
    }
}
