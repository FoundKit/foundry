-- ============================================================================
-- Foundry Migration: v0.3.0_add_model_records_sort (MariaDB)
-- Upstream Framework: Foundry v0.3.0
-- Target Engine: MariaDB 10.6+ / 11+
-- Description: Add sort column and optimized covering index on model_records
-- Safe for manual DBA execution with self-recording metadata tracking
-- ============================================================================

ALTER TABLE model_records ADD COLUMN sort TINYINT UNSIGNED NOT NULL DEFAULT 255 AFTER model_slug;
CREATE INDEX idx_model_records_sort_id ON model_records (model_id, deleted_at, sort ASC, id DESC);

-- ============================================================================
-- Migration Metadata Tracking (Records sequence 3 into _foundry_migrations)
-- ============================================================================
CREATE TABLE IF NOT EXISTS `_foundry_migrations` (
    `sequence` INT NOT NULL PRIMARY KEY,
    `version` VARCHAR(32) NOT NULL,
    `name` VARCHAR(64) NOT NULL,
    `applied_at` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

INSERT INTO `_foundry_migrations` (`sequence`, `version`, `name`, `applied_at`)
VALUES (3, 'v0.3.0', 'add_model_records_sort', CURRENT_TIMESTAMP(6))
ON DUPLICATE KEY UPDATE `applied_at` = CURRENT_TIMESTAMP(6);
