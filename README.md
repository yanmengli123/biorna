# BioRNA - 转录组分析可视化平台

基于 Rust 后端 + Next.js 前端的高性能生物信息学转录组分析 Web 平台。

## 核心特性

- **Rust 分析引擎**：性能远超 Python 方案，相同分析任务快 5-10 倍
- **现代化 Web UI**：深色主题、实时进度、交互式图表
- **开箱即用**：Docker Compose 一键部署
- **企业级架构**：支持多用户、权限控制、水平扩展

## 技术栈

### 后端
- **Web 框架**：Axum 0.7 + Tokio
- **数据库**：PostgreSQL 16 + SQLx
- **缓存/队列**：Redis 7
- **文件存储**：MinIO (S3 兼容)
- **认证**：JWT + Argon2
- **生信库**：needletail, noodles, bio

### 前端
- **框架**：Next.js 14 + TypeScript
- **UI**：shadcn/ui + Tailwind CSS
- **可视化**：ECharts 5
- **状态管理**：Zustand + TanStack Query

## 快速开始

### 前置要求

- Docker 和 Docker Compose
- 已运行的 PostgreSQL 16 容器（端口 5433）

### 1. 初始化数据库

```bash
cd biorna
chmod +x scripts/init-db.sh
./scripts/init-db.sh
```

### 2. 启动服务

```bash
# 启动 Redis 和 MinIO
docker compose up -d

# 复制环境变量
cp .env.example .env

# 开发模式运行 API
cargo run --bin biorna-api

# 开发模式运行 Worker
cargo run --bin biorna-worker

# 开发模式运行前端
cd frontend
npm install
npm run dev
```

### 3. 访问服务

- 前端：http://localhost:3000
- API：http://localhost:8000
- MinIO Console：http://localhost:9003

### 4. 默认管理员

- 邮箱：admin@biorna.io
- 密码：admin123

## 项目结构

```
biorna/
├── Cargo.toml                  # Workspace 根
├── crates/
│   ├── biorna-core/            # 共享核心库
│   ├── biorna-api/             # Web API 服务
│   ├── biorna-worker/          # 分析 Worker
│   └── biorna-migration/       # 数据库迁移
├── migrations/                 # SQL 迁移文件
├── frontend/                   # Next.js 前端
├── docker/                     # Docker 配置
└── monitoring/                 # 监控配置
```

## API 文档

### 认证

```bash
# 注册
POST /api/auth/register
{
  "email": "user@example.com",
  "username": "user",
  "password": "password123"
}

# 登录
POST /api/auth/login
{
  "email": "user@example.com",
  "password": "password123"
}
```

### 项目管理

```bash
# 获取项目列表
GET /api/projects

# 创建项目
POST /api/projects
{
  "name": "My Project",
  "organism": "Homo sapiens",
  "sequencing_type": "RNA-seq"
}
```

### 文件上传

```bash
# 上传文件
POST /api/files/upload
Content-Type: multipart/form-data
```

### 分析任务

```bash
# 创建分析任务
POST /api/analyses
{
  "analysis_type": "qc",
  "input_file_ids": ["uuid1", "uuid2"],
  "parameters": {}
}

# WebSocket 实时进度
ws://localhost:8000/api/ws/analysis/{id}?token=xxx
```

## 分析类型

| 类型 | 说明 | 参数 |
|------|------|------|
| `qc` | 质量控制 | 无 |
| `kmer` | K-mer 分析 | `k`: k-mer 大小（默认 21） |
| `trim` | Read 修剪 | `min_quality`, `min_length` |
| `quantify` | 表达定量 | `reference` |
| `de` | 差异表达 | `control_samples`, `treatment_samples` |

## Docker 部署

```bash
# 构建镜像
docker compose -f docker-compose.prod.yml build

# 启动服务
docker compose -f docker-compose.prod.yml up -d
```

## 开发指南

### 运行测试

```bash
# Rust 测试
cargo test

# 前端测试
cd frontend
npm test
```

### 代码检查

```bash
# Rust
cargo clippy

# 前端
cd frontend
npm run lint
```

## 许可证

MIT License
