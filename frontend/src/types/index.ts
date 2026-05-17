// 用户类型
export interface User {
  id: string;
  email: string;
  username: string;
  display_name: string | null;
  institution: string | null;
  role: string;
  quota_bytes: number;
  used_bytes: number;
  created_at: string;
}

// 项目类型
export interface Project {
  id: string;
  user_id: string;
  name: string;
  description: string | null;
  organism: string | null;
  sequencing_type: string | null;
  is_public: boolean;
  tags: string[];
  created_at: string;
  updated_at: string;
}

// 样本类型
export interface Sample {
  id: string;
  project_id: string;
  name: string;
  condition_label: string | null;
  replicate: number | null;
  metadata: Record<string, unknown>;
  created_at: string;
}

// 文件类型
export interface FileRecord {
  id: string;
  user_id: string;
  sample_id: string | null;
  original_name: string;
  file_type: string;
  size_bytes: number;
  checksum_sha256: string | null;
  upload_status: string;
  created_at: string;
}

// 分析类型
export interface Analysis {
  id: string;
  project_id: string | null;
  user_id: string;
  analysis_type: string;
  name: string | null;
  input_file_ids: string[];
  parameters: Record<string, unknown>;
  status: "pending" | "running" | "completed" | "failed" | "cancelled";
  progress: number | null;
  progress_message: string | null;
  result_summary: Record<string, unknown> | null;
  result_files: Record<string, unknown> | null;
  error_message: string | null;
  started_at: string | null;
  completed_at: string | null;
  created_at: string;
  updated_at: string;
}

// 分析事件类型
export interface AnalysisEvent {
  id: number;
  event_type: string;
  message: string | null;
  metadata: Record<string, unknown>;
  created_at: string;
}

// 用户统计类型
export interface UserStats {
  total_analyses: number;
  pending_analyses: number;
  running_analyses: number;
  completed_analyses: number;
  failed_analyses: number;
  storage_used: number;
  storage_quota: number;
}

// API 响应类型
export interface ApiResponse<T> {
  data: T;
}

export interface ApiError {
  error: string;
  code: string;
  request_id: string;
}

// 分析类型枚举
export const AnalysisTypes = {
  qc: {
    label: "质量控制",
    description: "分析测序数据质量，包括 GC 含量、read 长度分布、质量分数分布",
    icon: "Activity",
  },
  kmer: {
    label: "K-mer 分析",
    description: "统计 k-mer 丰度分布，识别高频序列模式",
    icon: "BarChart3",
  },
  trim: {
    label: "Read 修剪",
    description: "去除低质量碱基和接头序列",
    icon: "Scissors",
  },
  quantify: {
    label: "表达定量",
    description: "计算基因表达量（TPM、FPKM）",
    icon: "Calculator",
  },
  de: {
    label: "差异表达",
    description: "识别差异表达基因，计算 log2FC 和 p-value",
    icon: "TrendingUp",
  },
} as const;

export type AnalysisType = keyof typeof AnalysisTypes;
