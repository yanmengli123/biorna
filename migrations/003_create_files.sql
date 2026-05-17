-- Migration 003: 创建文件表
-- 执行顺序: 3（依赖 002）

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

-- 索引
CREATE INDEX IF NOT EXISTS idx_files_user ON files(user_id);
CREATE INDEX IF NOT EXISTS idx_files_sample ON files(sample_id);
CREATE INDEX IF NOT EXISTS idx_files_status ON files(upload_status);
CREATE INDEX IF NOT EXISTS idx_files_type ON files(file_type);
CREATE INDEX IF NOT EXISTS idx_files_created ON files(created_at DESC);

-- 复合索引：按用户查询已完成的文件
CREATE INDEX IF NOT EXISTS idx_files_user_completed
    ON files(user_id, created_at DESC)
    WHERE upload_status = 'completed';
