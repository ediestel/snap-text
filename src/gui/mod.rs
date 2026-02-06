//! GUI module for SnapText overlay window.
//!
//! Provides a floating overlay that displays captured screenshots with OCR text,
//! action buttons (copy, save, annotate), and annotation tools.

pub mod annotation;
pub mod mock_overlay;
pub mod overlay;
pub mod region_selector;
pub mod traits;

pub use annotation::{AnnotationState, AnnotationTool};
pub use mock_overlay::MockOverlayView;
pub use overlay::EguiOverlay;
pub use region_selector::{RegionSelector, SelectionResult};
pub use traits::{OverlayAction, OverlayView};
