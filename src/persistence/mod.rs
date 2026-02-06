//! Persistence layer — abstractions for snapshot storage.
//!
//! This module defines the `SnapshotRepository` trait and provides
//! implementations for different storage backends (in-memory, SQLite).

mod repository;
mod in_memory;
mod migrations;
mod sqlite_repository;

pub use repository::SnapshotRepository;
pub use in_memory::InMemorySnapshotRepository;
pub use sqlite_repository::SqliteSnapshotRepository;
