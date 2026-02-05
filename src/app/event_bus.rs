//! Simple publish-subscribe event bus for decoupling components.
//!
//! Components subscribe to system events and react independently.
//! This avoids tight coupling between features like notifications,
//! logging, and analytics.

use std::sync::{Arc, RwLock};

/// System-wide events that components can subscribe to.
#[derive(Debug, Clone)]
pub enum SystemEvent {
    /// A screenshot was captured and OCR completed.
    CaptureCompleted {
        snapshot_id: crate::domain::snapshot::SnapshotId,
        text_length: usize,
    },

    /// A snapshot was saved to disk.
    SnapshotSaved { path: std::path::PathBuf },

    /// Text was copied to clipboard.
    TextCopied { char_count: usize },

    /// Image was copied to clipboard.
    ImageCopied,

    /// An error occurred.
    ErrorOccurred { error: String },

    /// Application state changed.
    StateChanged { from: String, to: String },
}

/// Listener that reacts to system events.
pub trait EventListener: Send + Sync {
    fn on_event(&self, event: &SystemEvent);
}

/// Central event bus for broadcasting system events.
#[derive(Clone)]
pub struct EventBus {
    listeners: Arc<RwLock<Vec<Box<dyn EventListener>>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            listeners: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Subscribe a listener to receive events.
    pub fn subscribe(&self, listener: Box<dyn EventListener>) {
        if let Ok(mut listeners) = self.listeners.write() {
            listeners.push(listener);
        }
    }

    /// Publish an event to all listeners.
    pub fn publish(&self, event: SystemEvent) {
        if let Ok(listeners) = self.listeners.read() {
            for listener in listeners.iter() {
                listener.on_event(&event);
            }
        }
    }

    /// Number of registered listeners.
    pub fn listener_count(&self) -> usize {
        self.listeners.read().map(|l| l.len()).unwrap_or(0)
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for EventBus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventBus")
            .field("listeners", &self.listener_count())
            .finish()
    }
}

/// A logging listener that traces all events (useful for debugging).
pub struct LoggingListener;

impl EventListener for LoggingListener {
    fn on_event(&self, event: &SystemEvent) {
        tracing::debug!("EventBus: {:?}", event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct CountingListener {
        count: Arc<AtomicUsize>,
    }

    impl EventListener for CountingListener {
        fn on_event(&self, _event: &SystemEvent) {
            self.count.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn event_bus_publishes_to_listeners() {
        let bus = EventBus::new();
        let count = Arc::new(AtomicUsize::new(0));

        bus.subscribe(Box::new(CountingListener {
            count: count.clone(),
        }));

        bus.publish(SystemEvent::TextCopied { char_count: 42 });
        bus.publish(SystemEvent::ImageCopied);

        assert_eq!(count.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn event_bus_empty_has_no_listeners() {
        let bus = EventBus::new();
        assert_eq!(bus.listener_count(), 0);
        // Publishing to empty bus should not panic
        bus.publish(SystemEvent::ImageCopied);
    }
}
