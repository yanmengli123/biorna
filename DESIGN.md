# BioRNA 项目设计文档

## 一、项目概述

### 1.1 项目定位

BioRNA 是一个企业级生物信息学转录组分析可视化 Web 平台。用户可以上传 FASTQ 测序数据文件，选择分析类型（质控、k-mer 分析、表达定量、差异表达等），平台在后端执行分析，前端实时展示可视化结果。

### 1.2 核心卖点

- **Rust 分析引擎**：性能远超 Python 方案，相同分析任务快 5-10 倍
- **现代化 Web UI**：深色主题、实时进度、交互式图表
- **开箱即用**：Docker Compose 一键部署，无需复杂配置
- **企业级架构**：支持多用户、权限控制、审计日志、水平扩展

### 1.3 目标用户

- 生物信息学研究人员
- 实验室技术员
- 高校/研究所科研团队
- 生物技术公司研发部门

---

## 二、技术架构

### 2.1 整体架构图

```
┌─────────────────────────────────────────────────────────────────────────┐
│                              用户层                                      │
├─────────────────────────────────────────────────────────────────────────┤
│  Web Browser    │  CLI Tool  │  API Client (Python/R)                   │
└────────┬────────┴──────┬─────┴────────────┬─────────────────────────────┘
         │               │                  │
         ▼               ▼                  ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                           接入层 (Nginx)                                 │
│  ┌─────────┐  ┌──────────┐  ┌───────────┐                              │
│  │  TLS    │  │ Rate     │  │  Gzip     │                              │
│  │  终止   │  │ Limiting │  │  压缩     │                              │
│  └─────────┘  └──────────┘  └───────────┘                              │
└────────────────────────┬────────────────────────────────────────────────┘
                         │
         ┌───────────────┼───────────────┐
         ▼               ▼               ▼
┌─────────────────┐ ┌─────────────┐ ┌─────────────┐
│   API Service   │ │  Frontend   │ │  WebSocket  │
│   (Axum)        │ │  (Next.js)  │ │  Service    │
│   - REST API    │ │  - App Router│ │  - 实时推送 │
│   - 认证授权    │ │  - SSR/CSR  │ │  - 进度订阅 │
└────────┬────────┘ └─────────────┘ └──────┬──────┘
         │                                  │
         └──────────────┬───────────────────┘
                        │
         ┌──────────────┼───────────────┬───────────────┐
         ▼              ▼               ▼               ▼
┌─────────────────┐ ┌──────────┐ ┌─────────────┐ ┌─────────────┐
│ PostgreSQL 16   │ │  Redis 7 │ │    MinIO    │ │  Worker     │
│ (主数据库)      │ │ (缓存/队列)│ │ (文件存储)  │ │ (分析引擎)  │
│ - 用户/项目     │ │ - Session │ │ - FASTQ     │ │ - QC        │
│ - 元数据/结果   │ │ - Task Q  │ │ - BAM/结果  │ │ - K-mer     │
│ - 审计日志      │ │ - PubSub  │ │             │ │ - DE        │
└─────────────────┘ └──────────┘ └─────────────┘ └─────────────┘
```

### 2.2 技术栈选型

#### 后端（Rust）

| 组件 | 技术选型 | 选型理由 |
|------|----------|----------|
| Web 框架 | Axum 0.7 | Tokio 生态最成熟，类型安全，性能优秀 |
| 数据库 | PostgreSQL 16 + SQLx | 编译时 SQL 校验，类型安全，PostgreSQL 生态完善 |
| 缓存/队列 | Redis 7 | 轻量级，Streams 支持消费者组，Pub/Sub 支持实时推送 |
| 文件存储 | MinIO | S3 兼容 API，自托管，无供应商锁定 |
| 认证 | JWT + Argon2 | 无状态 JWT + 安全密码哈希 |
| 生信库 | needletail + noodles + bio | Rust 生态最成熟的生信库 |
| 日志 | tracing | 结构化日志，支持 OpenTelemetry |

#### 前端（Next.js）

