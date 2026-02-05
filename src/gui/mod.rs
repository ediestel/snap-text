//! GUI module for SnapText overlay window.
//!
//! Provides a floating overlay that displays captured screenshots with OCR text,
//! action buttons (copy, save, annotate), and annotation tools.

pub mod annotation;
pub mod overlay;

pub use annotation::{AnnotationState, AnnotationTool};
pub use overlay::{OverlayAction, OverlayWindow};
