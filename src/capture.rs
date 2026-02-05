use image::RgbaImage;
use xcap::Monitor;

use crate::SnapTextError;

// Re-export domain trait so existing `use snaptext::capture::ScreenCapturer` still works
pub use crate::domain::capture::{CaptureRequest, CaptureTarget, ScreenCapturer};

/// Default implementation using xcap (ScreenCaptureKit under the hood on macOS).
pub struct XcapCapturer;

impl ScreenCapturer for XcapCapturer {
    fn capture_full_screen(&self) -> crate::Result<RgbaImage> {
        let monitors = Monitor::all().map_err(|e| SnapTextError::Capture(e.to_string()))?;

        let monitor = monitors
            .into_iter()
            .next()
            .ok_or_else(|| SnapTextError::Capture("No monitors found".into()))?;

        let img = monitor
            .capture_image()
            .map_err(|e| SnapTextError::Capture(e.to_string()))?;

        Ok(img)
    }

    fn capture_region(&self, x: u32, y: u32, width: u32, height: u32) -> crate::Result<RgbaImage> {
        let full = self.capture_full_screen()?;
        crop_region(&full, x, y, width, height)
    }
}

/// Crop a region from a full-screen capture.
pub fn crop_region(
    img: &RgbaImage,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> crate::Result<RgbaImage> {
    if x + width > img.width() || y + height > img.height() {
        return Err(SnapTextError::Capture(format!(
            "Region ({},{} {}x{}) exceeds image bounds ({}x{})",
            x,
            y,
            width,
            height,
            img.width(),
            img.height()
        )));
    }

    let cropped = image::imageops::crop_imm(img, x, y, width, height).to_image();
    Ok(cropped)
}

/// Save an image to disk.
pub fn save_image(img: &RgbaImage, path: &std::path::Path) -> crate::Result<()> {
    img.save(path)?;
    tracing::info!("Screenshot saved to {}", path.display());
    Ok(())
}
