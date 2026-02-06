use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::{DEFAULT_HOTKEY, DEFAULT_SAVE_DIR};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_hotkey")]
    pub hotkey: String,

    #[serde(default = "default_save_dir")]
    pub save_dir: PathBuf,

    #[serde(default = "default_ocr_language")]
    pub ocr_language: String,

    #[serde(default)]
    pub show_notifications: bool,

    #[serde(default = "default_true")]
    pub copy_text_on_capture: bool,

    #[serde(default = "default_image_format")]
    pub image_format: String,

    #[serde(default = "default_ocr_cache_size")]
    pub ocr_cache_size: usize,

    #[serde(default = "default_storage_backend")]
    pub storage_backend: String,

    #[serde(default = "default_db_path")]
    pub db_path: PathBuf,
}

fn default_hotkey() -> String {
    DEFAULT_HOTKEY.to_string()
}

fn default_save_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("~"))
        .join(DEFAULT_SAVE_DIR)
}

fn default_ocr_language() -> String {
    "en-US".to_string()
}

fn default_true() -> bool {
    true
}

fn default_image_format() -> String {
    "png".to_string()
}

fn default_ocr_cache_size() -> usize {
    100
}

fn default_storage_backend() -> String {
    "memory".to_string()
}

fn default_db_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("~/.config"))
        .join("snaptext")
        .join("snapshots.db")
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            hotkey: default_hotkey(),
            save_dir: default_save_dir(),
            ocr_language: default_ocr_language(),
            show_notifications: true,
            copy_text_on_capture: true,
            image_format: default_image_format(),
            ocr_cache_size: default_ocr_cache_size(),
            storage_backend: default_storage_backend(),
            db_path: default_db_path(),
        }
    }
}

impl AppConfig {
    pub fn load() -> anyhow::Result<Self> {
        let config_path = Self::config_path();

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let config: AppConfig = toml::from_str(&content)?;
            Ok(config)
        } else {
            let config = AppConfig::default();
            config.save()?;
            Ok(config)
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let config_path = Self::config_path();
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        std::fs::write(&config_path, content)?;
        Ok(())
    }

    pub(crate) fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("~/.config"))
            .join("snaptext")
            .join("config.toml")
    }
}
