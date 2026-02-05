//! Application state machine — explicit lifecycle management.
//!
//! Defines all valid application states and the events that trigger transitions.
//! Invalid transitions return errors, making impossible states unrepresentable.

use crate::domain::capture::CaptureTarget;
use crate::domain::snapshot::Snapshot;
use crate::SnapTextError;

/// All possible application lifecycle states.
#[derive(Debug, Clone)]
pub enum AppState {
    /// Waiting for user input (hotkey, tray menu).
    Idle,

    /// Actively capturing a screenshot.
    Capturing { target: CaptureTarget },

    /// Running OCR on the captured image.
    Processing,

    /// Showing the overlay with capture results.
    DisplayingResult { snapshot: Snapshot },

    /// User is annotating the captured image.
    Annotating { snapshot: Snapshot },

    /// An error occurred; stores the previous state for retry.
    Error {
        error: String,
        previous_state: Box<AppState>,
    },
}

impl AppState {
    /// Returns true if the app is idle and ready for a new capture.
    pub fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }

    /// Returns true if the app is in an error state.
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Error { .. })
    }

    /// Returns a human-readable state name for logging.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Capturing { .. } => "capturing",
            Self::Processing => "processing",
            Self::DisplayingResult { .. } => "displaying_result",
            Self::Annotating { .. } => "annotating",
            Self::Error { .. } => "error",
        }
    }
}

/// Events that drive state transitions.
#[derive(Debug)]
pub enum AppEvent {
    /// User pressed hotkey or clicked "Capture" in tray.
    CaptureRequested { target: CaptureTarget },

    /// Screenshot capture completed successfully.
    CaptureComplete { snapshot: Snapshot },

    /// User closed the overlay.
    OverlayClosed,

    /// User toggled annotation mode.
    AnnotationToggled,

    /// An error occurred during any phase.
    ErrorOccurred { error: String },

    /// User wants to retry after an error.
    RetryRequested,

    /// User dismissed the error.
    ErrorDismissed,
}

/// Compute the next state given the current state and an event.
///
/// Returns the new state, or an error if the transition is invalid.
pub fn transition(current: AppState, event: AppEvent) -> Result<AppState, SnapTextError> {
    match (current, event) {
        // Idle -> Capturing
        (AppState::Idle, AppEvent::CaptureRequested { target }) => {
            Ok(AppState::Capturing { target })
        }

        // Capturing -> Processing (capture done, now OCR)
        // Note: in practice, capture + OCR happen together, so we may skip Processing
        // and go directly to DisplayingResult. Keeping Processing for explicit tracking.
        (AppState::Capturing { .. }, AppEvent::CaptureComplete { snapshot }) => {
            Ok(AppState::DisplayingResult { snapshot })
        }

        // DisplayingResult -> Idle (overlay closed)
        (AppState::DisplayingResult { .. }, AppEvent::OverlayClosed) => Ok(AppState::Idle),

        // DisplayingResult -> Annotating
        (AppState::DisplayingResult { snapshot }, AppEvent::AnnotationToggled) => {
            Ok(AppState::Annotating { snapshot })
        }

        // Annotating -> DisplayingResult (toggle annotation off)
        (AppState::Annotating { snapshot }, AppEvent::AnnotationToggled) => {
            Ok(AppState::DisplayingResult { snapshot })
        }

        // Annotating -> Idle (overlay closed while annotating)
        (AppState::Annotating { .. }, AppEvent::OverlayClosed) => Ok(AppState::Idle),

        // Any state -> Error
        (state, AppEvent::ErrorOccurred { error }) => Ok(AppState::Error {
            error,
            previous_state: Box::new(state),
        }),

        // Error -> retry (go back to previous state)
        (AppState::Error { previous_state, .. }, AppEvent::RetryRequested) => {
            Ok(*previous_state)
        }

        // Error -> dismissed (go to idle)
        (AppState::Error { .. }, AppEvent::ErrorDismissed) => Ok(AppState::Idle),

        // Allow new capture while displaying results (re-capture)
        (AppState::DisplayingResult { .. }, AppEvent::CaptureRequested { target }) => {
            Ok(AppState::Capturing { target })
        }

        // Invalid transition
        (state, event) => Err(SnapTextError::Config(format!(
            "Invalid state transition: {} + {:?}",
            state.name(),
            event
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::capture::CaptureTarget;
    use crate::domain::snapshot::Snapshot;
    use image::RgbaImage;

    fn dummy_snapshot() -> Snapshot {
        Snapshot::new(RgbaImage::new(100, 100), "test text".into(), 0.95)
    }

    #[test]
    fn idle_to_capturing() {
        let state = AppState::Idle;
        let event = AppEvent::CaptureRequested {
            target: CaptureTarget::FullScreen,
        };
        let next = transition(state, event).unwrap();
        assert!(matches!(next, AppState::Capturing { .. }));
    }

    #[test]
    fn capturing_to_displaying() {
        let state = AppState::Capturing {
            target: CaptureTarget::FullScreen,
        };
        let event = AppEvent::CaptureComplete {
            snapshot: dummy_snapshot(),
        };
        let next = transition(state, event).unwrap();
        assert!(matches!(next, AppState::DisplayingResult { .. }));
    }

    #[test]
    fn displaying_to_idle() {
        let state = AppState::DisplayingResult {
            snapshot: dummy_snapshot(),
        };
        let next = transition(state, AppEvent::OverlayClosed).unwrap();
        assert!(matches!(next, AppState::Idle));
    }

    #[test]
    fn displaying_to_annotating() {
        let state = AppState::DisplayingResult {
            snapshot: dummy_snapshot(),
        };
        let next = transition(state, AppEvent::AnnotationToggled).unwrap();
        assert!(matches!(next, AppState::Annotating { .. }));
    }

    #[test]
    fn annotating_to_displaying() {
        let state = AppState::Annotating {
            snapshot: dummy_snapshot(),
        };
        let next = transition(state, AppEvent::AnnotationToggled).unwrap();
        assert!(matches!(next, AppState::DisplayingResult { .. }));
    }

    #[test]
    fn any_state_to_error() {
        let state = AppState::Idle;
        let next = transition(
            state,
            AppEvent::ErrorOccurred {
                error: "test error".into(),
            },
        )
        .unwrap();
        assert!(matches!(next, AppState::Error { .. }));
    }

    #[test]
    fn error_retry_returns_to_previous() {
        let state = AppState::Error {
            error: "test".into(),
            previous_state: Box::new(AppState::Idle),
        };
        let next = transition(state, AppEvent::RetryRequested).unwrap();
        assert!(matches!(next, AppState::Idle));
    }

    #[test]
    fn error_dismissed_returns_to_idle() {
        let state = AppState::Error {
            error: "test".into(),
            previous_state: Box::new(AppState::Capturing {
                target: CaptureTarget::FullScreen,
            }),
        };
        let next = transition(state, AppEvent::ErrorDismissed).unwrap();
        assert!(matches!(next, AppState::Idle));
    }

    #[test]
    fn recapture_while_displaying() {
        let state = AppState::DisplayingResult {
            snapshot: dummy_snapshot(),
        };
        let next = transition(
            state,
            AppEvent::CaptureRequested {
                target: CaptureTarget::FullScreen,
            },
        )
        .unwrap();
        assert!(matches!(next, AppState::Capturing { .. }));
    }
}
