#!/usr/bin/env python3
"""
Script para descargar modelos de traducción argos-translate
Se ejecuta automáticamente durante build.rs o manualmente
"""

import os
import sys
import urllib.request
import hashlib
from pathlib import Path
from typing import List, Tuple

# Modelos a descargar: (from_lang, to_lang, filename, url, sha256)
MODELS: List[Tuple[str, str, str, str, str]] = [
    ("es", "en", "translate-es_en-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-es_en-1_1.argosmodel",
     ""),
    ("en", "es", "translate-en_es-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-en_es-1_1.argosmodel",
     ""),
    ("es", "fr", "translate-es_fr-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-es_fr-1_1.argosmodel",
     ""),
    ("fr", "es", "translate-fr_es-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-fr_es-1_1.argosmodel",
     ""),
    ("es", "de", "translate-es_de-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-es_de-1_1.argosmodel",
     ""),
    ("de", "es", "translate-de_es-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-de_es-1_1.argosmodel",
     ""),
    ("es", "it", "translate-es_it-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-es_it-1_1.argosmodel",
     ""),
    ("it", "es", "translate-it_es-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-it_es-1_1.argosmodel",
     ""),
    ("es", "pt", "translate-es_pt-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-es_pt-1_1.argosmodel",
     ""),
    ("pt", "es", "translate-pt_es-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-pt_es-1_1.argosmodel",
     ""),
    ("en", "fr", "translate-en_fr-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-en_fr-1_1.argosmodel",
     ""),
    ("fr", "en", "translate-fr_en-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-fr_en-1_1.argosmodel",
     ""),
    ("en", "de", "translate-en_de-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-en_de-1_1.argosmodel",
     ""),
    ("de", "en", "translate-de_en-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-de_en-1_1.argosmodel",
     ""),
    ("en", "zh", "translate-en_zh-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-en_zh-1_1.argosmodel",
     ""),
    ("zh", "en", "translate-zh_en-1_1.argosmodel",
     "https://www.argosopentech.com/argospm/translate-zh_en-1_1.argosmodel",
     ""),
]

# Modelos OCR sherpa-onnx
OCR_MODELS = [
    ("ppocr_v4_det.onnx",
     "https://github.com/k2-fsa/sherpa-onnx/releases/download/ocr-models/ppocr_v4_det.onnx"),
    ("ppocr_v4_rec.onnx",
     "https://github.com/k2-fsa/sherpa-onnx/releases/download/ocr-models/ppocr_v4_rec.onnx"),
    ("ppocr_keys_v1.txt",
     "https://github.com/k2-fsa/sherpa-onnx/releases/download/ocr-models/ppocr_keys_v1.txt"),
]

def download_file(url: str, dest: Path, expected_sha256: str = "") -> bool:
    """Descargar archivo con reintentos"""
    max_retries = 3
    for attempt in range(max_retries):
        try:
            print(f"Descargando {dest.name} (intento {attempt + 1}/{max_retries})...")
            urllib.request.urlretrieve(url, dest)

            if expected_sha256:
                sha256 = hashlib.sha256(dest.read_bytes()).hexdigest()
                if sha256 != expected_sha256:
                    print(f"  ❌ Hash mismatch: {sha256} != {expected_sha256}")
                    dest.unlink()
                    continue

            print(f"  ✅ {dest.name}")
            return True
        except Exception as e:
            print(f"  ❌ Error: {e}")
            if attempt < max_retries - 1:
                import time
                time.sleep(2)

    return False

def main():
    # Directorio del proyecto
    project_root = Path(__file__).parent.parent
    translation_dir = project_root / "assets" / "models" / "translation"
    ocr_dir = project_root / "assets" / "models" / "ocr"

    translation_dir.mkdir(parents=True, exist_ok=True)
    ocr_dir.mkdir(parents=True, exist_ok=True)

    print("=" * 60)
    print("DESCARGANDO MODELOS DE TRADUCCIÓN")
    print("=" * 60)

    success_count = 0
    for from_lang, to_lang, filename, url, sha256 in MODELS:
        dest = translation_dir / filename
        if dest.exists():
            print(f"⏭️  {filename} ya existe, saltando")
            success_count += 1
            continue

        if download_file(url, dest, sha256):
            success_count += 1

    print(f"\nModelos de traducción: {success_count}/{len(MODELS)}")

    print("\n" + "=" * 60)
    print("DESCARGANDO MODELOS OCR")
    print("=" * 60)

    ocr_success = 0
    for filename, url in OCR_MODELS:
        dest = ocr_dir / filename
        if dest.exists():
            print(f"⏭️  {filename} ya existe, saltando")
            ocr_success += 1
            continue

        if download_file(url, dest):
            ocr_success += 1

    print(f"\nModelos OCR: {ocr_success}/{len(OCR_MODELS)}")

    print("\n" + "=" * 60)
    if success_count == len(MODELS) and ocr_success == len(OCR_MODELS):
        print("✅ TODOS LOS MODELOS DESCARGADOS CORRECTAMENTE")
        sys.exit(0)
    else:
        print("⚠️  ALGUNOS MODELOS FALLARON - Revisar logs")
        sys.exit(1)

if __name__ == "__main__":
    main()