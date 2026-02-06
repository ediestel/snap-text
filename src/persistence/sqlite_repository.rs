//! SQLite-based snapshot repository implementation.

use std::sync::Arc;

use chrono::{DateTime, Local};
use image::{DynamicImage, ImageFormat, RgbaImage};
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::params;

use crate::domain::annotation::Annotation;
use crate::domain::snapshot::{Snapshot, SnapshotId, SnapshotMetadata};
use crate::Result;

use super::migrations::apply_migrations;
use super::SnapshotRepository;

/// SQLite-backed snapshot repository with connection pooling.
pub struct SqliteSnapshotRepository {
    pool: Arc<Pool<SqliteConnectionManager>>,
}

impl SqliteSnapshotRepository {
    /// Create a new SQLite repository.
    ///
    /// # Arguments
    /// * `db_path` - Path to the SQLite database file
    pub fn new(db_path: &str) -> Result<Self> {
        let manager = SqliteConnectionManager::file(db_path);
        let pool = Pool::builder()
            .max_size(5)
            .build(manager)
            .map_err(|e| crate::SnapTextError::Config(format!("Failed to create connection pool: {}", e)))?;

        // Apply migrations
        let conn = pool.get().map_err(|e| {
            crate::SnapTextError::Config(format!("Failed to get database connection: {}", e))
        })?;
        apply_migrations(&conn)?;

        tracing::info!("SQLite repository initialized at: {}", db_path);

        Ok(Self {
            pool: Arc::new(pool),
        })
    }

    /// Serialize an image to PNG bytes.
    fn serialize_image(image: &RgbaImage) -> Result<Vec<u8>> {
        let mut buffer = Vec::new();
        DynamicImage::ImageRgba8(image.clone())
            .write_to(&mut std::io::Cursor::new(&mut buffer), ImageFormat::Png)
            .map_err(|e| crate::SnapTextError::Image(e))?;
        Ok(buffer)
    }

    /// Deserialize PNG bytes to an image.
    fn deserialize_image(bytes: &[u8]) -> Result<RgbaImage> {
        let img = image::load_from_memory(bytes)
            .map_err(|e| crate::SnapTextError::Image(e))?;
        Ok(img.to_rgba8())
    }

    /// Serialize annotations to JSON.
    fn serialize_annotations(annotations: &[Annotation]) -> Result<String> {
        serde_json::to_string(annotations)
            .map_err(|e| crate::SnapTextError::Config(format!("Failed to serialize annotations: {}", e)))
    }

    /// Deserialize annotations from JSON.
    fn deserialize_annotations(json: &str) -> Result<Vec<Annotation>> {
        serde_json::from_str(json)
            .map_err(|e| crate::SnapTextError::Config(format!("Failed to deserialize annotations: {}", e)))
    }
}

impl SnapshotRepository for SqliteSnapshotRepository {
    fn save(&self, snapshot: Snapshot) -> Result<()> {
        let conn = self.pool.get().map_err(|e| {
            crate::SnapTextError::Config(format!("Failed to get database connection: {}", e))
        })?;

        // Serialize image to PNG
        let image_data = Self::serialize_image(&snapshot.image)?;

        // Insert snapshot
        conn.execute(
            "INSERT OR REPLACE INTO snapshots (id, image_data, text, width, height, confidence, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                snapshot.id.value() as i64,
                image_data,
                snapshot.text,
                snapshot.metadata.width,
                snapshot.metadata.height,
                snapshot.metadata.ocr_confidence,
                snapshot.metadata.created_at.to_rfc3339(),
            ],
        )
        .map_err(|e| crate::SnapTextError::Config(format!("Failed to insert snapshot: {}", e)))?;

        // Delete existing annotations for this snapshot
        conn.execute(
            "DELETE FROM annotations WHERE snapshot_id = ?1",
            params![snapshot.id.value() as i64],
        )
        .map_err(|e| crate::SnapTextError::Config(format!("Failed to delete old annotations: {}", e)))?;

