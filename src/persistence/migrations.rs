//! Database schema migrations for SQLite persistence.

use rusqlite::Connection;

use crate::Result;

/// Current schema version.
const CURRENT_VERSION: i32 = 1;

/// Apply all pending migrations to the database.
pub fn apply_migrations(conn: &Connection) -> Result<()> {
    // Create schema_version table if it doesn't exist
    conn.execute(
        "CREATE TABLE IF NOT EXISTS schema_version (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL
        )",
        [],
    )
    .map_err(|e| crate::SnapTextError::Config(format!("Failed to create schema_version table: {}", e)))?;

    // Get current version
    let current_version: i32 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_version",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    tracing::info!("Current database schema version: {}", current_version);

    // Apply pending migrations
    if current_version < 1 {
        migration_001_initial_schema(conn)?;
        record_migration(conn, 1)?;
    }

    tracing::info!("Database migrations complete. Schema version: {}", CURRENT_VERSION);
    Ok(())
}

/// Record that a migration was applied.
fn record_migration(conn: &Connection, version: i32) -> Result<()> {
    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, datetime('now'))",
        [version],
    )
    .map_err(|e| crate::SnapTextError::Config(format!("Failed to record migration: {}", e)))?;
    Ok(())
}

/// Migration 001: Initial schema with snapshots and annotations tables.
fn migration_001_initial_schema(conn: &Connection) -> Result<()> {
    tracing::info!("Applying migration 001: Initial schema");

    // Create snapshots table
    conn.execute(
        "CREATE TABLE snapshots (
            id INTEGER PRIMARY KEY,
            image_data BLOB NOT NULL,
            text TEXT NOT NULL,
            width INTEGER NOT NULL,
            height INTEGER NOT NULL,
            confidence REAL NOT NULL,
            created_at TEXT NOT NULL
        )",
        [],
    )
    .map_err(|e| crate::SnapTextError::Config(format!("Failed to create snapshots table: {}", e)))?;

    // Create index on created_at for efficient sorting
    conn.execute(
        "CREATE INDEX idx_snapshots_created_at ON snapshots(created_at DESC)",
        [],
    )
    .map_err(|e| crate::SnapTextError::Config(format!("Failed to create index: {}", e)))?;

    // Create annotations table
    conn.execute(
        "CREATE TABLE annotations (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            snapshot_id INTEGER NOT NULL,
            kind TEXT NOT NULL,
            data TEXT NOT NULL,
            FOREIGN KEY (snapshot_id) REFERENCES snapshots(id) ON DELETE CASCADE
        )",
        [],
    )
    .map_err(|e| crate::SnapTextError::Config(format!("Failed to create annotations table: {}", e)))?;

    // Create index on snapshot_id for efficient joins
    conn.execute(
        "CREATE INDEX idx_annotations_snapshot_id ON annotations(snapshot_id)",
        [],
    )
    .map_err(|e| crate::SnapTextError::Config(format!("Failed to create index: {}", e)))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migrations_apply() {
        let conn = Connection::open_in_memory().unwrap();
        apply_migrations(&conn).unwrap();

        // Verify tables exist
        let mut stmt = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table'")
            .unwrap();
        let tables: Vec<String> = stmt
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<std::result::Result<Vec<_>, _>>()
            .unwrap();

        assert!(tables.contains(&"schema_version".to_string()));
        assert!(tables.contains(&"snapshots".to_string()));
        assert!(tables.contains(&"annotations".to_string()));
    }

    #[test]
    fn test_migrations_idempotent() {
        let conn = Connection::open_in_memory().unwrap();

        // Apply migrations twice
        apply_migrations(&conn).unwrap();
        apply_migrations(&conn).unwrap();

        // Should still work without errors
        let version: i32 = conn
            .query_row("SELECT MAX(version) FROM schema_version", [], |row| {
                row.get(0)
            })
            .unwrap();

        assert_eq!(version, 1);
    }
}
