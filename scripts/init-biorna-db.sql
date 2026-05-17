-- BioRNA 数据库初始化脚本
-- 在现有的 grc_postgres 容器中创建 biorna 数据库

-- 创建数据库（如果不存在）
-- 注意：这个脚本需要连接到 postgres 默认数据库执行

-- ============================================================
-- 如果从命令行执行，先运行：
-- docker exec -i grc_postgres psql -U postgres < scripts/init-biorna-db.sql
-- ============================================================

-- 创建 biorna 数据库
SELECT 'CREATE DATABASE biorna OWNER postgres'
WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = 'biorna')\gexec

-- 连接到 biorna 数据库后执行以下内容
\c biorna

-- 启用必要的扩展
CREATE EXTENSION IF NOT EXISTS "pgcrypto";
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- ============================================================
-- 用户表
-- ============================================================
CREATE TABLE IF NOT EXISTS users (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email           VARCHAR(255) NOT NULL UNIQUE,
    username        VARCHAR(100) NOT NULL UNIQUE,
    password_hash   VARCHAR(255) NOT NULL,
    display_name    VARCHAR(200),
    institution     VARCHAR(300),
    role            VARCHAR(20) NOT NULL DEFAULT 'user',
    quota_bytes     BIGINT NOT NULL DEFAULT 10737418240, -- 10GB
    used_bytes      BIGINT NOT NULL DEFAULT 0,
    is_active       BOOLEAN NOT NULL DEFAULT true,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 用户会话表（用于 refresh token）
CREATE TABLE IF NOT EXISTS user_sessions (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    refresh_token   VARCHAR(512) NOT NULL UNIQUE,
    user_agent      TEXT,
    ip_address      INET,
    expires_at      TIMESTAMPTZ NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_sessions_user ON user_sessions(user_id);
CREATE INDEX IF NOT EXISTS idx_sessions_token ON user_sessions(refresh_token);

-- ============================================================
-- 项目表
-- ============================================================
CREATE TABLE IF NOT EXISTS projects (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name            VARCHAR(300) NOT NULL,
    description     TEXT,
    organism        VARCHAR(200),
    sequencing_type VARCHAR(50),
    is_public       BOOLEAN NOT NULL DEFAULT false,
    tags            TEXT[] DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 样本表
CREATE TABLE IF NOT EXISTS samples (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id      UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name            VARCHAR(300) NOT NULL,
    condition_label VARCHAR(200),
    replicate       INTEGER DEFAULT 1,
    metadata        JSONB DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_projects_user ON projects(user_id);
CREATE INDEX IF NOT EXISTS idx_samples_project ON samples(project_id);

-- ============================================================
-- 文件表
-- ============================================================
CREATE TABLE IF NOT EXISTS files (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sample_id       UUID REFERENCES samples(id) ON DELETE SET NULL,
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    original_name   VARCHAR(500) NOT NULL,
    storage_key     VARCHAR(500) NOT NULL,
    file_type       VARCHAR(50) NOT NULL,
    size_bytes      BIGINT NOT NULL,
    checksum_sha256 VARCHAR(64),
    upload_status   VARCHAR(20) NOT NULL DEFAULT 'uploading',
    metadata        JSONB DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_files_user ON files(user_id);
CREATE INDEX IF NOT EXISTS idx_files_sample ON files(sample_id);
CREATE INDEX IF NOT EXISTS idx_files_status ON files(upload_status);

-- ============================================================
-- 分析任务表
-- ============================================================
CREATE TABLE IF NOT EXISTS analyses (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id      UUID REFERENCES projects(id) ON DELETE SET NULL,
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    analysis_type   VARCHAR(50) NOT NULL,
    name            VARCHAR(300),
    input_file_ids  UUID[] NOT NULL,
    parameters      JSONB NOT NULL DEFAULT '{}',
    status          VARCHAR(20) NOT NULL DEFAULT 'pending',
    progress        REAL DEFAULT 0.0,
    progress_message TEXT,
    result_summary  JSONB,
    result_files    JSONB,
    error_message   TEXT,
    worker_id       VARCHAR(100),
    started_at      TIMESTAMPTZ,
    completed_at    TIMESTAMPTZ,
    cpu_time_ms     INTEGER,
    memory_peak_mb  INTEGER,
    priority        INTEGER NOT NULL DEFAULT 5,
    retry_count     INTEGER NOT NULL DEFAULT 0,
    max_retries     INTEGER NOT NULL DEFAULT 3,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 分析事件表（用于追踪任务历史）
CREATE TABLE IF NOT EXISTS analysis_events (
    id              BIGSERIAL PRIMARY KEY,
    analysis_id     UUID NOT NULL REFERENCES analyses(id) ON DELETE CASCADE,
    event_type      VARCHAR(30) NOT NULL,
    message         TEXT,
    metadata        JSONB DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_analyses_user ON analyses(user_id);
CREATE INDEX IF NOT EXISTS idx_analyses_project ON analyses(project_id);
CREATE INDEX IF NOT EXISTS idx_analyses_status ON analyses(status);
CREATE INDEX IF NOT EXISTS idx_analyses_created ON analyses(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_events_analysis ON analysis_events(analysis_id, created_at DESC);

-- ============================================================
-- QC 结果表
-- ============================================================
CREATE TABLE IF NOT EXISTS qc_results (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    analysis_id     UUID NOT NULL REFERENCES analyses(id) ON DELETE CASCADE,
    total_reads     BIGINT NOT NULL,
    total_bases     BIGINT NOT NULL,
    gc_content      REAL NOT NULL,
    avg_read_length REAL NOT NULL,
    n_content       REAL,
    quality_data    JSONB NOT NULL, -- 存储每个位置的质量统计
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 表达定量结果表
CREATE TABLE IF NOT EXISTS expression_results (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    analysis_id     UUID NOT NULL REFERENCES analyses(id) ON DELETE CASCADE,
    gene_id         VARCHAR(100) NOT NULL,
    gene_name       VARCHAR(200),
    raw_count       INTEGER NOT NULL,
    tpm             REAL NOT NULL,
    fpkm            REAL,
    gene_length     INTEGER
);

-- 差异表达结果表
CREATE TABLE IF NOT EXISTS de_results (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    analysis_id     UUID NOT NULL REFERENCES analyses(id) ON DELETE CASCADE,
    gene_id         VARCHAR(100) NOT NULL,
    gene_name       VARCHAR(200),
    base_mean       REAL,
    log2_fold_change REAL,
    p_value         DOUBLE PRECISION,
    padj            DOUBLE PRECISION,
    significant     BOOLEAN
);

CREATE INDEX IF NOT EXISTS idx_expression_analysis ON expression_results(analysis_id);
CREATE INDEX IF NOT EXISTS idx_de_analysis ON de_results(analysis_id);

-- ============================================================
-- 审计日志表（企业级功能）
-- ============================================================
CREATE TABLE IF NOT EXISTS audit_logs (
    id              BIGSERIAL PRIMARY KEY,
    timestamp       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    user_id         UUID,
    action          VARCHAR(100) NOT NULL,
    resource_type   VARCHAR(50),
    resource_id     UUID,
    details         JSONB DEFAULT '{}',
    ip_address      INET,
    user_agent      TEXT,
    result          VARCHAR(20) NOT NULL, -- success, failure, error
    error_message   TEXT
);

CREATE INDEX IF NOT EXISTS idx_audit_user ON audit_logs(user_id, timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_audit_action ON audit_logs(action, timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_audit_resource ON audit_logs(resource_type, resource_id);

-- ============================================================
-- 创建更新时间触发器
-- ============================================================
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_users_updated_at BEFORE UPDATE ON users
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_projects_updated_at BEFORE UPDATE ON projects
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_analyses_updated_at BEFORE UPDATE ON analyses
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

-- ============================================================
-- 创建默认管理员账户（密码: admin123，请在生产环境修改）
-- Argon2 hash of "admin123"
-- ============================================================
INSERT INTO users (email, username, password_hash, display_name, role, is_active)
VALUES (
    'admin@biorna.io',
    'admin',
    '$argon2id$v=19$m=19456,t=2,p=1$VE0e3gKhrRcY3OlFpALFMQ$GjP2U7vjJqOqBjGEFHKOcsPLkJRhOvBB7HDJEM5s1iE', -- admin123
    'BioRNA Admin',
    'admin',
    true
) ON CONFLICT (email) DO NOTHING;

-- 完成提示
DO $$
BEGIN
    RAISE NOTICE 'BioRNA 数据库初始化完成！';
    RAISE NOTICE '默认管理员: admin@biorna.io / admin123';
    RAISE NOTICE '请在生产环境中修改默认密码！';
END $$;
