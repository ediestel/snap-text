//! Screen capture domain types and traits.
//!
//! Defines the `ScreenCapturer` port (trait) that infrastructure adapters implement.

use image::RgbaImage;

/// What to capture.
#[derive(Debug, Clone)]
pub enum CaptureTarget {
    /// Capture the entire primary screen.
    FullScreen,
    /// Capture a specific rectangular region.
    Region {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
}

impl Default for CaptureTarget {
    fn default() -> Self {
        Self::FullScreen
    }
}

/// A request to capture a screenshot.
#[derive(Debug, Clone)]
pub struct CaptureRequest {
    pub target: CaptureTarget,
}

impl CaptureRequest {
    pub fn full_screen() -> Self {
        Self {
            target: CaptureTarget::FullScreen,
        }
    }

    pub fn region(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            target: CaptureTarget::Region {
                x,
                y,
                width,
                height,
            },
        }
    }
}

/// Port: abstracting screenshot capture for testability.
///
/// Infrastructure adapters (e.g., `XcapCapturer`) implement this trait.
/// Domain and application layers depend only on this interface.
pub trait ScreenCapturer: Send + Sync {
    /// Capture the full primary screen.
    fn capture_full_screen(&self) -> crate::Result<RgbaImage>;

    /// Capture a specific rectangular region.
    fn capture_region(&self, x: u32, y: u32, width: u32, height: u32) -> crate::Result<RgbaImage>;

    /// Execute a capture request (dispatches to the appropriate method).
    fn execute(&self, request: &CaptureRequest) -> crate::Result<RgbaImage> {
        match &request.target {
            CaptureTarget::FullScreen => self.capture_full_screen(),
            CaptureTarget::Region {
                x,
                y,
                width,
                height,
            } => self.capture_region(*x, *y, *width, *height),
        }
    }
}
