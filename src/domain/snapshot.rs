//! Snapshot value objects — a captured screenshot with OCR text and annotations.

use image::RgbaImage;

use super::annotation::Annotation;

/// Unique identifier for a snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct SnapshotId(u64);

impl SnapshotId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }

    /// Generate a timestamp-based ID.
    pub fn from_timestamp() -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        Self(ts)
    }

    pub fn value(&self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for SnapshotId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "snap-{}", self.0)
    }
}

/// Metadata about a snapshot (lightweight, no pixel data).
#[derive(Debug, Clone)]
pub struct SnapshotMetadata {
    pub id: SnapshotId,
    pub width: u32,
    pub height: u32,
    pub text_length: usize,
    pub ocr_confidence: f64,
    pub created_at: chrono::DateTime<chrono::Local>,
}

/// A complete snapshot: image + OCR text + annotations.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub id: SnapshotId,
    pub image: RgbaImage,
    pub text: String,
    pub annotations: Vec<Annotation>,
    pub metadata: SnapshotMetadata,
}

impl Snapshot {
    /// Create a new snapshot from a captured image and OCR text.
    pub fn new(image: RgbaImage, text: String, confidence: f64) -> Self {
        let id = SnapshotId::from_timestamp();
        let metadata = SnapshotMetadata {
            id,
            width: image.width(),
            height: image.height(),
            text_length: text.len(),
            ocr_confidence: confidence,
            created_at: chrono::Local::now(),
        };
        Self {
            id,
            image,
            text,
            annotations: Vec::new(),
            metadata,
        }
    }

    /// Add an annotation to this snapshot.
    pub fn add_annotation(&mut self, annotation: Annotation) {
        self.annotations.push(annotation);
    }

    /// Remove the last annotation (undo).
    pub fn undo_annotation(&mut self) -> Option<Annotation> {
        self.annotations.pop()
    }

    /// Get a text preview (first N chars).
    pub fn text_preview(&self, max_chars: usize) -> String {
        if self.text.len() > max_chars {
            format!("{}...", &self.text[..max_chars])
        } else {
            self.text.clone()
        }
    }
}