| 组件 | 技术选型 | 选型理由 |
|------|----------|----------|
| 框架 | Next.js 14 App Router | SSR/CSR 混合，SEO 友好，React Server Components |
| UI 库 | shadcn/ui + Tailwind CSS | 可定制，无运行时，深色主题支持好 |
| 可视化 | ECharts 5 | 生信图表支持好（火山图、热图、箱线图） |
| 状态管理 | Zustand + TanStack Query | Zustand 管客户端状态，TanStack Query 管服务端缓存 |
| 大文件上传 | tus-js-client | 断点续传，工业标准 |

#### 基础设施

| 组件 | 技术选型 | 选型理由 |
|------|----------|----------|
| 容器化 | Docker + Docker Compose | 开发环境简单，一键部署 |
| 反向代理 | Nginx | 成熟稳定，SSL 终止，限流，负载均衡 |
| 监控 | Prometheus + Grafana | 业界标准，生态完善 |
| 日志聚合 | Loki | 与 Grafana 集成好，资源占用低 |

### 2.3 关键设计决策

#### 决策 1：PostgreSQL vs ClickHouse（分析结果存储）

**选择**：PostgreSQL

**理由**：
- MVP 阶段数据量可控（单用户 GB 级）
- PostgreSQL JSONB 可以灵活存储不同分析类型的结构化结果
- 减少运维复杂度，不需要额外维护 ClickHouse
- 后续可通过表分区和索引优化应对数据增长

**迁移路径**：
- 当单表超过 1 亿行或查询 P95 > 1s 时，引入 ClickHouse
- 分析结果写入 ClickHouse，元数据保留在 PostgreSQL

#### 决策 2：Redis Streams vs NATS vs RabbitMQ（任务队列）

**选择**：Redis Streams

**理由**：
- 已在技术栈中（Redis 用于缓存和 Pub/Sub），减少组件数量
- Streams 原生支持消费者组、消息确认、持久化
- 性能足够（单实例 10 万+ msg/s）
- 比 Kafka 轻量，适合中小规模

**迁移路径**：
- 当需要跨数据中心复制或百万级 msg/s 时，迁移到 NATS JetStream

#### 决策 3：单体 Worker vs 微服务 Worker

**选择**：单体 Worker + 引擎插件化

**理由**：
- 不同引擎的资源需求差异大（QC 4GB，DE 可能 16GB）
- 但微服务化增加运维复杂度
- 通过 `AnalysisEngine` trait 实现引擎解耦，支持独立扩展

**迁移路径**：
- 当单 Worker 无法满足并发需求时，拆分为独立 Worker 进程
- 每个 Worker 进程只注册特定引擎，通过环境变量配置

#### 决策 4：JWT 有状态 vs 无状态

**选择**：Access Token 无状态 + Refresh Token 有状态

**理由**：
- Access Token 短期有效（1 小时），无需数据库查询验证
- Refresh Token 存数据库，支持多设备登录和强制下线
- WebSocket 连接用 query parameter 传递 token

---

## 三、数据库设计

### 3.1 ER 图

