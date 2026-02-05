//! Command pattern — encapsulate user actions as objects.
//!
//! Each command implements `execute()` and `undo()`, enabling:
//! - Undo/redo support
//! - Command history for logging
//! - Decoupled UI actions from business logic

use crate::clipboard::ClipboardManager;
use crate::utils;

use super::event_bus::SystemEvent;
use super::state::AppContext;

/// A reversible user action.
pub trait Command: Send {
    /// Execute the command, mutating the application context.
    fn execute(&mut self, ctx: &mut AppContext) -> crate::Result<()>;

    /// Undo the command (best-effort; some commands are not reversible).
    fn undo(&mut self, ctx: &mut AppContext) -> crate::Result<()>;

    /// Human-readable description for logging and UI.
    fn description(&self) -> String;
}

// -- Copy Text Command --

pub struct CopyTextCommand {
    text: String,
}

impl CopyTextCommand {
    pub fn new(text: String) -> Self {
        Self { text }
    }
}

impl Command for CopyTextCommand {
    fn execute(&mut self, ctx: &mut AppContext) -> crate::Result<()> {
        let mut clipboard = ClipboardManager::new()?;
        clipboard.copy_text(&self.text)?;
        ctx.event_bus().publish(SystemEvent::TextCopied {
            char_count: self.text.len(),
        });
        Ok(())
    }

    fn undo(&mut self, _ctx: &mut AppContext) -> crate::Result<()> {
        // Clipboard undo is not practical (would need to save previous content)
        tracing::debug!("CopyTextCommand::undo is a no-op");
        Ok(())
    }

    fn description(&self) -> String {
        format!("Copy text ({} chars)", self.text.len())
    }
}

// -- Copy Image Command --

pub struct CopyImageCommand {
    image: image::RgbaImage,
}

impl CopyImageCommand {
    pub fn new(image: image::RgbaImage) -> Self {
        Self { image }
    }
}

impl Command for CopyImageCommand {
    fn execute(&mut self, ctx: &mut AppContext) -> crate::Result<()> {
        let mut clipboard = ClipboardManager::new()?;
        clipboard.copy_image(&self.image)?;
        ctx.event_bus().publish(SystemEvent::ImageCopied);
        Ok(())
    }

    fn undo(&mut self, _ctx: &mut AppContext) -> crate::Result<()> {
        tracing::debug!("CopyImageCommand::undo is a no-op");
        Ok(())
    }

    fn description(&self) -> String {
        format!(
            "Copy image ({}x{})",
            self.image.width(),
            self.image.height()
        )
    }
}

// -- Save Snapshot Command --

pub struct SaveSnapshotCommand {
    image: image::RgbaImage,
    text: String,
    saved_path: Option<std::path::PathBuf>,
}

impl SaveSnapshotCommand {
    pub fn new(image: image::RgbaImage, text: String) -> Self {
        Self {
            image,
            text,
            saved_path: None,
        }
    }
}

impl Command for SaveSnapshotCommand {
    fn execute(&mut self, ctx: &mut AppContext) -> crate::Result<()> {
        let path = utils::save_snapshot(&self.image, &self.text, ctx.config())
            .map_err(|e| crate::SnapTextError::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())))?;
        ctx.event_bus().publish(SystemEvent::SnapshotSaved {
            path: path.clone(),
        });

        if ctx.config().show_notifications {
            utils::show_notification("SnapText Saved", &format!("Saved to {}", path.display()));
        }

        self.saved_path = Some(path);
        Ok(())
    }

    fn undo(&mut self, _ctx: &mut AppContext) -> crate::Result<()> {
        // Undo save by deleting the saved files
        if let Some(path) = &self.saved_path {
            let _ = std::fs::remove_file(path);
            // Also remove the companion .txt file
            let txt_path = path.with_extension("txt");
            let _ = std::fs::remove_file(&txt_path);
            tracing::info!("Undid save: deleted {}", path.display());
            self.saved_path = None;
        }
        Ok(())
    }

    fn description(&self) -> String {
        "Save snapshot".to_string()
    }
}