        // Insert new annotations
        if !snapshot.annotations.is_empty() {
            let annotations_json = Self::serialize_annotations(&snapshot.annotations)?;
            conn.execute(
                "INSERT INTO annotations (snapshot_id, kind, data) VALUES (?1, 'json', ?2)",
                params![snapshot.id.value() as i64, annotations_json],
            )
            .map_err(|e| crate::SnapTextError::Config(format!("Failed to insert annotations: {}", e)))?;
        }

        tracing::debug!("Saved snapshot {} to SQLite", snapshot.id);
        Ok(())
    }

    fn get(&self, id: &SnapshotId) -> Result<Option<Snapshot>> {
        let conn = self.pool.get().map_err(|e| {
            crate::SnapTextError::Config(format!("Failed to get database connection: {}", e))
        })?;

        // Query snapshot
        let result = conn.query_row(
            "SELECT id, image_data, text, width, height, confidence, created_at FROM snapshots WHERE id = ?1",
            params![id.value() as i64],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, Vec<u8>>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, u32>(3)?,
                    row.get::<_, u32>(4)?,
                    row.get::<_, f64>(5)?,
                    row.get::<_, String>(6)?,
                ))
            },
        );

        match result {
            Ok((db_id, image_data, text, width, height, confidence, created_at_str)) => {
                let image = Self::deserialize_image(&image_data)?;
                let created_at = DateTime::parse_from_rfc3339(&created_at_str)
                    .map_err(|e| crate::SnapTextError::Config(format!("Invalid timestamp: {}", e)))?
                    .with_timezone(&Local);

                let snapshot_id = SnapshotId::new(db_id as u64);

                // Load annotations
                let annotations: Vec<Annotation> = conn
                    .query_row(
                        "SELECT data FROM annotations WHERE snapshot_id = ?1",
                        params![db_id],
                        |row| row.get::<_, String>(0),
                    )
                    .ok()
                    .and_then(|json| Self::deserialize_annotations(&json).ok())
                    .unwrap_or_default();

                let metadata = SnapshotMetadata {
                    id: snapshot_id,
                    width,
                    height,
                    text_length: text.len(),
                    ocr_confidence: confidence,
                    created_at,
                };

                Ok(Some(Snapshot {
                    id: snapshot_id,
                    image,
                    text,
                    annotations,
                    metadata,
                }))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(crate::SnapTextError::Config(format!(
                "Failed to query snapshot: {}",
                e
            ))),
        }
    }

    fn list_metadata(&self, limit: usize, offset: usize) -> Result<Vec<SnapshotMetadata>> {
        let conn = self.pool.get().map_err(|e| {
            crate::SnapTextError::Config(format!("Failed to get database connection: {}", e))
        })?;

        let mut stmt = conn
            .prepare(
                "SELECT id, width, height, LENGTH(text) as text_length, confidence, created_at
                 FROM snapshots
                 ORDER BY created_at DESC
                 LIMIT ?1 OFFSET ?2",
            )
            .map_err(|e| crate::SnapTextError::Config(format!("Failed to prepare query: {}", e)))?;

        let metadata_iter = stmt
            .query_map(params![limit, offset], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, u32>(1)?,
                    row.get::<_, u32>(2)?,
                    row.get::<_, usize>(3)?,
                    row.get::<_, f64>(4)?,
                    row.get::<_, String>(5)?,
                ))
            })
            .map_err(|e| crate::SnapTextError::Config(format!("Failed to query metadata: {}", e)))?;

        let mut results = Vec::new();
        for row in metadata_iter {
            let (db_id, width, height, text_length, confidence, created_at_str) = row
                .map_err(|e| crate::SnapTextError::Config(format!("Failed to read row: {}", e)))?;

            let created_at = DateTime::parse_from_rfc3339(&created_at_str)
                .map_err(|e| crate::SnapTextError::Config(format!("Invalid timestamp: {}", e)))?
                .with_timezone(&Local);

            results.push(SnapshotMetadata {
                id: SnapshotId::new(db_id as u64),
                width,
                height,
                text_length,
                ocr_confidence: confidence,
                created_at,
            });
        }

        Ok(results)
    }

    fn delete(&self, id: &SnapshotId) -> Result<bool> {
        let conn = self.pool.get().map_err(|e| {
            crate::SnapTextError::Config(format!("Failed to get database connection: {}", e))
        })?;

        let rows_affected = conn
            .execute(
                "DELETE FROM snapshots WHERE id = ?1",
                params![id.value() as i64],
            )
            .map_err(|e| crate::SnapTextError::Config(format!("Failed to delete snapshot: {}", e)))?;

        Ok(rows_affected > 0)
    }

    fn clear(&self) -> Result<()> {
        let conn = self.pool.get().map_err(|e| {
            crate::SnapTextError::Config(format!("Failed to get database connection: {}", e))
        })?;

        conn.execute("DELETE FROM snapshots", [])
            .map_err(|e| crate::SnapTextError::Config(format!("Failed to clear snapshots: {}", e)))?;

        tracing::info!("Cleared all snapshots from SQLite");
        Ok(())
    }

    fn count(&self) -> Result<usize> {
        let conn = self.pool.get().map_err(|e| {
            crate::SnapTextError::Config(format!("Failed to get database connection: {}", e))
        })?;

        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM snapshots", [], |row| row.get(0))
            .map_err(|e| crate::SnapTextError::Config(format!("Failed to count snapshots: {}", e)))?;

        Ok(count as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::RgbaImage;

    fn test_snapshot() -> Snapshot {
        Snapshot::new(RgbaImage::new(100, 100), "test snapshot".into(), 0.95)
    }

    #[test]
    fn test_save_and_get() {
        let repo = SqliteSnapshotRepository::new(":memory:").unwrap();
        let snapshot = test_snapshot();
        let id = snapshot.id;

        repo.save(snapshot.clone()).unwrap();

        let retrieved = repo.get(&id).unwrap();
        assert!(retrieved.is_some());

        let retrieved_snapshot = retrieved.unwrap();
        assert_eq!(retrieved_snapshot.id, id);
        assert_eq!(retrieved_snapshot.text, "test snapshot");
        assert_eq!(retrieved_snapshot.metadata.ocr_confidence, 0.95);
    }

    #[test]
    fn test_get_nonexistent() {
        let repo = SqliteSnapshotRepository::new(":memory:").unwrap();
        let id = SnapshotId::new(999);

        let result = repo.get(&id).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_list_metadata() {
        let repo = SqliteSnapshotRepository::new(":memory:").unwrap();

        // Add snapshots with delays to ensure different timestamps
        for i in 1..=5 {
            let mut snap = test_snapshot();
            snap.text = format!("snapshot {}", i);
            repo.save(snap).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        let metadata = repo.list_metadata(3, 0).unwrap();
        assert_eq!(metadata.len(), 3);

        // Verify sorted by creation time (most recent first)
        for i in 0..metadata.len() - 1 {
            assert!(metadata[i].created_at >= metadata[i + 1].created_at);
        }
    }

    #[test]
    fn test_delete() {
        let repo = SqliteSnapshotRepository::new(":memory:").unwrap();
        let snapshot = test_snapshot();
        let id = snapshot.id;

        repo.save(snapshot).unwrap();
        assert_eq!(repo.count().unwrap(), 1);

        let deleted = repo.delete(&id).unwrap();
        assert!(deleted);
        assert_eq!(repo.count().unwrap(), 0);

        // Deleting again should return false
        let deleted_again = repo.delete(&id).unwrap();
        assert!(!deleted_again);
    }
}