```
┌─────────────────┐       ┌─────────────────┐
│     users       │       │  user_sessions   │
├─────────────────┤       ├─────────────────┤
│ id (PK, UUID)   │◄──┐   │ id (PK, UUID)   │
│ email (UNIQUE)   │   └───│ user_id (FK)    │
│ username (UNIQUE)│       │ refresh_token   │
│ password_hash    │       │ expires_at      │
│ role             │       └─────────────────┘
│ quota_bytes      │
│ used_bytes       │
└────────┬────────┘
         │
         │ 1:N
         ▼
┌─────────────────┐       ┌─────────────────┐
│    projects     │       │    samples       │
├─────────────────┤       ├─────────────────┤
│ id (PK, UUID)   │◄──┐   │ id (PK, UUID)   │
│ user_id (FK)    │   └───│ project_id (FK) │
│ name             │       │ name             │
│ organism         │       │ condition_label  │
│ sequencing_type  │       │ replicate        │
│ tags             │       │ metadata         │
└────────┬────────┘       └────────┬────────┘
         │                          │
         │ 1:N                      │ 1:N
         ▼                          ▼
┌─────────────────┐       ┌─────────────────┐
│   analyses      │       │     files        │
├─────────────────┤       ├─────────────────┤
│ id (PK, UUID)   │       │ id (PK, UUID)   │
│ user_id (FK)    │       │ user_id (FK)    │
│ project_id (FK) │       │ sample_id (FK)  │
│ analysis_type   │       │ original_name    │
│ input_file_ids[]│       │ storage_key      │
│ parameters      │       │ file_type        │
│ status           │       │ size_bytes       │
│ progress         │       │ upload_status    │
│ result_summary   │       └─────────────────┘
└────────┬────────┘
         │ 1:N
         ▼
┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐
│  qc_results     │  │ expression_     │  │  de_results     │
├─────────────────┤  │ results         │  ├─────────────────┤
│ id (PK)         │  ├─────────────────┤  │ id (PK)         │
│ analysis_id (FK)│  │ id (PK)         │  │ analysis_id (FK)│
│ total_reads     │  │ analysis_id (FK)│  │ gene_id         │
│ total_bases     │  │ gene_id         │  │ log2_fold_change│
│ gc_content       │  │ raw_count       │  │ p_value         │
│ quality_data     │  │ tpm             │  │ padj            │
└─────────────────┘  └─────────────────┘  │ significant     │
                                           └─────────────────┘
```

### 3.2 表设计要点

#### 分析结果分离

每种分析类型有独立的结果表：

- `qc_results`：质控统计（总 reads、GC 含量、质量分布）
- `expression_results`：表达定量（基因、raw count、TPM）
- `de_results`：差异表达（基因、log2FC、p-value）
- `kmer_results`：k-mer 分析（丰度分布、top k-mers）

**理由**：
- 不同分析类型的字段结构完全不同
- 专用表查询性能优于 JSONB
- 支持针对特定字段建索引

#### 文件引用方式

`analyses.input_file_ids` 使用 PostgreSQL 数组类型（UUID[]），而非关联表。

**理由**：
- 简化查询，单条 SQL 获取所有输入文件
- 分析任务的输入文件在创建后不会变更
- 不需要复杂的多对多关系管理

**限制**：
- 无法通过外键约束保证引用完整性
- 需要在应用层验证文件存在性

### 3.3 索引策略

```sql
-- 高频查询索引
CREATE INDEX idx_analyses_user_status ON analyses(user_id, status);
CREATE INDEX idx_analyses_pending ON analyses(priority DESC, created_at ASC) WHERE status = 'pending';
CREATE INDEX idx_files_user_completed ON files(user_id, created_at DESC) WHERE upload_status = 'completed';

-- 分析结果索引
CREATE INDEX idx_expression_analysis ON expression_results(analysis_id);
CREATE INDEX idx_de_significant ON de_results(analysis_id) WHERE significant = true;
```

### 3.4 分区策略（未来扩展）

当单表超过 1000 万行时，按时间分区：

```sql
CREATE TABLE expression_results (...) PARTITION BY RANGE (created_at);
CREATE TABLE expression_results_2024_01 PARTITION OF expression_results
    FOR VALUES FROM ('2024-01-01') TO ('2024-02-01');
```

---

## 四、API 设计

### 4.1 RESTful 接口

#### 认证

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/api/auth/register` | 用户注册 |
| POST | `/api/auth/login` | 用户登录，返回 access_token + refresh_token |
| POST | `/api/auth/refresh` | 刷新 access_token |
| POST | `/api/auth/logout` | 注销（删除 refresh_token） |

#### 项目管理

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/projects` | 获取项目列表（分页） |
| POST | `/api/projects` | 创建项目 |
| GET | `/api/projects/:id` | 获取项目详情（含 samples、files、analyses） |
| PUT | `/api/projects/:id` | 更新项目 |
| DELETE | `/api/projects/:id` | 删除项目 |
| POST | `/api/projects/:id/samples` | 创建样本 |

