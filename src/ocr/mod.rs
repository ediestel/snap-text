//! OCR (Optical Character Recognition) module for SnapText.
//!
//! Provides text extraction from images using pluggable OCR engines.
//! The primary engine on macOS is Apple's Vision framework.

use crate::SnapTextError;

// Re-export domain types so existing imports still work
pub use crate::domain::ocr::{OcrEngine, OcrResult};

pub mod cache;

#[cfg(all(target_os = "macos", feature = "vision-ocr"))]
pub mod vision;

#[cfg(feature = "tesseract-ocr")]
pub mod tesseract;

#[cfg(all(target_os = "macos", feature = "vision-ocr"))]
pub use vision::VisionOcrEngine;

#[cfg(feature = "tesseract-ocr")]
pub use tesseract::TesseractOcrEngine;

/// Orchestrator that tries OCR engines in priority order with fallback.
pub struct OcrOrchestrator {
    engines: Vec<Box<dyn OcrEngine>>,
}

impl OcrOrchestrator {
    pub fn new(language: &str) -> Self {
        let mut engines: Vec<Box<dyn OcrEngine>> = Vec::new();

        // Priority 1: Apple Vision framework (macOS, fastest & best quality)
        #[cfg(all(target_os = "macos", feature = "vision-ocr"))]
        {
            engines.push(Box::new(VisionOcrEngine::new(language.to_string())));
            tracing::info!("Registered VisionOcrEngine (Apple Vision framework)");
        }

        // Priority 2: Tesseract (cross-platform fallback)
        #[cfg(feature = "tesseract-ocr")]
        {
            let lang = std::env::var("SNAPTEXT_OCR_LANG")
                .unwrap_or_else(|_| "eng".to_string());
            engines.push(Box::new(TesseractOcrEngine::new(lang.clone())));
            tracing::info!("Registered TesseractOcrEngine (language: {})", lang);
        }

        if engines.is_empty() {
            tracing::warn!("No OCR engines registered! Enable vision-ocr or tesseract-ocr feature.");
        }

        Self { engines }
    }

    pub fn recognize(&self, image: &image::DynamicImage) -> crate::Result<OcrResult> {
        for engine in &self.engines {
            match engine.recognize(image) {
                Ok(result) if !result.text.is_empty() => return Ok(result),
                Ok(_) => {
                    tracing::warn!("OCR engine returned empty text, trying next");
                    continue;
                }
                Err(e) => {
                    tracing::warn!("OCR engine failed: {}, trying next", e);
                    continue;
                }
            }
        }

        Err(SnapTextError::Ocr("All OCR engines failed".into()))
    }
}

// Implement OcrEngine for OcrOrchestrator to enable wrapping with cache
impl OcrEngine for OcrOrchestrator {
    fn recognize(&self, image: &image::DynamicImage) -> crate::Result<OcrResult> {
        self.recognize(image)
    }

    fn supported_languages(&self) -> Vec<String> {
        // Aggregate supported languages from all registered engines
        let mut languages = Vec::new();
        for engine in &self.engines {
            languages.extend(engine.supported_languages());
        }
        // Deduplicate
        languages.sort();
        languages.dedup();
        languages
    }
}
