//! Tesseract OCR engine (cross-platform fallback).
//!
//! Requires system installation: brew install tesseract leptonica

use crate::domain::ocr::{OcrEngine, OcrResult};
use crate::SnapTextError;
use image::DynamicImage;

/// Tesseract OCR engine.
///
/// Cross-platform fallback when Vision framework is unavailable.
pub struct TesseractOcrEngine {
    language: String,
}

impl TesseractOcrEngine {
    pub fn new(language: String) -> Self {
        Self { language }
    }
}

impl OcrEngine for TesseractOcrEngine {
    fn recognize(&self, image: &DynamicImage) -> crate::Result<OcrResult> {
        use std::io::Write;

        // Save to temp file for Tesseract
        let tmp = std::env::temp_dir().join("snaptext_tess_tmp.png");
        {
            let mut f = std::fs::File::create(&tmp)
                .map_err(|e| SnapTextError::Ocr(format!("Failed to create temp file: {}", e)))?;
            image
                .write_to(&mut f, image::ImageFormat::Png)
                .map_err(|e| SnapTextError::Ocr(format!("Failed to encode image: {}", e)))?;
            f.flush()
                .map_err(|e| SnapTextError::Ocr(format!("Failed to flush temp file: {}", e)))?;
        }

        let path_str = tmp
            .to_str()
            .ok_or_else(|| SnapTextError::Ocr("Invalid temp path".into()))?;

        let tess = tesseract::Tesseract::new(None, Some(&self.language))
            .map_err(|e| SnapTextError::Ocr(format!("Tesseract init failed: {}", e)))?
            .set_image(path_str)
            .map_err(|e| SnapTextError::Ocr(format!("Image load failed: {}", e)))?;

        let text = tess
            .get_text()
            .map_err(|e| SnapTextError::Ocr(format!("Recognition failed: {}", e)))?;

        let confidence = tess.mean_text_conf() as f64 / 100.0;

        let _ = std::fs::remove_file(&tmp);

        Ok(OcrResult { text, confidence })
    }

    fn supported_languages(&self) -> Vec<String> {
        // Tesseract supports many languages via tessdata
        vec!["eng".into(), "spa".into(), "fra".into(), "deu".into()]
    }
}
