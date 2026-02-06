//! In-memory snapshot repository implementation.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::domain::snapshot::{Snapshot, SnapshotId, SnapshotMetadata};
use crate::Result;

use super::SnapshotRepository;

/// In-memory storage for snapshots using a HashMap.
///
/// This is the default implementation that matches the original behavior.
/// Snapshots are stored in memory and lost when the application exits.
/// Uses interior mutability via Mutex for thread safety.
#[derive(Debug, Default)]
pub struct InMemorySnapshotRepository {
    snapshots: Mutex<HashMap<SnapshotId, Snapshot>>,
}

impl InMemorySnapshotRepository {
    /// Create a new empty in-memory repository.
    pub fn new() -> Self {
        Self {
            snapshots: Mutex::new(HashMap::new()),
        }
    }
}

impl SnapshotRepository for InMemorySnapshotRepository {
    fn save(&self, snapshot: Snapshot) -> Result<()> {
        let mut snapshots = self.snapshots.lock().unwrap();
        snapshots.insert(snapshot.id, snapshot);
        Ok(())
    }

    fn get(&self, id: &SnapshotId) -> Result<Option<Snapshot>> {
        let snapshots = self.snapshots.lock().unwrap();
        Ok(snapshots.get(id).cloned())
    }

    fn list_metadata(&self, limit: usize, offset: usize) -> Result<Vec<SnapshotMetadata>> {
        let snapshots = self.snapshots.lock().unwrap();
        let mut metadata: Vec<SnapshotMetadata> = snapshots
            .values()
            .map(|s| s.metadata.clone())
            .collect();

        // Sort by creation time, most recent first
        metadata.sort_by(|a, b| b.created_at.cmp(&a.created_at));

        Ok(metadata.into_iter().skip(offset).take(limit).collect())
    }

    fn delete(&self, id: &SnapshotId) -> Result<bool> {
        let mut snapshots = self.snapshots.lock().unwrap();
        Ok(snapshots.remove(id).is_some())
    }

    fn clear(&self) -> Result<()> {
        let mut snapshots = self.snapshots.lock().unwrap();
        snapshots.clear();
        Ok(())
    }

    fn count(&self) -> Result<usize> {
        let snapshots = self.snapshots.lock().unwrap();
        Ok(snapshots.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::RgbaImage;

    fn dummy_snapshot(text: &str) -> Snapshot {
        Snapshot::new(RgbaImage::new(100, 100), text.into(), 0.9)
    }

    #[test]
    fn test_save_and_get() {
        let repo = InMemorySnapshotRepository::new();
        let snap = dummy_snapshot("test");
        let id = snap.id;

        repo.save(snap.clone()).unwrap();
        let retrieved = repo.get(&id).unwrap();

        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().id, id);
    }

    #[test]
    fn test_get_nonexistent() {
        let repo = InMemorySnapshotRepository::new();
        let id = SnapshotId::new(999);

        let result = repo.get(&id).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_delete() {
        let repo = InMemorySnapshotRepository::new();
        let snap = dummy_snapshot("test");
        let id = snap.id;

        repo.save(snap).unwrap();
        assert_eq!(repo.count().unwrap(), 1);

        let deleted = repo.delete(&id).unwrap();
        assert!(deleted);
        assert_eq!(repo.count().unwrap(), 0);

        // Deleting again should return false
        let deleted_again = repo.delete(&id).unwrap();
        assert!(!deleted_again);
    }

    #[test]
    fn test_clear() {
        let repo = InMemorySnapshotRepository::new();

        // Add snapshots with slight delays to ensure unique IDs
        repo.save(dummy_snapshot("test1")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(2));
        repo.save(dummy_snapshot("test2")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(2));
        repo.save(dummy_snapshot("test3")).unwrap();

        assert_eq!(repo.count().unwrap(), 3);

        repo.clear().unwrap();
        assert_eq!(repo.count().unwrap(), 0);
    }

    #[test]
    fn test_list_metadata() {
        let repo = InMemorySnapshotRepository::new();

        // Add snapshots with slight delays to ensure different timestamps
        for i in 1..=5 {
            repo.save(dummy_snapshot(&format!("test{}", i))).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        // Get first 3 snapshots
        let metadata = repo.list_metadata(3, 0).unwrap();
        assert_eq!(metadata.len(), 3);

        // Verify sorted by creation time (most recent first)
        for i in 0..metadata.len() - 1 {
            assert!(metadata[i].created_at >= metadata[i + 1].created_at);
        }

        // Test pagination
        let page2 = repo.list_metadata(3, 3).unwrap();
        assert_eq!(page2.len(), 2);
    }

    #[test]
    fn test_count() {
        let repo = InMemorySnapshotRepository::new();
        assert_eq!(repo.count().unwrap(), 0);

        // Add snapshots with slight delays to ensure unique IDs
        repo.save(dummy_snapshot("test1")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(2));
        assert_eq!(repo.count().unwrap(), 1);

        repo.save(dummy_snapshot("test2")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(2));
        assert_eq!(repo.count().unwrap(), 2);

        let snap = dummy_snapshot("test3");
        let id = snap.id;
        repo.save(snap).unwrap();
        assert_eq!(repo.count().unwrap(), 3);

        repo.delete(&id).unwrap();
        assert_eq!(repo.count().unwrap(), 2);
    }
}