#### 文件管理

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/api/files/upload` | 上传文件（multipart/form-data） |
| GET | `/api/files` | 获取文件列表 |
| GET | `/api/files/:id` | 获取文件详情 |
| GET | `/api/files/:id/download` | 下载文件（预签名 URL 重定向） |
| DELETE | `/api/files/:id` | 软删除文件 |

#### 分析任务

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/api/analyses` | 创建分析任务（入队 Redis） |
| GET | `/api/analyses` | 获取分析列表（支持 status 过滤） |
| GET | `/api/analyses/:id` | 获取分析详情（含结果） |
| POST | `/api/analyses/:id/cancel` | 取消分析 |
| GET | `/api/analyses/:id/events` | 获取分析事件日志 |

#### WebSocket

| 路径 | 说明 |
|------|------|
| `/api/ws/analysis/:id?token=xxx` | 实时进度推送 |

### 4.2 请求/响应格式

#### 创建分析任务

```json
// POST /api/analyses
{
  "project_id": "uuid",
  "analysis_type": "qc",
  "name": "Sample A QC",
  "input_file_ids": ["uuid1", "uuid2"],
  "parameters": {},
  "priority": 5
}

// Response
{
  "id": "uuid",
  "status": "pending",
  "progress": 0.0,
  "created_at": "2024-01-01T00:00:00Z"
}
```

#### WebSocket 消息格式

```json
// Server -> Client
{
  "analysis_id": "uuid",
  "progress": 0.45,
  "message": "正在处理 read 450000/1000000...",
  "timestamp": "2024-01-01T00:05:00Z"
}

// Client -> Server
"cancel"  // 取消分析
```

### 4.3 错误响应格式

```json
{
  "error": "未找到",
  "code": "NOT_FOUND",
  "request_id": "uuid",
  "details": "Analysis with id xxx not found"
}
```

---

## 五、后端设计

### 5.1 Workspace 结构

```
biorna/
├── Cargo.toml                  # Workspace 根
├── crates/
│   ├── biorna-core/            # 共享核心库
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── config.rs       # 配置加载
│   │       ├── db/             # 数据库模型和仓库
│   │       ├── auth/           # JWT + 密码
│   │       ├── queue/          # Redis 队列
│   │       ├── storage/        # MinIO 存储
│   │       └── bio/            # 生信工具函数
│   │
│   ├── biorna-api/             # Web API 服务
│   │   └── src/
│   │       ├── main.rs         # 启动入口
│   │       ├── app.rs          # Router 构建
│   │       ├── middleware/     # 认证、限流、请求ID
│   │       ├── routes/         # 路由处理器
│   │       └── error.rs        # 错误类型
│   │
│   ├── biorna-worker/          # 分析 Worker
│   │   └── src/
│   │       ├── main.rs         # Worker 入口
│   │       ├── dispatcher.rs   # 任务调度
│   │       ├── executor.rs     # 引擎执行器
│   │       ├── engines/        # 分析引擎
│   │       │   ├── traits.rs   # AnalysisEngine trait
│   │       │   ├── qc.rs       # 质控引擎
│   │       │   ├── kmer.rs     # k-mer 引擎
│   │       │   ├── trim.rs     # 修剪引擎
│   │       │   ├── quantify.rs # 定量引擎
│   │       │   └── de.rs       # 差异表达引擎
│   │       └── progress.rs     # 进度推送
│   │
│   └── biorna-migration/       # 数据库迁移工具
│       └── src/main.rs
```

### 5.2 核心 Trait 设计

#### AnalysisEngine

```rust
#[async_trait]
pub trait AnalysisEngine: Send + Sync {
    /// 引擎类型标识
    fn engine_type(&self) -> &str;

    /// 验证参数
    fn validate_params(&self, params: &serde_json::Value) -> Result<(), String>;

    /// 执行分析
    async fn execute(
        &self,
        input_files: &[&Path],
        params: &serde_json::Value,
        progress_callback: Box<dyn Fn(f32, &str) + Send + Sync>,
    ) -> Result<EngineOutput, EngineError>;

    /// 资源预估
    fn estimate_resources(
        &self,
        input_size_bytes: u64,
        params: &serde_json::Value,
    ) -> ResourceEstimate;
}
```

