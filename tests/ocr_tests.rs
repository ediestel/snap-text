use image::DynamicImage;
use snaptext::ocr::{OcrEngine, OcrResult};
use snaptext::SnapTextError;

/// Mock OCR engine for testing
struct MockOcrEngine {
    response: String,
    confidence: f64,
}

impl OcrEngine for MockOcrEngine {
    fn recognize(&self, _image: &DynamicImage) -> snaptext::Result<OcrResult> {
        Ok(OcrResult {
            text: self.response.clone(),
            confidence: self.confidence,
        })
    }

    fn supported_languages(&self) -> Vec<String> {
        vec!["en".to_string(), "test".to_string()]
    }
}

#[test]
fn test_mock_ocr_engine() {
    let engine = MockOcrEngine {
        response: "Hello from mock!".to_string(),
        confidence: 0.95,
    };

    let test_image = DynamicImage::new_rgb8(100, 100);
    let result = engine.recognize(&test_image);

    assert!(result.is_ok());
    let ocr = result.unwrap();
    assert_eq!(ocr.text, "Hello from mock!");
    assert!((ocr.confidence - 0.95).abs() < f64::EPSILON);
}

#[test]
fn test_supported_languages() {
    let engine = MockOcrEngine {
        response: String::new(),
        confidence: 0.0,
    };

    let languages = engine.supported_languages();
    assert_eq!(languages, vec!["en", "test"]);
}

/// Mock engine that always fails
struct FailingOcrEngine;

impl OcrEngine for FailingOcrEngine {
    fn recognize(&self, _image: &DynamicImage) -> snaptext::Result<OcrResult> {
        Err(SnapTextError::Ocr("Simulated failure".to_string()))
    }

    fn supported_languages(&self) -> Vec<String> {
        vec![]
    }
}

#[test]
fn test_failing_ocr_engine() {
    let engine = FailingOcrEngine;
    let test_image = DynamicImage::new_rgb8(100, 100);
    let result = engine.recognize(&test_image);

    assert!(result.is_err());
    match result {
        Err(SnapTextError::Ocr(msg)) => assert_eq!(msg, "Simulated failure"),
        _ => panic!("Expected OCR error"),
    }
}
