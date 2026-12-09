//! Backend de traducción usando OPUS-MT + ONNX Runtime

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{anyhow, Context, Result};
use ort::session::{Session, SessionBuilder};
use ort::GraphOptimizationLevel;
use tokenizers::Tokenizer;
use tracing::{debug, info, warn};

use crate::lang::Language;
use crate::settings::ModelManager;
use crate::translation::{TranslationBackend, TranslationSettings};

/// Backend OPUS-MT ONNX
pub struct OpusOnnxBackend {
    model_manager: Arc<ModelManager>,
    settings: TranslationSettings,
    sessions: parking_lot::RwLock<std::collections::HashMap<String, OpusSession>>,
    tokenizers: parking_lot::RwLock<std::collections::HashMap<String, Arc<Tokenizer>>>,
}

struct OpusSession {
    session: Session,
    input_names: Vec<String>,
    output_names: Vec<String>,
}

impl OpusOnnxBackend {
    pub fn new(model_manager: Arc<ModelManager>, settings: TranslationSettings) -> Self {
        Self {
            model_manager,
            settings,
            sessions: parking_lot::RwLock::new(std::collections::HashMap::new()),
            tokenizers: parking_lot::RwLock::new(std::collections::HashMap::new()),
        }
    }

    fn get_session(&self, from: Language, to: Language) -> Result<OpusSession> {
        let key = format!("{}-{}", from.code(), to.code());

        {
            let sessions = self.sessions.read();
            if let Some(session) = sessions.get(&key) {
                return Ok(OpusSession {
                    session: session.session.clone(),
                    input_names: session.input_names.clone(),
                    output_names: session.output_names.clone(),
                });
            }
        }

        let model_filename = format!("opus-mt-{}-{}.onnx", from.code(), to.code());
        let model_path = self.model_manager.get_translation_model_path(&model_filename)
            .ok_or_else(|| anyhow!("Modelo OPUS-MT no encontrado: {}", model_filename))?;

        let tokenizer_filename = format!("opus-mt-{}-{}-tokenizer.json", from.code(), to.code());
        let tokenizer_path = self.model_manager.get_translation_model_path(&tokenizer_filename)
            .ok_or_else(|| anyhow!("Tokenizer OPUS-MT no encontrado: {}", tokenizer_filename))?;

        let session = SessionBuilder::new()?
            .with_optimization_level(GraphOptimizationLevel::Level3)?
            .with_intra_threads(self.settings.num_threads as i32)?
            .commit_from_file(model_path)?;

        let input_names = session.inputs.iter().map(|i| i.name.clone()).collect();
        let output_names = session.outputs.iter().map(|o| o.name.clone()).collect();

        let opus_session = OpusSession {
            session,
            input_names,
            output_names,
        };

        let tokenizer = Tokenizer::from_file(tokenizer_path)
            .map_err(|e| anyhow!("Error cargando tokenizer: {}", e))?;
        let tokenizer = Arc::new(tokenizer);

        self.sessions.write().insert(key.clone(), OpusSession {
            session: opus_session.session.clone(),
            input_names: opus_session.input_names.clone(),
            output_names: opus_session.output_names.clone(),
        });
        self.tokenizers.write().insert(key, tokenizer);

        info!("Sesión OPUS-MT cargada para {} -> {}", from.code(), to.code());
        Ok(opus_session)
    }

    fn tokenize(&self, tokenizer: &Tokenizer, text: &str) -> Result<Vec<i64>> {
        let encoding = tokenizer.encode(text, true)
            .map_err(|e| anyhow!("Error tokenizando: {}", e))?;
        Ok(encoding.get_ids().iter().map(|&id| id as i64).collect())
    }

    fn detokenize(&self, tokenizer: &Tokenizer, tokens: &[i64]) -> Result<String> {
        let ids: Vec<u32> = tokens.iter().map(|&t| t as u32).collect();
        let decoded = tokenizer.decode(&ids, false)
            .map_err(|e| anyhow!("Error decodificando: {}", e))?;
        Ok(decoded)
    }
}

impl crate::translation::TranslationBackend for OpusOnnxBackend {
    fn name(&self) -> &'static str {
        "OPUS-MT (ONNX)"
    }

    fn is_ready(&self) -> bool {
        self.model_manager.translation_models()
            .iter()
            .any(|m| m.filename.starts_with("opus-mt-"))
    }

    fn supported_pairs(&self) -> Vec<(Language, Language)> {
        self.model_manager.translation_models()
            .iter()
            .filter_map(|m| {
                if m.filename.starts_with("opus-mt-") {
                    let name = m.filename.strip_suffix(".onnx")?;
                    let parts: Vec<&str> = name.split('-').collect();
                    if parts.len() == 4 {
                        Some((Language::from_code(parts[2]), Language::from_code(parts[3])))
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
            .collect()
    }

    fn translate(&self, text: &str, from: Language, to: Language) -> Result<String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }

        let session = self.get_session(from, to)?;
        let tokenizers = self.tokenizers.read();
        let tokenizer = tokenizers.get(&format!("{}-{}", from.code(), to.code()))
            .ok_or_else(|| anyhow!("Tokenizer no encontrado"))?;

        let input_ids = self.tokenize(tokenizer, text)?;
        let input_len = input_ids.len();

        let input_tensor = ort::value::Tensor::from_array((vec![1, input_len], input_ids))?;

        let outputs = session.session.run(ort::inputs![
            &session.input_names[0] => input_tensor
        ])?;

        let output_tensor = outputs[0].try_extract_tensor::<i64>()?;
        let output_data = output_tensor.view().as_slice().unwrap();

        let output_ids: Vec<i64> = output_data[..output_data.len() / output_tensor.shape()[0]].to_vec();
        let translated = self.detokenize(tokenizer, &output_ids)?;

        debug!("OPUS-MT: {} -> {}: {} chars -> {} chars", from.code(), to.code(), text.len(), translated.len());

        Ok(translated)
    }

    fn shutdown(&self) {
        self.sessions.write().clear();
        self.tokenizers.write().clear();
        info!("OPUS-MT backend apagado");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_opus_backend_creation() {
        let model_manager = Arc::new(crate::settings::ModelManager::new(
            "assets/models/translation".into(),
            "assets/models/ocr".into(),
        ));
        let settings = TranslationSettings::default();
        let backend = OpusOnnxBackend::new(model_manager, settings);
        assert_eq!(backend.name(), "OPUS-MT (ONNX)");
    }
}