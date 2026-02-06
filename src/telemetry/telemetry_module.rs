//! Telemetry traits and event definitions.

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

use crate::domain::snapshot::SnapshotId;
use crate::Result;

/// Telemetry events that can be recorded.
///
/// These events are privacy-safe and contain no OCR text content.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TelemetryEvent {
    /// Application started.
    AppStarted {
        timestamp: DateTime<Local>,
        version: String,
    },

    /// Screen capture completed (with OCR).
    CaptureCompleted {
        timestamp: DateTime<Local>,
        snapshot_id: SnapshotId,
        text_length: usize,
        ocr_duration_ms: u64,
        confidence: f64,
    },

    /// OCR performance metrics.
    OcrPerformance {
        timestamp: DateTime<Local>,
        duration_ms: u64,
        text_length: usize,
        confidence: f64,
    },

    /// User action performed.
    UserAction {
        timestamp: DateTime<Local>,
        action: String,
    },

    /// Error occurred.
    Error {
        timestamp: DateTime<Local>,
        error_type: String,
        message: String,
    },

    /// Application shutting down.
    AppShutdown {
        timestamp: DateTime<Local>,
        uptime_seconds: u64,
    },
}

/// Report summarizing telemetry data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryReport {
    pub total_events: usize,
    pub total_captures: usize,
    pub total_errors: usize,
    pub avg_ocr_duration_ms: f64,
    pub avg_confidence: f64,
    pub uptime_seconds: u64,
}

/// Trait for telemetry backends.
pub trait TelemetryModule: Send + Sync {
    /// Record a telemetry event.
    fn record(&mut self, event: TelemetryEvent) -> Result<()>;

    /// Flush buffered events to storage.
    fn flush(&mut self) -> Result<()>;

    /// Generate a report from stored telemetry data.
    fn report(&self) -> Result<TelemetryReport>;
}