#### 任务队列接口

```rust
#[async_trait]
pub trait TaskQueue: Send + Sync {
    async fn enqueue(&self, task: &TaskMessage) -> Result<String>;
    async fn dequeue(&self, consumer: &str) -> Result<Option<(String, TaskMessage)>>;
    async fn ack(&self, msg_id: &str) -> Result<()>;
    async fn publish_progress(&self, analysis_id: Uuid, progress: f32, message: &str);
}
```

#### 对象存储接口

```rust
#[async_trait]
pub trait ObjectStorage: Send + Sync {
    async fn upload(&self, key: &str, data: &[u8], content_type: &str) -> Result<()>;
    async fn download(&self, key: &str) -> Result<Vec<u8>>;
    async fn download_to_file(&self, key: &str, path: &Path) -> Result<()>;
    async fn presigned_url(&self, key: &str, expiry_secs: u32) -> Result<String>;
    async fn delete(&self, key: &str) -> Result<()>;
    async fn exists(&self, key: &str) -> Result<bool>;
}
```

### 5.3 Worker 任务流

```
1. XREADGROUP 从 Redis 消费任务（阻塞 5 秒）
2. 查询数据库获取分析详情和输入文件信息
3. 更新状态为 running，记录 started_at
4. 从 MinIO 下载输入文件到临时目录
5. 根据 analysis_type 选择引擎执行
6. 引擎执行过程中通过 Redis Pub/Sub 推送进度
7. 执行完成后将结果文件上传到 MinIO
8. 更新数据库（status=completed, result_summary, result_files）
9. XACK 确认消息
10. 如果出错：更新 status=failed, error_message，检查是否需要重试
```

### 5.4 分析引擎实现

#### QC 引擎

```
输入：FASTQ 文件
处理：
  - 流式读取（needletail parse_fastx_file）
  - 每 100,000 reads 更新一次进度
  - 统计：total_reads, total_bases, gc_content, n_content
  - 每个位置的质量分数统计：mean, median, q25, q75
  - Read 长度分布
输出：
  - qc_results 表
  - JSON 报告文件
```

#### K-mer 引擎

```
输入：FASTQ 文件 + k 值（默认 21）
处理：
  - 流式读取 FASTQ
  - 使用 canonical k-mer（正向和反向互补中字典序较小的）
  - HashMap 统计频率
  - Top 50 高频 k-mers
  - 丰度-频率分布
输出：
  - kmer_results 表
  - JSON 报告文件
```

#### 差异表达引擎

```
输入：两组表达矩阵（control vs treatment）
处理：
  - 简化版 t-test 检验
  - 计算 log2 fold change
  - BH correction 计算 adjusted p-value
  - 标记 significant（padj < 0.05 & |log2FC| > 1）
输出：
  - de_results 表
  - TSV 报告文件
```

---

## 六、前端设计

### 6.1 页面结构

```
/app
├── layout.tsx              # 根布局（深色主题、字体、Provider）
├── page.tsx                # 仪表盘（统计概览、最近分析）
├── login/page.tsx          # 登录页
├── register/page.tsx       # 注册页
├── projects/
│   ├── page.tsx            # 项目列表
│   ├── new/page.tsx        # 创建项目
│   └── [id]/page.tsx       # 项目详情（tabs：样本、文件、分析）
├── upload/page.tsx         # 文件上传
└── analyze/
    ├── new/page.tsx        # 新建分析（多步骤表单）
    └── [id]/page.tsx       # 分析结果（图表展示）
```

### 6.2 设计规范

#### 色彩系统

