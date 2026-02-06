//! Caching OCR engine decorator.

use std::sync::{Arc, Mutex};

use image::DynamicImage;
use lru::LruCache;

use crate::domain::ocr::{OcrEngine, OcrResult};
use crate::Result;

/// Statistics for cache performance tracking.
#[derive(Debug, Clone, Default)]
pub struct CacheStats {
    pub hits: usize,
    pub misses: usize,
    pub evictions: usize,
}

impl CacheStats {
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            0.0
        } else {
            self.hits as f64 / total as f64
        }
    }
}

/// Caching decorator for OCR engines.
///
/// Uses content-based hashing (blake3) to identify identical images
/// and caches OCR results in an LRU cache.
pub struct CachingOcrEngine {
    inner: Box<dyn OcrEngine>,
    cache: Arc<Mutex<LruCache<[u8; 32], OcrResult>>>,
    stats: Arc<Mutex<CacheStats>>,
}

impl CachingOcrEngine {
    /// Create a new caching OCR engine wrapping the given engine.
    ///
    /// # Arguments
    /// * `inner` - The underlying OCR engine to wrap
    /// * `capacity` - Maximum number of cache entries (LRU eviction)
    pub fn new(inner: Box<dyn OcrEngine>, capacity: usize) -> Self {
        Self {
            inner,
            cache: Arc::new(Mutex::new(LruCache::new(
                std::num::NonZeroUsize::new(capacity).unwrap(),
            ))),
            stats: Arc::new(Mutex::new(CacheStats::default())),
        }
    }

    /// Clear all cached OCR results.
    pub fn clear_cache(&self) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.clear();
        }
    }

    /// Get cache statistics.
    pub fn cache_stats(&self) -> CacheStats {
        self.stats.lock().unwrap().clone()
    }

    /// Compute content hash for an image.
    fn hash_image(image: &DynamicImage) -> [u8; 32] {
        let bytes = image.as_bytes();
        let hash = blake3::hash(bytes);
        *hash.as_bytes()
    }
}

// Implement OcrEngine for both CachingOcrEngine and Arc<CachingOcrEngine>
impl OcrEngine for CachingOcrEngine {
    fn recognize(&self, image: &DynamicImage) -> Result<OcrResult> {
        let hash = Self::hash_image(image);

        // Check cache first
        {
            let mut cache = self.cache.lock().unwrap();
            if let Some(result) = cache.get(&hash) {
                tracing::debug!("OCR cache hit");
                self.stats.lock().unwrap().hits += 1;
                return Ok(result.clone());
            }
        }

        // Cache miss - perform OCR
        tracing::debug!("OCR cache miss");
        self.stats.lock().unwrap().misses += 1;

        let result = self.inner.recognize(image)?;

        // Store in cache
        {
            let mut cache = self.cache.lock().unwrap();
            if cache.len() == cache.cap().get() {
                // About to evict
                self.stats.lock().unwrap().evictions += 1;
            }
            cache.put(hash, result.clone());
        }

        Ok(result)
    }

    fn supported_languages(&self) -> Vec<String> {
        self.inner.supported_languages()
    }
}

// Also implement for Arc<CachingOcrEngine> to allow easy cloning
impl OcrEngine for Arc<CachingOcrEngine> {
    fn recognize(&self, image: &DynamicImage) -> Result<OcrResult> {
        (**self).recognize(image)
    }

    fn supported_languages(&self) -> Vec<String> {
        (**self).supported_languages()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, RgbaImage};

    // Mock OCR engine for testing
    struct MockOcrEngine {
        call_count: Arc<Mutex<usize>>,
    }

    impl MockOcrEngine {
        fn new() -> Self {
            Self {
                call_count: Arc::new(Mutex::new(0)),
            }
        }

        fn get_call_count(&self) -> usize {
            *self.call_count.lock().unwrap()
        }
    }

    impl OcrEngine for MockOcrEngine {
        fn recognize(&self, _image: &DynamicImage) -> Result<OcrResult> {
            *self.call_count.lock().unwrap() += 1;
            Ok(OcrResult {
                text: "test text".into(),
                confidence: 0.9,
            })
        }

        fn supported_languages(&self) -> Vec<String> {
            vec!["en".into()]
        }
    }

    #[test]
    fn test_cache_hit() {
        let mock = MockOcrEngine::new();
        let cache = CachingOcrEngine::new(Box::new(mock), 10);

        let img = DynamicImage::ImageRgba8(RgbaImage::new(100, 100));

        // First call - miss
        let result1 = cache.recognize(&img).unwrap();
        assert_eq!(result1.text, "test text");

        // Second call with same image - hit
        let result2 = cache.recognize(&img).unwrap();
        assert_eq!(result2.text, "test text");

        // Verify stats show one hit, one miss
        let stats = cache.cache_stats();
        assert_eq!(stats.hits, 1);
        assert_eq!(stats.misses, 1);
    }

    #[test]
    fn test_cache_miss_different_images() {
        let mock = MockOcrEngine::new();
        let cache = CachingOcrEngine::new(Box::new(mock), 10);

        let img1 = DynamicImage::ImageRgba8(RgbaImage::new(100, 100));
        let img2 = DynamicImage::ImageRgba8(RgbaImage::new(200, 200));

        cache.recognize(&img1).unwrap();
        cache.recognize(&img2).unwrap();

        let stats = cache.cache_stats();
        assert_eq!(stats.hits, 0);
        assert_eq!(stats.misses, 2);
    }

    #[test]
    fn test_clear_cache() {
        let mock = MockOcrEngine::new();
        let cache = CachingOcrEngine::new(Box::new(mock), 10);

        let img = DynamicImage::ImageRgba8(RgbaImage::new(100, 100));

        // Add to cache
        cache.recognize(&img).unwrap();

        // Clear
        cache.clear_cache();

        // Should be a miss now
        cache.recognize(&img).unwrap();

        let stats = cache.cache_stats();
        assert_eq!(stats.misses, 2); // Both were misses
    }

    #[test]
    fn test_lru_eviction() {
        let mock = MockOcrEngine::new();
        let cache = CachingOcrEngine::new(Box::new(mock), 2); // Small cache

        let img1 = DynamicImage::ImageRgba8(RgbaImage::new(100, 100));
        let img2 = DynamicImage::ImageRgba8(RgbaImage::new(200, 200));
        let img3 = DynamicImage::ImageRgba8(RgbaImage::new(300, 300));

        // Fill cache
        cache.recognize(&img1).unwrap();
        cache.recognize(&img2).unwrap();

        // This should evict img1
        cache.recognize(&img3).unwrap();

        let stats = cache.cache_stats();
        assert_eq!(stats.evictions, 1);
    }

    #[test]
    fn test_cache_stats() {
        let mock = MockOcrEngine::new();
        let cache = CachingOcrEngine::new(Box::new(mock), 10);

        let img = DynamicImage::ImageRgba8(RgbaImage::new(100, 100));

        // Miss
        cache.recognize(&img).unwrap();
        let stats = cache.cache_stats();
        assert_eq!(stats.hit_rate(), 0.0);

        // Hit
        cache.recognize(&img).unwrap();
        let stats = cache.cache_stats();
        assert_eq!(stats.hit_rate(), 0.5);

        // Another hit
        cache.recognize(&img).unwrap();
        let stats = cache.cache_stats();
        assert!((stats.hit_rate() - 0.666).abs() < 0.01);
    }
}
