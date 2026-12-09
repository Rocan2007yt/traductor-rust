//! Módulo de traducción offline

pub mod argos;
pub mod cache;
pub mod opus_onnx;
pub mod engine;

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use tracing::{debug, info, warn};

use crate::lang::Language;
use crate::settings::{ModelManager, TranslationSettings};

/// Motor de traducción a utilizar
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TranslationEngine {
    ArgosTranslate,
    OpusOnnx,
    Auto,
}

impl TranslationEngine {
    pub fn name(&self) -> &'static str {
        match self {
            TranslationEngine::ArgosTranslate => "Argos Translate",
            TranslationEngine::OpusOnnx => "OPUS-MT (ONNX)",
            TranslationEngine::Auto => "Automático",
        }
    }
}

/// Trait para motores de traducción (síncrono para dyn compatibility)
pub trait TranslationBackend: Send + Sync {
    fn name(&self) -> &'static str;
    fn is_ready(&self) -> bool;
    fn supported_pairs(&self) -> Vec<(Language, Language)>;
    fn translate(&self, text: &str, from: Language, to: Language) -> Result<String>;
    fn shutdown(&self);
}

/// Traductor principal que gestiona backends y cache
pub struct Translator {
    primary: Box<dyn TranslationBackend>,
    fallback: Option<Box<dyn TranslationBackend>>,
    cache: Arc<TranslationCache>,
    settings: RwLock<TranslationSettings>,
    model_manager: Arc<ModelManager>,
}

impl Translator {
    pub fn new(
        settings: TranslationSettings,
        model_manager: Arc<ModelManager>,
        cache: Arc<TranslationCache>,
    ) -> Self {
        let primary = Self::create_backend(settings.engine, &model_manager, &settings);
        let fallback = if settings.engine != TranslationEngine::OpusOnnx {
            Some(Self::create_backend(TranslationEngine::OpusOnnx, &model_manager, &settings))
        } else {
            None
        };

        info!("Traductor inicializado: primary={}, fallback={}",
            primary.name(),
            fallback.as_ref().map(|f| f.name()).unwrap_or("none")
        );

        Self {
            primary,
            fallback,
            cache,
            settings: RwLock::new(settings),
            model_manager,
        }
    }

    fn create_backend(
        engine: TranslationEngine,
        model_manager: &ModelManager,
        settings: &TranslationSettings,
    ) -> Box<dyn TranslationBackend> {
        match engine {
            TranslationEngine::ArgosTranslate => {
                Box::new(argos::ArgosBackend::new(model_manager.clone(), settings.clone()))
            }
            TranslationEngine::OpusOnnx => {
                Box::new(opus_onnx::OpusOnnxBackend::new(model_manager.clone(), settings.clone()))
            }
            TranslationEngine::Auto => {
                if model_manager.is_translation_ready() {
                    Box::new(argos::ArgosBackend::new(model_manager.clone(), settings.clone()))
                } else {
                    Box::new(opus_onnx::OpusOnnxBackend::new(model_manager.clone(), settings.clone()))
                }
            }
        }
    }

    pub fn translate(&self, text: &str, from: Language, to: Language) -> Result<String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }

        let settings = self.settings.read();
        let cache_key = format!("{}:{}:{}", from.code(), to.code(), text);

        if settings.cache_enabled {
            if let Some(cached) = self.cache.get(&cache_key) {
                debug!("Cache hit para: {} -> {}", from.code(), to.code());
                return Ok(cached);
            }
        }

        drop(settings);

        let result = self.primary.translate(text, from, to);

        match result {
            Ok(translated) => {
                if self.settings.read().cache_enabled {
                    self.cache.insert(cache_key, translated.clone());
                }
                Ok(translated)
            }
            Err(e) => {
                warn!("Error en backend principal {}: {}", self.primary.name(), e);

                if let Some(fallback) = &self.fallback {
                    info!("Intentando fallback: {}", fallback.name());
                    let result = fallback.translate(text, from, to);

                    match result {
                        Ok(translated) => {
                            if self.settings.read().cache_enabled {
                                self.cache.insert(cache_key, translated.clone());
                            }
                            Ok(translated)
                        }
                        Err(e2) => {
                            Err(anyhow::anyhow!("Ambos backends fallaron: primary={}, fallback={}", e, e2))
                        }
                    }
                } else {
                    Err(e)
                }
            }
        }
    }

    pub fn translate_batch(&self, texts: &[&str], from: Language, to: Language) -> Vec<Result<String>> {
        texts.iter().map(|t| self.translate(t, from, to)).collect()
    }

    pub fn update_settings(&self, settings: TranslationSettings) {
        *self.settings.write() = settings;
    }

    pub fn supported_pairs(&self) -> Vec<(Language, Language)> {
        let mut pairs = self.primary.supported_pairs();
        if let Some(fallback) = &self.fallback {
            for pair in fallback.supported_pairs() {
                if !pairs.contains(&pair) {
                    pairs.push(pair);
                }
            }
        }
        pairs
    }

    pub fn is_ready(&self) -> bool {
        self.primary.is_ready() || self.fallback.as_ref().map(|f| f.is_ready()).unwrap_or(false)
    }

    pub fn shutdown(&self) {
        self.primary.shutdown();
        if let Some(fallback) = &self.fallback {
            fallback.shutdown();
        }
    }
}

pub use cache::TranslationCache;