-- Migration 004: 创建分析任务表
-- 执行顺序: 4（依赖 003）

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

-- ============================================================
-- 分析事件表（用于追踪任务历史和日志）
-- ============================================================
CREATE TABLE IF NOT EXISTS analysis_events (
    id              BIGSERIAL PRIMARY KEY,
    analysis_id     UUID NOT NULL REFERENCES analyses(id) ON DELETE CASCADE,
    event_type      VARCHAR(30) NOT NULL,
    message         TEXT,
    metadata        JSONB DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 索引
CREATE INDEX IF NOT EXISTS idx_analyses_user ON analyses(user_id);
CREATE INDEX IF NOT EXISTS idx_analyses_project ON analyses(project_id);
CREATE INDEX IF NOT EXISTS idx_analyses_status ON analyses(status);
CREATE INDEX IF NOT EXISTS idx_analyses_type ON analyses(analysis_type);
CREATE INDEX IF NOT EXISTS idx_analyses_created ON analyses(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_analyses_priority ON analyses(priority DESC, created_at ASC);

-- 复合索引：按状态查询待处理任务（用于 Worker 消费）
CREATE INDEX IF NOT EXISTS idx_analyses_pending
    ON analyses(priority DESC, created_at ASC)
    WHERE status = 'pending';

-- 复合索引：按用户查询进行中的任务
CREATE INDEX IF NOT EXISTS idx_analyses_user_running
    ON analyses(user_id, updated_at DESC)
    WHERE status IN ('pending', 'running');

-- 事件表索引
CREATE INDEX IF NOT EXISTS idx_events_analysis ON analysis_events(analysis_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_events_type ON analysis_events(event_type, created_at DESC);

-- 触发器
CREATE TRIGGER update_analyses_updated_at
    BEFORE UPDATE ON analyses
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();
