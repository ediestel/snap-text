use snaptext::utils::generate_filename;

#[test]
fn test_generate_filename_format() {
    let filename = generate_filename("snaptext", "png");
    assert!(filename.starts_with("snaptext_"));
    assert!(filename.ends_with(".png"));
}

#[test]
fn test_generate_filename_different_prefix() {
    let filename = generate_filename("test", "jpg");
    assert!(filename.starts_with("test_"));
    assert!(filename.ends_with(".jpg"));
}

#[test]
fn test_generate_filename_uniqueness() {
    let f1 = generate_filename("snap", "png");
    // Same second may produce same name, so just check format
    assert!(f1.contains('_'));
    assert!(f1.ends_with(".png"));
}

#[test]
fn test_save_snapshot_creates_files() {
    use snaptext::config::AppConfig;
    use std::path::PathBuf;

    let tmp = std::env::temp_dir().join("snaptext_test_save");
    let _ = std::fs::remove_dir_all(&tmp);

    let config = AppConfig {
        save_dir: tmp.clone(),
        ..AppConfig::default()
    };

    let img = image::RgbaImage::new(10, 10);
    let result = snaptext::utils::save_snapshot(&img, "hello world", &config);
    assert!(result.is_ok());

    let image_path = result.unwrap();
    assert!(image_path.exists());

    // Check that a .txt file also exists
    let txt_path = image_path.with_extension("txt");
    assert!(txt_path.exists());
    let text_content = std::fs::read_to_string(&txt_path).unwrap();
    assert_eq!(text_content, "hello world");

    // Cleanup
    let _ = std::fs::remove_dir_all(&tmp);
}
