//! Domain layer — pure business logic, independent of infrastructure.
//!
//! This module contains core types, traits, and value objects that define
//! SnapText's domain model. Nothing here depends on specific UI frameworks,
//! capture backends, or system APIs.

pub mod annotation;
pub mod capture;
pub mod ocr;
pub mod snapshot;

// Re-export core domain types for convenience
pub use annotation::{Annotation, AnnotationKind, Color};
pub use capture::{CaptureRequest, CaptureTarget, ScreenCapturer};
pub use ocr::{OcrEngine, OcrResult};
pub use snapshot::{Snapshot, SnapshotId, SnapshotMetadata};
