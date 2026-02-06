//! AppContext — central application state wrapping the state machine.
//!
//! Owns the current state, configuration, command history, and event bus.
//! All state mutations go through this context.

use std::sync::Arc;

use crate::config::AppConfig;
use crate::domain::snapshot::{Snapshot, SnapshotId, SnapshotMetadata};
use crate::persistence::SnapshotRepository;

use super::commands::Command;
use super::error_recovery::ErrorRecoveryOrchestrator;
use super::event_bus::{EventBus, SystemEvent};
use super::state_machine::{self, AppEvent, AppState};

/// Central application context.
///
/// All state changes flow through `transition()` and `execute_command()`.
/// The event bus notifies listeners of state changes for decoupled reactions.
pub struct AppContext {
    state: AppState,
    config: AppConfig,
    repository: Arc<dyn SnapshotRepository>,
    command_history: Vec<Box<dyn Command>>,
    event_bus: EventBus,
    error_recovery: ErrorRecoveryOrchestrator,
}

impl AppContext {
    /// Create a new application context with the given configuration and repository.
    pub fn new(config: AppConfig, repository: Arc<dyn SnapshotRepository>) -> Self {
        Self {
            state: AppState::Idle,
            config,
            repository,
            command_history: Vec::new(),
            event_bus: EventBus::new(),
            error_recovery: ErrorRecoveryOrchestrator::new(),
        }
    }

    // -- State Machine --

    /// Get the current application state.
    pub fn state(&self) -> &AppState {
        &self.state
    }

    /// Transition to a new state based on an event.
    pub fn transition(&mut self, event: AppEvent) -> crate::Result<()> {
        let from_name = self.state.name().to_string();
        let new_state = state_machine::transition(
            // Clone the current state for the transition function.
            // This is needed because the state machine is a pure function.
            std::mem::replace(&mut self.state, AppState::Idle),
            event,
        )?;
        let to_name = new_state.name().to_string();

        tracing::info!("State: {} -> {}", from_name, to_name);
        self.state = new_state;

        self.event_bus.publish(SystemEvent::StateChanged {
            from: from_name,
            to: to_name,
        });

        Ok(())
    }

    // -- Snapshot Management --

    /// Store a snapshot and transition to DisplayingResult.
    pub fn capture_completed(&mut self, snapshot: Snapshot) -> crate::Result<()> {
        let id = snapshot.id;
        let text_len = snapshot.text.len();

        // Save to repository
        self.repository.save(snapshot.clone())?;

        self.event_bus.publish(SystemEvent::CaptureCompleted {
            snapshot_id: id,
            text_length: text_len,
        });

        self.transition(AppEvent::CaptureComplete { snapshot })
    }

    /// Get a snapshot by ID.
    pub fn get_snapshot(&self, id: &SnapshotId) -> crate::Result<Option<Snapshot>> {
        self.repository.get(id)
    }

    /// List snapshot metadata (lightweight, no image data).
    pub fn list_snapshot_metadata(&self, limit: usize, offset: usize) -> crate::Result<Vec<SnapshotMetadata>> {
        self.repository.list_metadata(limit, offset)
    }

    /// Get the total number of snapshots in the repository.
    pub fn snapshot_count(&self) -> crate::Result<usize> {
        self.repository.count()
    }

    /// Get the current snapshot (if displaying or annotating).
    pub fn current_snapshot(&self) -> Option<&Snapshot> {
        match &self.state {
            AppState::DisplayingResult { snapshot } => Some(snapshot),
            AppState::Annotating { snapshot } => Some(snapshot),
            _ => None,
        }
    }

    // -- Command Execution --

    /// Execute a command and push it onto the history stack.
    pub fn execute_command(&mut self, mut cmd: Box<dyn Command>) -> crate::Result<()> {
        tracing::info!("Executing command: {}", cmd.description());
        cmd.execute(self)?;
        self.command_history.push(cmd);
        Ok(())
    }

    /// Undo the last command.
    pub fn undo_last_command(&mut self) -> crate::Result<bool> {
        if let Some(mut cmd) = self.command_history.pop() {
            tracing::info!("Undoing command: {}", cmd.description());
            cmd.undo(self)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Number of commands in the undo history.
    pub fn command_history_len(&self) -> usize {
        self.command_history.len()
    }

    // -- Configuration --

    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut AppConfig {
        &mut self.config
    }

    // -- Event Bus --

    pub fn event_bus(&self) -> &EventBus {
        &self.event_bus
    }

    // -- Error Recovery --

    pub fn error_recovery(&self) -> &ErrorRecoveryOrchestrator {
        &self.error_recovery
    }
}

impl std::fmt::Debug for AppContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppContext")
            .field("state", &self.state.name())
            .field("snapshots", &self.repository.count().unwrap_or(0))
            .field("command_history", &self.command_history.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::capture::CaptureTarget;
    use crate::persistence::InMemorySnapshotRepository;
    use image::RgbaImage;

    fn test_context() -> AppContext {
        let repository = Arc::new(InMemorySnapshotRepository::new());
        AppContext::new(AppConfig::default(), repository)
    }

    fn dummy_snapshot() -> Snapshot {
        Snapshot::new(RgbaImage::new(100, 100), "hello world".into(), 0.9)
    }

    #[test]
    fn starts_idle() {
        let ctx = test_context();
        assert!(ctx.state().is_idle());
    }

    #[test]
    fn capture_flow() {
        let mut ctx = test_context();

        // Idle -> Capturing
        ctx.transition(AppEvent::CaptureRequested {
            target: CaptureTarget::FullScreen,
        })
        .unwrap();
        assert!(matches!(ctx.state(), AppState::Capturing { .. }));

        // Capturing -> DisplayingResult
        let snap = dummy_snapshot();
        ctx.capture_completed(snap).unwrap();
        assert!(matches!(ctx.state(), AppState::DisplayingResult { .. }));

        // DisplayingResult -> Idle
        ctx.transition(AppEvent::OverlayClosed).unwrap();
        assert!(ctx.state().is_idle());
    }

    #[test]
    fn snapshot_stored_on_capture() {
        let mut ctx = test_context();
        ctx.transition(AppEvent::CaptureRequested {
            target: CaptureTarget::FullScreen,
        })
        .unwrap();

        let snap = dummy_snapshot();
        let id = snap.id;
        ctx.capture_completed(snap).unwrap();

        assert!(ctx.get_snapshot(&id).unwrap().is_some());
        assert!(ctx.current_snapshot().is_some());
    }
}
