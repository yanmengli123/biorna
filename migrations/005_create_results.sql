-- Migration 005: 创建分析结果表
-- 执行顺序: 5（依赖 004）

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
    quality_data    JSONB NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ============================================================
-- 表达定量结果表
-- ============================================================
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

-- ============================================================
-- 差异表达结果表
-- ============================================================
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

-- ============================================================
-- K-mer 结果表
-- ============================================================
CREATE TABLE IF NOT EXISTS kmer_results (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    analysis_id     UUID NOT NULL REFERENCES analyses(id) ON DELETE CASCADE,
    k_value         INTEGER NOT NULL,
    total_kmers     BIGINT NOT NULL,
    unique_kmers    BIGINT NOT NULL,
    top_kmers       JSONB NOT NULL,
    abundance_dist  JSONB NOT NULL,
    gc_distribution JSONB,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 索引
CREATE INDEX IF NOT EXISTS idx_qc_analysis ON qc_results(analysis_id);
CREATE INDEX IF NOT EXISTS idx_expression_analysis ON expression_results(analysis_id);
CREATE INDEX IF NOT EXISTS idx_expression_gene ON expression_results(gene_id);
CREATE INDEX IF NOT EXISTS idx_de_analysis ON de_results(analysis_id);
CREATE INDEX IF NOT EXISTS idx_de_gene ON de_results(gene_id);
CREATE INDEX IF NOT EXISTS idx_de_significant
    ON de_results(analysis_id)
    WHERE significant = true;
CREATE INDEX IF NOT EXISTS idx_kmer_analysis ON kmer_results(analysis_id);

-- ============================================================
-- 创建视图：分析任务摘要
-- ============================================================
CREATE OR REPLACE VIEW v_analysis_summary AS
SELECT
    a.id,
    a.user_id,
    a.project_id,
    a.analysis_type,
    a.name,
    a.status,
    a.progress,
    a.progress_message,
    a.created_at,
    a.started_at,
    a.completed_at,
    a.error_message,
    p.name as project_name,
    u.username,
    CASE
        WHEN a.completed_at IS NOT NULL AND a.started_at IS NOT NULL
        THEN EXTRACT(EPOCH FROM (a.completed_at - a.started_at))
        ELSE NULL
    END as duration_seconds
FROM analyses a
LEFT JOIN projects p ON a.project_id = p.id
LEFT JOIN users u ON a.user_id = u.id;

-- ============================================================
-- 创建函数：获取用户存储使用量
-- ============================================================
CREATE OR REPLACE FUNCTION get_user_storage_usage(p_user_id UUID)
RETURNS BIGINT AS $$
DECLARE
    total_bytes BIGINT;
BEGIN
    SELECT COALESCE(SUM(size_bytes), 0)
    INTO total_bytes
    FROM files
    WHERE user_id = p_user_id
    AND upload_status = 'completed';

    RETURN total_bytes;
END;
$$ LANGUAGE plpgsql;

-- ============================================================
-- 创建函数：清理过期会话
-- ============================================================
CREATE OR REPLACE FUNCTION cleanup_expired_sessions()
RETURNS INTEGER AS $$
DECLARE
    deleted_count INTEGER;
BEGIN
    DELETE FROM user_sessions
    WHERE expires_at < NOW();

    GET DIAGNOSTICS deleted_count = ROW_COUNT;
    RETURN deleted_count;
END;
$$ LANGUAGE plpgsql;

-- ============================================================
-- 创建函数：清理旧的分析事件（保留最近 30 天）
-- ============================================================
CREATE OR REPLACE FUNCTION cleanup_old_analysis_events()
RETURNS INTEGER AS $$
DECLARE
    deleted_count INTEGER;
BEGIN
    DELETE FROM analysis_events
    WHERE created_at < NOW() - INTERVAL '30 days';

    GET DIAGNOSTICS deleted_count = ROW_COUNT;
    RETURN deleted_count;
END;
$$ LANGUAGE plpgsql;

-- ============================================================
-- 完成提示
-- ============================================================
DO $$
BEGIN
    RAISE NOTICE '=== BioRNA 数据库迁移完成 ===';
    RAISE NOTICE '已创建表: users, user_sessions, projects, samples';
    RAISE NOTICE '已创建表: files, analyses, analysis_events';
    RAISE NOTICE '已创建表: qc_results, expression_results, de_results, kmer_results';
    RAISE NOTICE '已创建视图: v_analysis_summary';
    RAISE NOTICE '已创建函数: get_user_storage_usage, cleanup_expired_sessions, cleanup_old_analysis_events';
    RAISE NOTICE '===============================';
END $$;
