//! Telemetry module — privacy-safe performance tracking and debugging.
//!
//! This module provides local-only telemetry that never leaves the user's machine.
//! All events are stored locally and can be analyzed via reports.

mod telemetry_module;
mod local_telemetry;
mod event_listener;

pub use telemetry_module::{TelemetryEvent, TelemetryModule};
pub use local_telemetry::LocalTelemetry;
pub use event_listener::TelemetryEventListener;
