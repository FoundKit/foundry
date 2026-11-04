-- ============================================================================
-- Foundry Migration: v0.3.0_add_model_records_sort (PostgreSQL)
-- Upstream Framework: Foundry v0.3.0
-- Target Engine: PostgreSQL 16+ / 18+
-- Description: Add sort column and optimized covering index on model_records
-- Safe for manual DBA execution with self-recording metadata tracking
-- ============================================================================

ALTER TABLE model_records ADD COLUMN IF NOT EXISTS sort SMALLINT NOT NULL DEFAULT 255;
DROP INDEX IF EXISTS idx_model_records_lookup;
CREATE INDEX IF NOT EXISTS idx_model_records_lookup ON model_records(system_id, model_slug, sort ASC, id DESC) WHERE deleted_at IS NULL;

-- ============================================================================
-- Migration Metadata Tracking (Records sequence 3 into _foundry_migrations)
-- ============================================================================
CREATE TABLE IF NOT EXISTS _foundry_migrations (
    sequence INT NOT NULL PRIMARY KEY,
    version VARCHAR(32) NOT NULL,
    name VARCHAR(64) NOT NULL,
    applied_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO _foundry_migrations (sequence, version, name, applied_at)
VALUES (3, 'v0.3.0', 'add_model_records_sort', NOW())
ON CONFLICT (sequence) DO UPDATE SET applied_at = NOW();
