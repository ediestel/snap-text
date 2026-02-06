//! Mock overlay implementation for headless testing.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

use image::RgbaImage;

use crate::domain::snapshot::SnapshotMetadata;

use super::traits::{OverlayAction, OverlayView};

/// Internal state for the mock overlay.
#[derive(Debug, Clone)]
pub struct MockState {
    pub is_open: bool,
    pub current_image: Option<RgbaImage>,
    pub current_text: Option<String>,
    pub history: Vec<SnapshotMetadata>,
    pub actions_sent: Vec<OverlayAction>,
}

impl Default for MockState {
    fn default() -> Self {
        Self {
            is_open: false,
            current_image: None,
            current_text: None,
            history: Vec::new(),
            actions_sent: Vec::new(),
        }
    }
}

/// Mock overlay for headless testing.
///
/// Records all interactions and provides methods to simulate user actions.
/// Enables GUI-less integration testing of the application logic.
pub struct MockOverlayView {
    state: Arc<Mutex<MockState>>,
    action_tx: Option<Sender<OverlayAction>>,
}

impl MockOverlayView {
    /// Create a new mock overlay.
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(MockState::default())),
            action_tx: None,
        }
    }

    /// Get a clone of the current state for inspection.
    pub fn get_state(&self) -> MockState {
        self.state.lock().unwrap().clone()
    }

    /// Simulate the user clicking "Copy Text".
    pub fn simulate_copy_text(&self) {
        if let Some(tx) = &self.action_tx {
            let _ = tx.send(OverlayAction::CopyText);
            let mut state = self.state.lock().unwrap();
            state.actions_sent.push(OverlayAction::CopyText);
        }
    }

    /// Simulate the user clicking "Copy Image".
    pub fn simulate_copy_image(&self) {
        if let Some(tx) = &self.action_tx {
            let _ = tx.send(OverlayAction::CopyImage);
            let mut state = self.state.lock().unwrap();
            state.actions_sent.push(OverlayAction::CopyImage);
        }
    }

    /// Simulate the user clicking "Save Both".
    pub fn simulate_save_both(&self) {
        if let Some(tx) = &self.action_tx {
            let _ = tx.send(OverlayAction::SaveBoth);
            let mut state = self.state.lock().unwrap();
            state.actions_sent.push(OverlayAction::SaveBoth);
        }
    }

    /// Simulate the user clicking "View History".
    pub fn simulate_view_history(&self) {
        if let Some(tx) = &self.action_tx {
            let _ = tx.send(OverlayAction::ViewHistory);
            let mut state = self.state.lock().unwrap();
            state.actions_sent.push(OverlayAction::ViewHistory);
        }
    }

    /// Simulate the user closing the overlay.
    pub fn simulate_close(&self) {
        if let Some(tx) = &self.action_tx {
            let _ = tx.send(OverlayAction::Close);
            let mut state = self.state.lock().unwrap();
            state.actions_sent.push(OverlayAction::Close);
            state.is_open = false;
        }
    }

    /// Get the current snapshot text (if any).
    pub fn current_text(&self) -> Option<String> {
        self.state.lock().unwrap().current_text.clone()
    }

    /// Get the number of actions sent so far.
    pub fn action_count(&self) -> usize {
        self.state.lock().unwrap().actions_sent.len()
    }
}

impl Default for MockOverlayView {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayView for MockOverlayView {
    fn show(&mut self, image: RgbaImage, text: String) -> Receiver<OverlayAction> {
        let (tx, rx) = channel();
        self.action_tx = Some(tx);

        let mut state = self.state.lock().unwrap();
        state.is_open = true;
        state.current_image = Some(image);
        state.current_text = Some(text);

        rx
    }

    fn close(&mut self) {
        let mut state = self.state.lock().unwrap();
        state.is_open = false;
        self.action_tx = None;
    }

    fn is_open(&self) -> bool {
        self.state.lock().unwrap().is_open
    }

    fn update_history(&mut self, history: Vec<SnapshotMetadata>) {
        let mut state = self.state.lock().unwrap();
        state.history = history;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_overlay_show() {
        let mut overlay = MockOverlayView::new();
        let image = RgbaImage::new(100, 100);
        let text = "test text".to_string();

        assert!(!overlay.is_open());

        let _rx = overlay.show(image, text.clone());

        assert!(overlay.is_open());
        assert_eq!(overlay.current_text(), Some(text));
    }

    #[test]
    fn test_mock_overlay_close() {
        let mut overlay = MockOverlayView::new();
        let image = RgbaImage::new(100, 100);

        let _rx = overlay.show(image, "test".into());
        assert!(overlay.is_open());

        overlay.close();
        assert!(!overlay.is_open());
    }

    #[test]
    fn test_simulate_actions() {
        let mut overlay = MockOverlayView::new();
        let image = RgbaImage::new(100, 100);
        let rx = overlay.show(image, "test".into());

        overlay.simulate_copy_text();
        overlay.simulate_save_both();
        overlay.simulate_close();

        // Check actions were sent
        assert_eq!(overlay.action_count(), 3);

        // Check actions can be received
        assert!(matches!(rx.recv().unwrap(), OverlayAction::CopyText));
        assert!(matches!(rx.recv().unwrap(), OverlayAction::SaveBoth));
        assert!(matches!(rx.recv().unwrap(), OverlayAction::Close));
    }

    #[test]
    fn test_update_history() {
        let mut overlay = MockOverlayView::new();
        let history = vec![]; // Empty history for test

        overlay.update_history(history.clone());

        let state = overlay.get_state();
        assert_eq!(state.history.len(), 0);
    }
}