```
背景色：
  - 主背景：#0a0a0f
  - 表面色：#12121a
  - 卡片色：#1a1a26

强调色：
  - 翡翠绿（主）：#22d3a7
  - 靛蓝（辅）：#4a3aff
  - 橙色（警告）：#ffa502
  - 红色（危险）：#ff4757

文本色：
  - 主文本：#e0e0e8
  - 次文本：#8a8aa0
  - 禁用文本：#4a4a60

边框：
  - 默认：#2a2a3a
  - 悬停：#3a3a4a
  - 焦点：#22d3a7
```

#### 字体

```
代码/数字：JetBrains Mono
中文正文：Noto Sans SC
```

#### 组件规范

```
卡片：
  - 背景：#12121a
  - 边框：1px solid #2a2a3a
  - 圆角：12px
  - 阴影：0 4px 6px rgba(0,0,0,0.1)

按钮：
  - 主按钮：bg-emerald-500 hover:bg-emerald-600
  - 次按钮：bg-gray-700 hover:bg-gray-600
  - 圆角：8px
  - 高度：40px

输入框：
  - 背景：#0a0a0f
  - 边框：1px solid #2a2a3a
  - 焦点边框：#22d3a7
  - 圆角：8px
```

#### 动画

```
页面过渡：从下方淡入滑上（300ms ease-out）
卡片悬停：轻微上移 + 阴影增强（200ms）
加载状态：骨架屏（pulse 动画）
进度条：平滑过渡（500ms）
```

### 6.3 核心图表组件

#### QC 图表

| 组件 | 用途 | ECharts 类型 |
|------|------|-------------|
| QualityBoxPlot | 每个位置的质量分数箱线图 | Boxplot |
| ReadLengthHist | Read 长度分布直方图 | Bar |
| GCContentChart | GC 含量分布曲线 | Line |

#### K-mer 图表

| 组件 | 用途 | ECharts 类型 |
|------|------|-------------|
| KmerAbundance | 丰度-频率曲线（对数 Y 轴） | Scatter |
| KmerTopBar | Top 30 k-mers 水平柱状图 | Bar (horizontal) |

#### 差异表达图表

| 组件 | 用途 | ECharts 类型 |
|------|------|-------------|
| VolcanoPlot | 火山图（log2FC vs -log10(padj)） | Scatter |
| MAPlot | MA 图（mean expression vs log2FC） | Scatter |
| ExpressionHeatmap | 表达热图 | Heatmap |
| PCAPlot | PCA 主成分分析图 | Scatter |

### 6.4 实时进度设计

```
WebSocket 连接流程：
1. 用户进入分析详情页
2. 前端建立 WebSocket 连接 ws://host/api/ws/analysis/{id}?token=xxx
3. 后端验证 token 和权限
4. 后端订阅 Redis Pub/Sub 频道 biorna:progress:{analysis_id}
5. Worker 执行分析时发布进度消息
6. 后端转发消息到 WebSocket
7. 前端更新进度条和文字

自动重连策略：
- 断开后 1s 重试
- 指数退避：1s → 2s → 4s → 8s → max 30s
- 心跳：每 30s 发送 ping
```

### 6.5 新建分析多步骤表单

```
Step 1: 选择项目
  - 项目下拉列表（显示项目名 + 物种）

Step 2: 选择输入文件
  - 文件列表（checkbox 多选）
  - 显示文件名、大小、类型

Step 3: 选择分析类型
  - 卡片选择（图标 + 名称 + 简介）
  - QC / K-mer / Trimming / Expression / DE

Step 4: 配置参数
  - QC：无额外参数
  - K-mer：k 值（数字输入，默认 21）
  - Trimming：min_quality（滑块）、min_length（数字输入）
  - Expression：reference 参数
  - DE：选择两组样本、p-value 阈值、log2FC 阈值

Step 5: 确认并提交
  - 显示配置摘要
  - 提交按钮
```

---

## 七、安全设计

### 7.1 认证流程

```
登录流程：
1. 用户提交邮箱 + 密码
2. 后端验证密码（Argon2）
3. 生成 access_token（1 小时）+ refresh_token（30 天）
4. access_token 返回客户端，refresh_token 存数据库
5. 客户端后续请求带 Authorization: Bearer <access_token>

Token 刷新：
1. access_token 过期，客户端收到 401
2. 客户端用 refresh_token 请求 /api/auth/refresh
3. 后端验证 refresh_token 有效性
4. 生成新 access_token
5. 如果 refresh_token 也过期，跳转登录页
```

