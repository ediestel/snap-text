//! Configuration management for SnapText.
//!
//! Provides configuration loading, saving, hot-reload watching, and diff detection.

mod config;
mod diff;
mod watcher;

pub use config::AppConfig;
pub use diff::ConfigDiff;
pub use watcher::ConfigWatcher;
