//! Application layer — state management, commands, and event coordination.
//!
//! Sits between the presentation layer (main.rs, gui/) and the domain layer.
//! Owns the AppContext (state machine + command history + event bus).

pub mod commands;
pub mod event_bus;
pub mod state;
pub mod state_machine;

pub use commands::Command;
pub use event_bus::{EventBus, SystemEvent};
pub use state::AppContext;
pub use state_machine::{AppEvent, AppState};
