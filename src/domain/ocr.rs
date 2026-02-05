//! OCR domain types and traits.
//!
//! Defines the `OcrEngine` port and `OcrResult` value object.
//! Infrastructure adapters (Vision, Tesseract) implement the trait.

/// Result of an OCR operation.
#[derive(Debug, Clone)]
pub struct OcrResult {
    /// Extracted text content.
    pub text: String,
    /// Average confidence score (0.0 to 1.0).
    pub confidence: f64,
}

impl OcrResult {
    pub fn empty() -> Self {
        Self {
            text: String::new(),
            confidence: 0.0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
}

/// Port: abstracting OCR backends for testability and flexibility.
///
/// Implementations extract text from in-memory images. The orchestrator
/// tries multiple engines in priority order with graceful fallback.
pub trait OcrEngine: Send + Sync {
    /// Extract text from an in-memory image.
    fn recognize(&self, image: &image::DynamicImage) -> crate::Result<OcrResult>;

    /// Returns list of supported language codes (e.g., ["en", "es", "fr"]).
    fn supported_languages(&self) -> Vec<String>;
}
