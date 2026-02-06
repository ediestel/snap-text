//! GUI abstraction traits for testability and flexibility.

use std::sync::mpsc::Receiver;

use image::RgbaImage;

use crate::domain::snapshot::SnapshotMetadata;

/// Actions the overlay can send back to the main event loop.
#[derive(Debug, Clone)]
pub enum OverlayAction {
    CopyText,
    CopyImage,
    SaveBoth,
    ViewHistory,
    LoadSnapshot(u64), // Load snapshot by ID
    Close,
}

/// Trait for overlay view implementations.
///
/// This abstraction allows different UI implementations (egui, mock for testing, etc.)
/// while keeping the application logic decoupled from the GUI framework.
pub trait OverlayView: Send {
    /// Show the overlay with the given snapshot.
    ///
    /// Returns a receiver for overlay actions. The overlay communicates back
    /// to the main loop via this channel.
    fn show(&mut self, image: RgbaImage, text: String) -> Receiver<OverlayAction>;

    /// Close the overlay if it's currently open.
    fn close(&mut self);

    /// Check if the overlay is currently open.
    fn is_open(&self) -> bool;

    /// Update the snapshot history displayed in the overlay.
    ///
    /// This is called when the user clicks "View History" to show recent snapshots.
    fn update_history(&mut self, history: Vec<SnapshotMetadata>);
}
