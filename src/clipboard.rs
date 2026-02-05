use arboard::Clipboard;

use crate::SnapTextError;

/// Manages clipboard operations.
pub struct ClipboardManager {
    clipboard: Clipboard,
}

impl ClipboardManager {
    pub fn new() -> crate::Result<Self> {
        let clipboard =
            Clipboard::new().map_err(|e| SnapTextError::Clipboard(e.to_string()))?;
        Ok(Self { clipboard })
    }

    pub fn copy_text(&mut self, text: &str) -> crate::Result<()> {
        self.clipboard
            .set_text(text)
            .map_err(|e| SnapTextError::Clipboard(e.to_string()))?;
        tracing::info!("Text copied to clipboard ({} chars)", text.len());
        Ok(())
    }

    pub fn copy_image(&mut self, img: &image::RgbaImage) -> crate::Result<()> {
        let img_data = arboard::ImageData {
            width: img.width() as usize,
            height: img.height() as usize,
            bytes: std::borrow::Cow::Borrowed(img.as_raw()),
        };
        self.clipboard
            .set_image(img_data)
            .map_err(|e| SnapTextError::Clipboard(e.to_string()))?;
        tracing::info!("Image copied to clipboard");
        Ok(())
    }
}
