//! Event listener for integrating telemetry with the event bus.

use std::sync::{Arc, Mutex};

use chrono::Local;

use crate::app::event_bus::{EventListener, SystemEvent};

use super::telemetry_module::{TelemetryEvent, TelemetryModule};

/// Event listener that converts system events to telemetry events.
///
/// This integrates with the existing EventBus to automatically record
/// telemetry for relevant system events.
pub struct TelemetryEventListener {
    telemetry: Arc<Mutex<Box<dyn TelemetryModule>>>,
}

impl TelemetryEventListener {
    /// Create a new telemetry event listener.
    pub fn new(telemetry: Arc<Mutex<Box<dyn TelemetryModule>>>) -> Self {
        Self { telemetry }
    }
}

impl EventListener for TelemetryEventListener {
    fn on_event(&self, event: &SystemEvent) {
        let telemetry_event = match event {
            SystemEvent::CaptureCompleted {
                snapshot_id,
                text_length: _,
            } => {
                // Note: OCR duration will be added separately via direct recording
                TelemetryEvent::UserAction {
                    timestamp: Local::now(),
                    action: format!("capture_completed:snapshot_id={}", snapshot_id),
                }
            }
            SystemEvent::TextCopied { char_count } => TelemetryEvent::UserAction {
                timestamp: Local::now(),
                action: format!("text_copied:char_count={}", char_count),
            },
            SystemEvent::ImageCopied => TelemetryEvent::UserAction {
                timestamp: Local::now(),
                action: "image_copied".into(),
            },
            SystemEvent::SnapshotSaved { path } => TelemetryEvent::UserAction {
                timestamp: Local::now(),
                action: format!("snapshot_saved:path={}", path.display()),
            },
            SystemEvent::ErrorOccurred { error } => TelemetryEvent::Error {
                timestamp: Local::now(),
                error_type: "system_error".into(),
                message: error.clone(),
            },
            SystemEvent::StateChanged { from, to } => TelemetryEvent::UserAction {
                timestamp: Local::now(),
                action: format!("state_change:{}=>{}", from, to),
            },
        };

        if let Ok(mut telemetry) = self.telemetry.lock() {
            if let Err(e) = telemetry.record(telemetry_event) {
                tracing::warn!("Failed to record telemetry event: {}", e);
            }
        }
    }
}
