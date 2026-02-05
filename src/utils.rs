use std::path::PathBuf;

use crate::config::AppConfig;

/// Ensure the screenshots directory exists and return the path.
pub fn ensure_save_dir(config: &AppConfig) -> anyhow::Result<PathBuf> {
    let dir = &config.save_dir;
    if !dir.exists() {
        std::fs::create_dir_all(dir)?;
        tracing::info!("Created save directory: {}", dir.display());
    }
    Ok(dir.clone())
}

/// Generate a timestamped filename for a screenshot.
pub fn generate_filename(prefix: &str, extension: &str) -> String {
    let now = chrono::Local::now();
    format!(
        "{}_{}.{}",
        prefix,
        now.format("%Y-%m-%d_%H-%M-%S"),
        extension
    )
}

/// Save a screenshot image and its OCR text to disk.
///
/// Creates `{basename}.png` and `{basename}.txt` in the save directory.
/// Returns the path to the saved image.
pub fn save_snapshot(
    image: &image::RgbaImage,
    text: &str,
    config: &AppConfig,
) -> anyhow::Result<PathBuf> {
    let dir = ensure_save_dir(config)?;
    let basename = generate_filename("snaptext", "");
    // Remove trailing dot from basename (generate_filename adds ".{ext}")
    let basename = basename.trim_end_matches('.');

    let image_path = dir.join(format!("{}.png", basename));
    let text_path = dir.join(format!("{}.txt", basename));

    image.save(&image_path)?;
    std::fs::write(&text_path, text)?;

    tracing::info!(
        "Saved snapshot: {} + {} ({} chars)",
        image_path.display(),
        text_path.display(),
        text.len()
    );

    Ok(image_path)
}

/// Show a macOS notification.
pub fn show_notification(title: &str, body: &str) {
    match notify_rust::Notification::new()
        .summary(title)
        .body(body)
        .show()
    {
        Ok(_) => {}
        Err(e) => tracing::warn!("Failed to show notification: {}", e),
    }
}
