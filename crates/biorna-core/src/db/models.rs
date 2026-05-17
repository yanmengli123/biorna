//! 数据库模型定义

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum UserRole {
    Admin,
    User,
    Viewer,
}

impl From<String> for UserRole {
    fn from(s: String) -> Self {
        match s.as_str() {
            "admin" => UserRole::Admin,
            "viewer" => UserRole::Viewer,
            _ => UserRole::User,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub username: String,
    pub password_hash: String,
    pub display_name: Option<String>,
    pub institution: Option<String>,
    pub role: String,
    pub quota_bytes: i64,
    pub used_bytes: i64,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserSession {
    pub id: Uuid,
    pub user_id: Uuid,
    pub refresh_token: String,
    pub user_agent: Option<String>,
    pub ip_address: Option<String>,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Project {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub organism: Option<String>,
    pub sequencing_type: Option<String>,
    pub is_public: bool,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Sample {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub condition_label: Option<String>,
    pub replicate: Option<i32>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FileStatus {
    Uploading,
    Completed,
    Failed,
    Deleted,
}

impl From<String> for FileStatus {
    fn from(s: String) -> Self {
        match s.as_str() {
            "completed" => FileStatus::Completed,
            "failed" => FileStatus::Failed,
            "deleted" => FileStatus::Deleted,
            _ => FileStatus::Uploading,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct FileRecord {
    pub id: Uuid,
    pub sample_id: Option<Uuid>,
    pub user_id: Uuid,
    pub original_name: String,
    pub storage_key: String,
    pub file_type: String,
    pub size_bytes: i64,
    pub checksum_sha256: Option<String>,
    pub upload_status: String,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AnalysisStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl From<String> for AnalysisStatus {
    fn from(s: String) -> Self {
        match s.as_str() {
            "running" => AnalysisStatus::Running,
            "completed" => AnalysisStatus::Completed,
            "failed" => AnalysisStatus::Failed,
            "cancelled" => AnalysisStatus::Cancelled,
            _ => AnalysisStatus::Pending,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisType {
    Qc,
    Kmer,
    Trim,
    Quantify,
    De,
}

impl From<String> for AnalysisType {
    fn from(s: String) -> Self {
        match s.as_str() {
            "kmer" => AnalysisType::Kmer,
            "trim" => AnalysisType::Trim,
            "quantify" => AnalysisType::Quantify,
            "de" => AnalysisType::De,
            _ => AnalysisType::Qc,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Analysis {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub user_id: Uuid,
    pub analysis_type: String,
    pub name: Option<String>,
    pub input_file_ids: Vec<Uuid>,
    pub parameters: serde_json::Value,
    pub status: String,
    pub progress: Option<f32>,
    pub progress_message: Option<String>,
    pub result_summary: Option<serde_json::Value>,
    pub result_files: Option<serde_json::Value>,
    pub error_message: Option<String>,
    pub worker_id: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub cpu_time_ms: Option<i32>,
    pub memory_peak_mb: Option<i32>,
    pub priority: i32,
    pub retry_count: i32,
    pub max_retries: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AnalysisEvent {
    pub id: i64,
    pub analysis_id: Uuid,
    pub event_type: String,
    pub message: Option<String>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct QcResult {
    pub id: Uuid,
    pub analysis_id: Uuid,
    pub total_reads: i64,
    pub total_bases: i64,
    pub gc_content: f32,
    pub avg_read_length: f32,
    pub n_content: Option<f32>,
    pub quality_data: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ExpressionResult {
    pub id: Uuid,
    pub analysis_id: Uuid,
    pub gene_id: String,
    pub gene_name: Option<String>,
    pub raw_count: i32,
    pub tpm: f32,
    pub fpkm: Option<f32>,
    pub gene_length: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DeResult {
    pub id: Uuid,
    pub analysis_id: Uuid,
    pub gene_id: String,
    pub gene_name: Option<String>,
    pub base_mean: Option<f32>,
    pub log2_fold_change: Option<f32>,
    pub p_value: Option<f64>,
    pub padj: Option<f64>,
    pub significant: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct KmerResult {
    pub id: Uuid,
    pub analysis_id: Uuid,
    pub k_value: i32,
    pub total_kmers: i64,
    pub unique_kmers: i64,
    pub top_kmers: serde_json::Value,
    pub abundance_dist: serde_json::Value,
    pub gc_distribution: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditLog {
    pub id: i64,
    pub timestamp: DateTime<Utc>,
    pub user_id: Option<Uuid>,
    pub action: String,
    pub resource_type: Option<String>,
    pub resource_id: Option<Uuid>,
    pub details: serde_json::Value,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub result: String,
    pub error_message: Option<String>,
}
