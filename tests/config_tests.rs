use snaptext::config::AppConfig;
use std::path::PathBuf;

#[test]
fn test_default_config_values() {
    let config = AppConfig::default();
    assert_eq!(config.hotkey, "CmdOrCtrl+Shift+2");
    assert_eq!(config.ocr_language, "en-US");
    assert!(config.copy_text_on_capture);
    assert_eq!(config.image_format, "png");
}

#[test]
fn test_config_save_dir_is_absolute() {
    let config = AppConfig::default();
    // Default save_dir should be under home directory
    assert!(config.save_dir.is_absolute() || config.save_dir.starts_with("~"));
}

#[test]
fn test_config_deserialization_with_defaults() {
    let toml_str = r#"
        hotkey = "CmdOrCtrl+Shift+5"
    "#;
    let config: AppConfig = toml::from_str(toml_str).unwrap();
    assert_eq!(config.hotkey, "CmdOrCtrl+Shift+5");
    // Other fields should get their defaults
    assert_eq!(config.ocr_language, "en-US");
    assert!(config.copy_text_on_capture);
}

#[test]
fn test_config_full_deserialization() {
    let toml_str = r#"
        hotkey = "Ctrl+Shift+S"
        save_dir = "/tmp/snaptext_test"
        ocr_language = "de-DE"
        show_notifications = true
        copy_text_on_capture = false
        image_format = "jpg"
    "#;
    let config: AppConfig = toml::from_str(toml_str).unwrap();
    assert_eq!(config.hotkey, "Ctrl+Shift+S");
    assert_eq!(config.save_dir, PathBuf::from("/tmp/snaptext_test"));
    assert_eq!(config.ocr_language, "de-DE");
    assert!(config.show_notifications);
    assert!(!config.copy_text_on_capture);
    assert_eq!(config.image_format, "jpg");
}

#[test]
fn test_config_serialization_roundtrip() {
    let config = AppConfig::default();
    let serialized = toml::to_string_pretty(&config).unwrap();
    let deserialized: AppConfig = toml::from_str(&serialized).unwrap();
    assert_eq!(config.hotkey, deserialized.hotkey);
    assert_eq!(config.ocr_language, deserialized.ocr_language);
    assert_eq!(config.copy_text_on_capture, deserialized.copy_text_on_capture);
    assert_eq!(config.image_format, deserialized.image_format);
}

#[test]
fn test_config_empty_toml_uses_all_defaults() {
    let config: AppConfig = toml::from_str("").unwrap();
    let default = AppConfig::default();
    assert_eq!(config.hotkey, default.hotkey);
    assert_eq!(config.ocr_language, default.ocr_language);
}
