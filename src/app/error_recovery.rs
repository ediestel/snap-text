//! Error recovery handlers for graceful failure handling.

use crate::SnapTextError;

/// Trait for error handlers in the chain-of-responsibility pattern.
pub trait ErrorHandler: Send + Sync {
    /// Check if this handler can handle the given error.
    fn can_handle(&self, error: &SnapTextError) -> bool;

    /// Attempt to handle/recover from the error.
    /// Returns Ok(true) if recovery succeeded, Ok(false) if recovery failed but handled gracefully.
    fn handle(&self, error: &SnapTextError) -> crate::Result<bool>;

    /// Human-readable description of what this handler does.
    fn description(&self) -> &str;
}

/// Orchestrator for error recovery using chain-of-responsibility pattern.
pub struct ErrorRecoveryOrchestrator {
    handlers: Vec<Box<dyn ErrorHandler>>,
}

impl ErrorRecoveryOrchestrator {
    /// Create a new error recovery orchestrator with default handlers.
    pub fn new() -> Self {
        let mut handlers: Vec<Box<dyn ErrorHandler>> = Vec::new();

        handlers.push(Box::new(PermissionErrorHandler));
        handlers.push(Box::new(OcrTimeoutHandler));
        handlers.push(Box::new(DiskFullHandler));

        tracing::info!("Registered {} error handlers", handlers.len());

        Self { handlers }
    }

    /// Attempt to recover from an error using registered handlers.
    pub fn try_recover(&self, error: &SnapTextError) -> crate::Result<bool> {
        for handler in &self.handlers {
            if handler.can_handle(error) {
                tracing::info!("Using error handler: {}", handler.description());
                return handler.handle(error);
            }
        }

        // No handler found
        tracing::warn!("No error handler available for: {}", error);
        Ok(false)
    }
}

impl Default for ErrorRecoveryOrchestrator {
    fn default() -> Self {
        Self::new()
    }
}

/// Handler for screen recording permission errors.
struct PermissionErrorHandler;

impl ErrorHandler for PermissionErrorHandler {
    fn can_handle(&self, error: &SnapTextError) -> bool {
        matches!(error, SnapTextError::Permission(_))
    }

    fn handle(&self, error: &SnapTextError) -> crate::Result<bool> {
        tracing::warn!("Permission error: {}", error);

        // Show helpful message
        eprintln!("\n⚠️  Permission Error Detected");
        eprintln!("SnapText needs Screen Recording permission to capture screenshots.");
        eprintln!("\nTo grant permission:");
        eprintln!("1. Open System Settings > Privacy & Security > Screen Recording");
        eprintln!("2. Enable permission for your terminal or SnapText");
        eprintln!("3. Restart SnapText\n");

        // On macOS, try to open System Settings
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("open")
                .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture")
                .spawn();
        }

        // Recovery failed, but we handled it gracefully
        Ok(false)
    }

    fn description(&self) -> &str {
        "Permission error handler (opens System Settings)"
    }
}

/// Handler for OCR timeout/failure errors.
struct OcrTimeoutHandler;

impl ErrorHandler for OcrTimeoutHandler {
    fn can_handle(&self, error: &SnapTextError) -> bool {
        matches!(error, SnapTextError::Ocr(_))
    }

    fn handle(&self, error: &SnapTextError) -> crate::Result<bool> {
        tracing::warn!("OCR error, continuing without text: {}", error);

        // OCR failures are not critical - we can continue with empty text
        // The snapshot will still have the image
        eprintln!("⚠️  OCR failed, saving image without text extraction");

        // Gracefully handled - continue without OCR
        Ok(true)
    }

    fn description(&self) -> &str {
        "OCR timeout handler (continues without text)"
    }
}

/// Handler for disk full errors.
struct DiskFullHandler;

impl ErrorHandler for DiskFullHandler {
    fn can_handle(&self, error: &SnapTextError) -> bool {
        if let SnapTextError::Io(io_err) = error {
            io_err.kind() == std::io::ErrorKind::StorageFull
                || io_err.to_string().contains("No space left")
        } else {
            false
        }
    }

    fn handle(&self, error: &SnapTextError) -> crate::Result<bool> {
        tracing::error!("Disk full error: {}", error);

        eprintln!("\n❌ Disk Full Error");
        eprintln!("Your disk is full. SnapText cannot save files.");
        eprintln!("\nSuggestions:");
        eprintln!("- Free up disk space");
        eprintln!("- Change save directory in config to a different drive");
        eprintln!("- Use in-memory storage (storage_backend = \"memory\")\n");

        // Cannot recover from disk full
        Ok(false)
    }

    fn description(&self) -> &str {
        "Disk full handler (suggests cleanup)"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_permission_error_handling() {
        let orchestrator = ErrorRecoveryOrchestrator::new();
        let error = SnapTextError::Permission("Screen recording denied".into());

        let result = orchestrator.try_recover(&error).unwrap();
        // Permission errors cannot be auto-recovered, but are handled gracefully
        assert!(!result);
    }

    #[test]
    fn test_ocr_error_handling() {
        let orchestrator = ErrorRecoveryOrchestrator::new();
        let error = SnapTextError::Ocr("Timeout".into());

        let result = orchestrator.try_recover(&error).unwrap();
        // OCR errors can be recovered by continuing without text
        assert!(result);
    }

    #[test]
    fn test_unhandled_error() {
        let orchestrator = ErrorRecoveryOrchestrator::new();
        let error = SnapTextError::Hotkey("Unknown hotkey".into());

        let result = orchestrator.try_recover(&error).unwrap();
        // No handler for this error type
        assert!(!result);
    }

    #[test]
    fn test_disk_full_handling() {
        let orchestrator = ErrorRecoveryOrchestrator::new();
        let io_error = std::io::Error::new(
            std::io::ErrorKind::StorageFull,
            "No space left on device",
        );
        let error = SnapTextError::Io(io_error);

        let result = orchestrator.try_recover(&error).unwrap();
        // Disk full cannot be auto-recovered
        assert!(!result);
    }

    #[test]
    fn test_handler_count() {
        let orchestrator = ErrorRecoveryOrchestrator::new();
        assert_eq!(orchestrator.handlers.len(), 3);
    }
}