### 7.2 权限模型

```
角色：
- admin：管理员，可管理所有用户和资源
- user：普通用户，可管理自己的资源
- viewer：只读用户，只能查看公开资源

资源归属：
- 项目、文件、分析任务都关联 user_id
- 用户只能操作自己的资源
- 管理员可操作所有资源

WebSocket 权限：
- 连接时验证 token
- 验证用户有权限访问该分析（user_id 匹配或 admin）
```

### 7.3 安全措施

```
传输安全：
- Nginx SSL 终止（生产环境）
- HSTS 头

认证安全：
- Argon2id 密码哈希（内存硬，抗 GPU/ASIC）
- JWT 签名验证
- refresh_token 存数据库，支持强制下线

输入安全：
- 参数化查询（SQLx 编译时校验）
- 文件类型检测（magic bytes，不仅看扩展名）
- 请求体大小限制（Nginx client_max_body_size）

限流：
- API 30 req/s
- 登录 5 次失败后锁定 15 分钟
- 上传 2 req/min
```

---

## 八、可观测性设计

### 8.1 日志

```
结构化 JSON 日志：
{
  "timestamp": "2024-01-01T00:00:00Z",
  "level": "INFO",
  "message": "Analysis completed",
  "trace_id": "uuid",
  "span_id": "uuid",
  "user_id": "uuid",
  "analysis_id": "uuid",
  "analysis_type": "qc",
  "duration_ms": 1234
}

日志级别：
- ERROR：服务不可用、数据损坏
- WARN：重试成功、降级处理
- INFO：正常业务流程
- DEBUG：详细调试信息
```

### 8.2 指标（Prometheus）

```
API 指标：
- http_requests_total (counter)
- http_request_duration_seconds (histogram)
- http_request_size_bytes (histogram)
- http_response_size_bytes (histogram)

Worker 指标：
- biorna_tasks_total (counter, by type and status)
- biorna_task_duration_seconds (histogram, by type)
- biorna_queue_depth (gauge, by queue_type)

业务指标：
- biorna_analyses_created_total (counter)
- biorna_files_uploaded_total (counter)
- biorna_storage_usage_bytes (gauge, by user)
```

### 8.3 告警规则

```yaml
groups:
  - name: biorna_alerts
    rules:
      - alert: HighErrorRate
        expr: sum(rate(http_requests_total{status=~"5.."}[5m])) / sum(rate(http_requests_total[5m])) > 0.01
        for: 5m
        annotations:
          summary: "API error rate > 1%"

      - alert: QueueBacklog
        expr: biorna_queue_depth > 100
        for: 10m
        annotations:
          summary: "Task queue depth > 100"

      - alert: WorkerDown
        expr: up{job="biorna-worker"} == 0
        for: 2m
        annotations:
          summary: "Worker instance down"

      - alert: DiskSpaceLow
        expr: node_filesystem_avail_bytes{mountpoint="/data"} / node_filesystem_size_bytes{mountpoint="/data"} < 0.1
        for: 5m
        annotations:
          summary: "Disk space < 10%"
```

---

## 九、部署架构

### 9.1 开发环境

```
docker-compose.yml：
- biorna-redis (端口 6380)
- biorna-minio (API 9002, Console 9003)
- biorna-minio-init (创建 bucket)

PostgreSQL：使用现有 grc_postgres 容器（端口 5433）
  - 数据库：biorna
  - 用户：biorna_app
```

### 9.2 生产环境

```
docker-compose.prod.yml：
- nginx (80, 443)
- api x3 (负载均衡)
- worker x N (自动扩缩)
- frontend
- postgres (主从复制)
- redis (Sentinel)
- minio (分布式模式)
- prometheus
- grafana
- loki
```

### 9.3 Kubernetes 部署（规模化）

