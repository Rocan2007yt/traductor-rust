//! Rutas de modelos generadas automáticamente por build.rs
//! NO EDITAR MANUALMENTE

pub const TRANSLATION_MODELS_DIR: &str = "D:\\MIS APPS\\Traductor-rust\\assets/models\\translation";
pub const OCR_MODELS_DIR: &str = "D:\\MIS APPS\\Traductor-rust\\assets/models\\ocr";

/// Modelos de traducción disponibles
pub const AVAILABLE_TRANSLATION_MODELS: &[(&str, &str, &str)] = &[
    ("es", "en", "translate-es_en-1_1.argosmodel"),
    ("en", "es", "translate-en_es-1_1.argosmodel"),
    ("es", "fr", "translate-es_fr-1_1.argosmodel"),
    ("fr", "es", "translate-fr_es-1_1.argosmodel"),
    ("es", "de", "translate-es_de-1_1.argosmodel"),
    ("de", "es", "translate-de_es-1_1.argosmodel"),
    ("es", "it", "translate-es_it-1_1.argosmodel"),
    ("it", "es", "translate-it_es-1_1.argosmodel"),
    ("es", "pt", "translate-es_pt-1_1.argosmodel"),
    ("pt", "es", "translate-pt_es-1_1.argosmodel"),
    ("en", "fr", "translate-en_fr-1_1.argosmodel"),
    ("fr", "en", "translate-fr_en-1_1.argosmodel"),
    ("en", "de", "translate-en_de-1_1.argosmodel"),
    ("de", "en", "translate-de_en-1_1.argosmodel"),
    ("en", "zh", "translate-en_zh-1_1.argosmodel"),
    ("zh", "en", "translate-zh_en-1_1.argosmodel"),
];

/// Modelos OCR disponibles
pub const AVAILABLE_OCR_MODELS: &[(&str, &str)] = &[
    ("ppocr_v4_det.onnx", ""),
    ("ppocr_v4_rec.onnx", ""),
    ("ppocr_keys_v1.txt", ""),
];
