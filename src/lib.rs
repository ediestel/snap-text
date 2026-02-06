pub mod domain;
pub mod persistence;
pub mod telemetry;

pub mod app;
pub mod capture;
pub mod clipboard;
pub mod config;
pub mod gui;
pub mod hotkey;
pub mod ocr;
pub mod permissions;
pub mod tray;
pub mod utils;

use thiserror::Error;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_NAME: &str = "SnapText";
pub const DEFAULT_HOTKEY: &str = "CmdOrCtrl+Shift+2";
pub const DEFAULT_SAVE_DIR: &str = "Screenshots/SnapText";

#[derive(Error, Debug)]
pub enum SnapTextError {
    #[error("Screen capture failed: {0}")]
    Capture(String),

    #[error("OCR failed: {0}")]
    Ocr(String),

    #[error("Clipboard error: {0}")]
    Clipboard(String),

    #[error("Hotkey registration failed: {0}")]
    Hotkey(String),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Permission denied: {0}")]
    Permission(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),
}

pub type Result<T> = std::result::Result<T, SnapTextError>;