```yaml
# Worker 自动扩缩容
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: biorna-worker-hpa
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: biorna-worker
  minReplicas: 1
  maxReplicas: 10
  metrics:
    - type: Pods
      pods:
        metric:
          name: biorna_queue_depth
        target:
          type: AverageValue
          averageValue: "10"
```

---

## 十、开发计划

### Phase 1: MVP（4-6 周）

```
目标：验证核心功能，获取用户反馈

后端：
- [x] 用户认证（JWT + Argon2）
- [x] 项目 CRUD
- [x] 文件上传（单文件）
- [x] QC 分析引擎
- [x] 基础 API

前端：
- [x] 登录/注册页
- [x] 仪表盘
- [x] 项目列表/详情
- [x] 文件上传页
- [x] QC 结果展示（3 个图表）
```

### Phase 2: 核心功能（4-6 周）

```
目标：完善分析能力，提升用户体验

后端：
- [ ] K-mer 分析引擎
- [ ] 表达定量引擎
- [ ] 差异表达引擎
- [ ] WebSocket 实时进度
- [ ] 分片上传 + 断点续传

前端：
- [ ] 新建分析多步骤表单
- [ ] 实时进度条
- [ ] 火山图、热图、PCA 图
- [ ] 分析事件时间线
- [ ] 结果下载
```

### Phase 3: 企业级（4-6 周）

```
目标：满足企业安全和运维需求

后端：
- [ ] 审计日志
- [ ] API Key 认证
- [ ] 存储配额限制
- [ ] 任务优先级队列
- [ ] 死信队列

前端：
- [ ] 用户管理（admin）
- [ ] 存储使用量展示
- [ ] 骨架屏加载
- [ ] 错误边界降级

基础设施：
- [ ] Prometheus + Grafana 监控
- [ ] Loki 日志聚合
- [ ] 告警规则配置
- [ ] SSL/TLS 配置
```

### Phase 4: 规模化（4-6 周）

```
目标：支持大规模用户和数据

后端：
- [ ] 数据库分区
- [ ] 读写分离
- [ ] Worker 自动扩缩容
- [ ] CDN 静态资源

前端：
- [ ] PWA 支持
- [ ] 离线缓存
- [ ] 国际化 (i18n)

基础设施：
- [ ] Kubernetes 部署
- [ ] 蓝绿部署
- [ ] 自动备份
- [ ] 灾难恢复
```

---

## 十一、性能指标

### SLO 定义

| 指标 | 目标 | 测量方式 |
|------|------|----------|
| API 可用性 | 99.9% | Prometheus uptime |
| API 延迟 P95 | < 500ms | http_request_duration_seconds |
| API 延迟 P99 | < 1s | http_request_duration_seconds |
| 文件上传速度 | > 50 MB/s | 上传监控 |
| QC 分析速度 | 1M reads/分钟 | 任务耗时 |
| WebSocket 延迟 | < 100ms | 端到端测量 |

### 容量规划

| 资源 | MVP | 正式版 | 大规模 |
|------|-----|--------|--------|
| 并发用户 | 10 | 100 | 1000 |
| 并发分析 | 4 | 20 | 100 |
| 存储容量 | 100GB | 1TB | 10TB |
| API 服务器 | 1 | 3 | 10+ |
| Worker 进程 | 1 | 4 | 20+ |

---

## 十二、风险与缓解

| 风险 | 影响 | 概率 | 缓解措施 |
|------|------|------|----------|
| 大文件 OOM | 服务崩溃 | 中 | 流式 I/O，不将整个文件加载到内存 |
| 队列积压 | 任务延迟 | 中 | Worker 自动扩缩容，死信队列 |
| 数据库连接池耗尽 | 服务不可用 | 低 | 连接池监控，连接超时配置 |
| MinIO 单点故障 | 文件不可用 | 低 | 分布式 MinIO，定期备份 |
| Redis 内存溢出 | 队列丢失 | 低 | maxmemory 配置，AOF 持久化 |
| 生信库 bug | 分析结果错误 | 中 | 单元测试，结果验证，参考工具对比 |
