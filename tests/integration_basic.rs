use snaptext::config::AppConfig;
use snaptext::utils;

#[test]
fn test_config_loading() {
    let config = AppConfig::default();
    assert!(!config.hotkey.is_empty());
    assert_eq!(config.image_format, "png");
}

#[test]
fn test_filename_generation() {
    let filename = utils::generate_filename("test", "png");
    assert!(filename.starts_with("test_"));
    assert!(filename.ends_with(".png"));
}

#[test]
fn test_save_directory_creation() {
    let temp_dir = std::env::temp_dir().join("snaptext_test");
    let mut config = AppConfig::default();
    config.save_dir = temp_dir.clone();

    let result = utils::ensure_save_dir(&config);
    assert!(result.is_ok());
    assert!(temp_dir.exists());

    let _ = std::fs::remove_dir_all(&temp_dir);
}
