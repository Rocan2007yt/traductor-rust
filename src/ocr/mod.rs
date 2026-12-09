//! Módulo OCR con sherpa-onnx PP-OCRv4

pub mod sherpa;
pub mod preprocess;

use std::sync::Arc;

use anyhow::Result;
use image::RgbaImage;
use serde::{Deserialize, Serialize};
use tracing::{debug, info};

use crate::settings::OcrSettings;

/// Resultado de OCR
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrResult {
    pub text: String,
    pub confidence: f32,
    pub boxes: Vec<TextBox>,
    pub processing_time_ms: u64,
}

/// Caja de texto detectada
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextBox {
    pub text: String,
    pub confidence: f32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub angle: f32,
}

/// Trait para motores OCR
pub trait OcrEngine: Send + Sync {
    fn name(&self) -> &'static str;
    fn is_ready(&self) -> bool;
    fn recognize(&self, image: &RgbaImage) -> Result<OcrResult>;
    fn recognize_with_regions(&self, image: &RgbaImage, regions: &[(i32, i32, i32, i32)]) -> Result<Vec<OcrResult>>;
    fn shutdown(&self);
}

/// Configuración OCR
#[derive(Debug, Clone)]
pub struct OcrConfig {
    pub detection_threshold: f32,
    pub recognition_threshold: f32,
    pub max_image_dimension: u32,
    pub use_gpu: bool,
    pub num_threads: usize,
    pub language: Option<String>,
}

impl From<OcrSettings> for OcrConfig {
    fn from(settings: OcrSettings) -> Self {
        Self {
            detection_threshold: settings.detection_threshold,
            recognition_threshold: settings.recognition_threshold,
            max_image_dimension: settings.max_image_dimension,
            use_gpu: settings.use_gpu,
            num_threads: settings.num_threads,
            language: settings.language,
        }
    }
}

/// Factory para crear motores OCR
pub struct OcrFactory;

impl OcrFactory {
    pub fn create(settings: OcrSettings) -> Arc<dyn OcrEngine> {
        match settings.engine {
            crate::settings::OcrEngineType::SherpaOnnx => {
                Arc::new(sherpa::SherpaOcr::new(
                    "assets/models/ocr".into(),
                    settings.into(),
                ))
            }
            crate::settings::OcrEngineType::Tesseract => {
                Arc::new(sherpa::SherpaOcr::new(
                    "assets/models/ocr".into(),
                    settings.into(),
                ))
            }
        }
    }
}

/// Preprocesamiento de imagen para OCR
pub mod preprocess {
    use image::{ImageBuffer, Rgba};

    #[derive(Debug, Clone, Copy)]
    pub struct PreprocessOptions {
        pub max_dimension: u32,
        pub enhance_contrast: bool,
        pub denoise: bool,
        pub binarize: bool,
        pub deskew: bool,
    }

    impl Default for PreprocessOptions {
        fn default() -> Self {
            Self {
                max_dimension: 3200,
                enhance_contrast: true,
                denoise: true,
                binarize: false,
                deskew: false,
            }
        }
    }

    pub fn preprocess_for_ocr(
        img: &ImageBuffer<Rgba<u8>, Vec<u8>>,
        options: PreprocessOptions,
    ) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
        let mut img = img.clone();
        let (width, height) = img.dimensions();

        if width > options.max_dimension || height > options.max_dimension {
            let scale = (options.max_dimension as f32 / width.max(height) as f32).min(1.0);
            let new_width = (width as f32 * scale) as u32;
            let new_height = (height as f32 * scale) as u32;
            img = image::imageops::resize(&img, new_width, new_height, image::imageops::FilterType::Lanczos3);
        }

        img
    }

    pub fn enhance_contrast(img: &ImageBuffer<Rgba<u8>, Vec<u8>>) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
        img
    }

    pub fn adaptive_binarize(img: &ImageBuffer<Rgba<u8>, Vec<u8>>) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
        img
    }

    pub fn crop_to_text_region(
        img: &ImageBuffer<Rgba<u8>, Vec<u8>>,
        padding: u32,
    ) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
        img.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};

    #[test]
    fn test_preprocess_resize() {
        let img = ImageBuffer::from_fn(4000, 3000, |_, _| Rgba([128, 128, 128, 255]));
        let opts = PreprocessOptions::default();
        let result = preprocess::preprocess_for_ocr(&img, opts);
        assert!(result.width() <= 3200);
        assert!(result.height() <= 3200);
    }
}