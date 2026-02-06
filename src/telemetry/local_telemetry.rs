//! Local file-based telemetry storage.

use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::PathBuf;

use chrono::Local;

use crate::Result;

use super::telemetry_module::{TelemetryEvent, TelemetryModule, TelemetryReport};

/// Local telemetry storage writing to JSONL format.
///
/// Events are written to `~/.local/share/snaptext/telemetry.jsonl` (or XDG_DATA_HOME).
/// Each line is a JSON object representing a single event.
pub struct LocalTelemetry {
    file_path: PathBuf,
    writer: Option<BufWriter<File>>,
}

impl LocalTelemetry {
    /// Create a new local telemetry instance.
    ///
    /// The telemetry file is created in the user's data directory.
    pub fn new() -> Result<Self> {
        let file_path = Self::telemetry_path()?;

        // Ensure parent directory exists
        if let Some(parent) = file_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        Ok(Self {
            file_path,
            writer: None,
        })
    }

    /// Get the path to the telemetry file.
    fn telemetry_path() -> Result<PathBuf> {
        let data_dir = if let Ok(xdg_data) = std::env::var("XDG_DATA_HOME") {
            PathBuf::from(xdg_data)
        } else if let Some(home) = dirs::home_dir() {
            home.join(".local/share")
        } else {
            return Err(crate::SnapTextError::Config(
                "Cannot determine data directory".into(),
            ));
        };

        Ok(data_dir.join("snaptext").join("telemetry.jsonl"))
    }

    /// Get or create the writer.
    fn get_writer(&mut self) -> Result<&mut BufWriter<File>> {
        if self.writer.is_none() {
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.file_path)?;
            self.writer = Some(BufWriter::new(file));
        }
        Ok(self.writer.as_mut().unwrap())
    }

    /// Read all events from the telemetry file.
    fn read_events(&self) -> Result<Vec<TelemetryEvent>> {
        if !self.file_path.exists() {
            return Ok(Vec::new());
        }

        let file = File::open(&self.file_path)?;
        let reader = BufReader::new(file);
        let mut events = Vec::new();

        for line in reader.lines() {
            let line = line?;
            if line.is_empty() {
                continue;
            }
            match serde_json::from_str::<TelemetryEvent>(&line) {
                Ok(event) => events.push(event),
                Err(e) => {
                    tracing::warn!("Failed to parse telemetry event: {}", e);
                    continue;
                }
            }
        }

        Ok(events)
    }
}

impl TelemetryModule for LocalTelemetry {
    fn record(&mut self, event: TelemetryEvent) -> Result<()> {
        let writer = self.get_writer()?;
        let json = serde_json::to_string(&event).map_err(|e| {
            crate::SnapTextError::Config(format!("Failed to serialize telemetry event: {}", e))
        })?;
        writeln!(writer, "{}", json)?;
        Ok(())
    }

    fn flush(&mut self) -> Result<()> {
        if let Some(writer) = &mut self.writer {
            writer.flush()?;
        }
        Ok(())
    }

    fn report(&self) -> Result<TelemetryReport> {
        let events = self.read_events()?;

        let mut total_captures = 0;
        let mut total_errors = 0;
        let mut total_ocr_duration_ms = 0u64;
        let mut total_confidence = 0.0;
        let mut ocr_count = 0;
        let mut app_start_time: Option<chrono::DateTime<Local>> = None;
        let mut app_end_time: Option<chrono::DateTime<Local>> = None;

        for event in &events {
            match event {
                TelemetryEvent::AppStarted { timestamp, .. } => {
                    if app_start_time.is_none() {
                        app_start_time = Some(*timestamp);
                    }
                }
                TelemetryEvent::CaptureCompleted {
                    ocr_duration_ms,
                    confidence,
                    ..
                } => {
                    total_captures += 1;
                    total_ocr_duration_ms += ocr_duration_ms;
                    total_confidence += confidence;
                    ocr_count += 1;
                }
                TelemetryEvent::OcrPerformance {
                    duration_ms,
                    confidence,
                    ..
                } => {
                    total_ocr_duration_ms += duration_ms;
                    total_confidence += confidence;
                    ocr_count += 1;
                }
                TelemetryEvent::Error { .. } => {
                    total_errors += 1;
                }
                TelemetryEvent::AppShutdown { timestamp, .. } => {
                    app_end_time = Some(*timestamp);
                }
                _ => {}
            }
        }

        let avg_ocr_duration_ms = if ocr_count > 0 {
            total_ocr_duration_ms as f64 / ocr_count as f64
        } else {
            0.0
        };

        let avg_confidence = if ocr_count > 0 {
            total_confidence / ocr_count as f64
        } else {
            0.0
        };

        let uptime_seconds = if let (Some(start), Some(end)) = (app_start_time, app_end_time) {
            (end - start).num_seconds().max(0) as u64
        } else if let Some(start) = app_start_time {
            (Local::now() - start).num_seconds().max(0) as u64
        } else {
            0
        };

        Ok(TelemetryReport {
            total_events: events.len(),
            total_captures,
            total_errors,
            avg_ocr_duration_ms,
            avg_confidence,
            uptime_seconds,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Local;

    #[test]
    fn test_record_and_report() {
        // Use a temporary file for testing
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join(format!(
            "snaptext_test_{}_{}.jsonl",
            Local::now().timestamp_nanos_opt().unwrap(),
            std::process::id()
        ));

        let mut telemetry = LocalTelemetry {
            file_path: test_file.clone(),
            writer: None,
        };

        // Record some events
        telemetry
            .record(TelemetryEvent::AppStarted {
                timestamp: Local::now(),
                version: "1.0.0".into(),
            })
            .unwrap();

        telemetry
            .record(TelemetryEvent::CaptureCompleted {
                timestamp: Local::now(),
                snapshot_id: crate::domain::snapshot::SnapshotId::new(123),
                text_length: 100,
                ocr_duration_ms: 500,
                confidence: 0.95,
            })
            .unwrap();

        telemetry.flush().unwrap();

        // Drop the writer to ensure file is closed before reading
        drop(telemetry.writer.take());

        // Generate report
        let report = telemetry.report().unwrap();
        assert_eq!(report.total_events, 2);
        assert_eq!(report.total_captures, 1);
        assert_eq!(report.avg_ocr_duration_ms, 500.0);
        assert_eq!(report.avg_confidence, 0.95);

        // Cleanup
        let _ = std::fs::remove_file(test_file);
    }

    #[test]
    fn test_report_with_no_events() {
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join(format!(
            "snaptext_test_{}_{}.jsonl",
            Local::now().timestamp_nanos_opt().unwrap(),
            std::process::id()
        ));

        let telemetry = LocalTelemetry {
            file_path: test_file.clone(),
            writer: None,
        };

        let report = telemetry.report().unwrap();
        assert_eq!(report.total_events, 0);
        assert_eq!(report.total_captures, 0);
        assert_eq!(report.avg_ocr_duration_ms, 0.0);

        // Cleanup (no file should exist, but try anyway)
        let _ = std::fs::remove_file(test_file);
    }
}
