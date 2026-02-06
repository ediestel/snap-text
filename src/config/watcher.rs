//! Configuration file watcher for hot-reload support.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use super::AppConfig;

/// Watches the config file for changes and provides hot-reload support.
pub struct ConfigWatcher {
    config_path: PathBuf,
    _watcher: RecommendedWatcher,
    receiver: Receiver<notify::Result<Event>>,
    last_reload: Option<Instant>,
    debounce_duration: Duration,
}

impl ConfigWatcher {
    /// Create a new config watcher.
    pub fn new() -> anyhow::Result<Self> {
        let config_path = AppConfig::config_path();

        // Ensure config directory exists and is watchable
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let (tx, rx) = channel();

        let mut watcher = notify::recommended_watcher(move |res| {
            let _ = tx.send(res);
        })?;

        // Watch the config directory (not just the file, as editors may swap files)
        if let Some(parent) = config_path.parent() {
            watcher.watch(parent, RecursiveMode::NonRecursive)?;
            tracing::info!("Config watcher monitoring: {}", parent.display());
        }

        Ok(Self {
            config_path,
            _watcher: watcher,
            receiver: rx,
            last_reload: None,
            debounce_duration: Duration::from_millis(100),
        })
    }

    /// Check for config file changes (non-blocking).
    ///
    /// Returns Some(config) if the config was reloaded, None otherwise.
    /// Debounces file events to avoid multiple reloads for a single edit.
    pub fn check_for_changes(&mut self) -> Option<AppConfig> {
        // Drain all pending events
        let mut config_modified = false;

        loop {
            match self.receiver.try_recv() {
                Ok(Ok(event)) => {
                    // Check if the event is for our config file
                    if self.is_config_event(&event) {
                        config_modified = true;
                    }
                }
                Ok(Err(e)) => {
                    tracing::warn!("Config watcher error: {}", e);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    tracing::error!("Config watcher disconnected");
                    break;
                }
            }
        }

        // If config was modified, check debounce and reload
        if config_modified {
            let now = Instant::now();

            // Check debounce
            if let Some(last) = self.last_reload {
                if now.duration_since(last) < self.debounce_duration {
                    // Too soon, skip this reload
                    return None;
                }
            }

            self.last_reload = Some(now);

            // Try to reload config
            match AppConfig::load() {
                Ok(config) => {
                    tracing::info!("Config file reloaded");
                    return Some(config);
                }
                Err(e) => {
                    tracing::warn!("Failed to reload config: {}", e);
                    return None;
                }
            }
        }

        None
    }

    /// Check if an event is for our config file.
    fn is_config_event(&self, event: &Event) -> bool {
        // We care about modify and create events
        matches!(
            event.kind,
            EventKind::Modify(_) | EventKind::Create(_)
        ) && event.paths.iter().any(|p| p == &self.config_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_watcher_creation() {
        let watcher = ConfigWatcher::new();
        assert!(watcher.is_ok());
    }

    #[test]
    fn test_check_no_changes() {
        let mut watcher = ConfigWatcher::new().unwrap();
        let result = watcher.check_for_changes();
        assert!(result.is_none());
    }
}
