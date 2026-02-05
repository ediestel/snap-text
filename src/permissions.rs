use crate::SnapTextError;

/// Check if screen recording permission is granted.
/// On macOS, this attempts a test capture to verify permissions.
#[cfg(target_os = "macos")]
pub fn check_screen_recording_permission() -> crate::Result<bool> {
    use xcap::Monitor;

    match Monitor::all() {
        Ok(monitors) if !monitors.is_empty() => {
            // Try capturing to test actual permission
            match monitors[0].capture_image() {
                Ok(_) => {
                    tracing::info!("Screen recording permission: granted");
                    Ok(true)
                }
                Err(_) => {
                    tracing::warn!("Screen recording permission: denied");
                    Ok(false)
                }
            }
        }
        Ok(_) => {
            tracing::warn!("No monitors detected");
            Ok(false)
        }
        Err(e) => {
            tracing::error!("Screen recording permission denied: {}", e);
            Ok(false)
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn check_screen_recording_permission() -> crate::Result<bool> {
    Ok(true)
}

/// Display helpful message for requesting screen recording permission.
pub fn print_permission_help() {
    eprintln!("\nScreen Recording Permission Required\n");
    eprintln!("SnapText needs permission to capture your screen.");
    eprintln!("\nTo grant permission:");
    eprintln!("  1. Open System Settings (or System Preferences)");
    eprintln!("  2. Go to Privacy & Security > Screen Recording");
    eprintln!("  3. Enable permission for Terminal (or your terminal app)");
    eprintln!("  4. Restart this application\n");
    eprintln!("Note: You may need to restart your terminal after granting permission.\n");
}

/// Check screen recording permission and return error if denied.
pub fn ensure_screen_recording_permission() -> crate::Result<()> {
    if !check_screen_recording_permission()? {
        return Err(SnapTextError::Permission(
            "Screen recording permission denied. \
             Please grant access in System Settings > Privacy & Security > Screen Recording, \
             then restart SnapText."
                .into(),
        ));
    }
    Ok(())
}
