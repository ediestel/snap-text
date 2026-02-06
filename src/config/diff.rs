//! Configuration diff detection for hot-reload notifications.

use super::AppConfig;

/// Represents a detected change in configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct ConfigDiff {
    pub field: String,
    pub old_value: String,
    pub new_value: String,
}

impl ConfigDiff {
    pub fn new(field: impl Into<String>, old_value: impl Into<String>, new_value: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            old_value: old_value.into(),
            new_value: new_value.into(),
        }
    }

    pub fn description(&self) -> String {
        format!("{}: {} → {}", self.field, self.old_value, self.new_value)
    }
}

impl AppConfig {
    /// Compare this config with another and return a list of changes.
    pub fn diff(&self, other: &AppConfig) -> Vec<ConfigDiff> {
        let mut diffs = Vec::new();

        if self.hotkey != other.hotkey {
            diffs.push(ConfigDiff::new("hotkey", &self.hotkey, &other.hotkey));
        }

        if self.save_dir != other.save_dir {
            diffs.push(ConfigDiff::new(
                "save_dir",
                self.save_dir.display().to_string(),
                other.save_dir.display().to_string(),
            ));
        }

        if self.ocr_language != other.ocr_language {
            diffs.push(ConfigDiff::new("ocr_language", &self.ocr_language, &other.ocr_language));
        }

        if self.show_notifications != other.show_notifications {
            diffs.push(ConfigDiff::new(
                "show_notifications",
                self.show_notifications.to_string(),
                other.show_notifications.to_string(),
            ));
        }

        if self.copy_text_on_capture != other.copy_text_on_capture {
            diffs.push(ConfigDiff::new(
                "copy_text_on_capture",
                self.copy_text_on_capture.to_string(),
                other.copy_text_on_capture.to_string(),
            ));
        }

        if self.image_format != other.image_format {
            diffs.push(ConfigDiff::new("image_format", &self.image_format, &other.image_format));
        }

        if self.ocr_cache_size != other.ocr_cache_size {
            diffs.push(ConfigDiff::new(
                "ocr_cache_size",
                self.ocr_cache_size.to_string(),
                other.ocr_cache_size.to_string(),
            ));
        }

        if self.storage_backend != other.storage_backend {
            diffs.push(ConfigDiff::new(
                "storage_backend",
                &self.storage_backend,
                &other.storage_backend,
            ));
        }

        if self.db_path != other.db_path {
            diffs.push(ConfigDiff::new(
                "db_path",
                self.db_path.display().to_string(),
                other.db_path.display().to_string(),
            ));
        }

        diffs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_diff() {
        let config1 = AppConfig::default();
        let config2 = AppConfig::default();

        let diffs = config1.diff(&config2);
        assert!(diffs.is_empty());
    }

    #[test]
    fn test_hotkey_diff() {
        let mut config1 = AppConfig::default();
        let mut config2 = AppConfig::default();

        config1.hotkey = "CmdOrCtrl+Shift+2".into();
        config2.hotkey = "CmdOrCtrl+Shift+3".into();

        let diffs = config1.diff(&config2);
        assert_eq!(diffs.len(), 1);
        assert_eq!(diffs[0].field, "hotkey");
        assert_eq!(diffs[0].old_value, "CmdOrCtrl+Shift+2");
        assert_eq!(diffs[0].new_value, "CmdOrCtrl+Shift+3");
    }

    #[test]
    fn test_multiple_diffs() {
        let mut config1 = AppConfig::default();
        let mut config2 = AppConfig::default();

        config1.hotkey = "CmdOrCtrl+Shift+2".into();
        config2.hotkey = "CmdOrCtrl+Shift+3".into();

        config1.ocr_cache_size = 100;
        config2.ocr_cache_size = 200;

        config1.show_notifications = true;
        config2.show_notifications = false;

        let diffs = config1.diff(&config2);
        assert_eq!(diffs.len(), 3);
    }
}
