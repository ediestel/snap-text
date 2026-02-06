//! Apple Vision framework OCR engine.
//!
//! Uses VNRecognizeTextRequest to extract text from in-memory images.
//! Converts DynamicImage to PNG bytes, loads via NSData for Vision processing.

use crate::domain::ocr::{OcrEngine, OcrResult};
use crate::SnapTextError;
use image::DynamicImage;

/// Apple Vision framework OCR engine.
///
/// Hardware-accelerated on Apple Silicon via Neural Engine.
/// Configured with language hints for improved accuracy.
pub struct VisionOcrEngine {
    language: String,
}

impl VisionOcrEngine {
    pub fn new(language: String) -> Self {
        Self { language }
    }
}

impl OcrEngine for VisionOcrEngine {
    fn recognize(&self, image: &DynamicImage) -> crate::Result<OcrResult> {
        use objc2::AnyThread;
        use objc2::rc::Retained;
        use objc2_foundation::{NSArray, NSDictionary, NSString, NSURL};
        use objc2_vision::{VNImageRequestHandler, VNRecognizeTextRequest};
        use std::io::Write;

        // Save image to temp file for Vision framework
        // (VNImageRequestHandler works most reliably with file URLs)
        let tmp = std::env::temp_dir().join("snaptext_ocr_tmp.png");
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

        let ns_path = NSString::from_str(path_str);
        let url = NSURL::fileURLWithPath(&ns_path);

        let request = VNRecognizeTextRequest::new();

        // Set recognition languages for better accuracy
        let lang_ns = NSString::from_str(&self.language);
        let languages = NSArray::from_retained_slice(&[lang_ns]);
        request.setRecognitionLanguages(&languages);

        // SAFETY: Creating VNImageRequestHandler from file URL.
        // The URL points to a valid PNG file we just wrote.
        let handler = unsafe {
            VNImageRequestHandler::initWithURL_options(
                VNImageRequestHandler::alloc(),
                &url,
                &NSDictionary::new(),
            )
        };

        let requests = NSArray::from_retained_slice(&[
            Retained::into_super(Retained::into_super(request.clone())),
        ]);

        handler
            .performRequests_error(&requests)
            .map_err(|e| SnapTextError::Ocr(format!("Vision request failed: {}", e)))?;

        // Clean up temp file
        let _ = std::fs::remove_file(&tmp);

        // Extract results
        let results = request.results();
        let mut text_parts = Vec::new();
        let mut total_confidence = 0.0;
        let mut count = 0usize;

        if let Some(observations) = results {
            let obs_vec: Vec<_> = observations.to_vec();
            for obs in &obs_vec {
                let candidates = obs.topCandidates(1);
                let cands_vec: Vec<_> = candidates.to_vec();
                if let Some(candidate) = cands_vec.first() {
                    let s = candidate.string();
                    text_parts.push(s.to_string());
                    total_confidence += candidate.confidence() as f64;
                    count += 1;
                }
            }
        }

        let avg_confidence = if count > 0 {
            total_confidence / count as f64
        } else {
            0.0
        };

        Ok(OcrResult {
            text: text_parts.join("\n"),
            confidence: avg_confidence,
        })
    }

    fn supported_languages(&self) -> Vec<String> {
        vec![
            "en".into(), "es".into(), "fr".into(), "de".into(),
            "it".into(), "pt".into(), "zh".into(), "ja".into(), "ko".into(),
        ]
    }
}

// SAFETY: VisionOcrEngine only holds a String which is Send + Sync.
unsafe impl Send for VisionOcrEngine {}
unsafe impl Sync for VisionOcrEngine {}
