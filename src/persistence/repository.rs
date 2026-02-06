//! Repository trait for snapshot storage abstraction.

use crate::domain::snapshot::{Snapshot, SnapshotId, SnapshotMetadata};
use crate::Result;

/// Trait for snapshot storage backends.
///
/// This abstraction allows different storage implementations (in-memory, SQLite, etc.)
/// while keeping the application logic decoupled from storage details.
///
/// Note: Methods use interior mutability (&self) to support thread-safe implementations
/// like connection-pooled SQLite.
pub trait SnapshotRepository: Send + Sync {
    /// Save a snapshot to the repository.
    fn save(&self, snapshot: Snapshot) -> Result<()>;

    /// Retrieve a snapshot by its ID.
    fn get(&self, id: &SnapshotId) -> Result<Option<Snapshot>>;

    /// List snapshot metadata (lightweight, no image data).
    ///
    /// Returns up to `limit` snapshots, starting from `offset`.
    /// Results are ordered by creation time (most recent first).
    fn list_metadata(&self, limit: usize, offset: usize) -> Result<Vec<SnapshotMetadata>>;

    /// Delete a snapshot by its ID.
    fn delete(&self, id: &SnapshotId) -> Result<bool>;

    /// Clear all snapshots from the repository.
    fn clear(&self) -> Result<()>;

    /// Count total number of snapshots.
    fn count(&self) -> Result<usize>;
}
