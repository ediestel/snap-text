use global_hotkey::GlobalHotKeyEvent;
use image::DynamicImage;
use snaptext::app::commands::{CopyImageCommand, CopyTextCommand, SaveSnapshotCommand};
use snaptext::app::event_bus::LoggingListener;
use snaptext::app::state::AppContext;
use snaptext::app::state_machine::AppEvent;
use snaptext::capture::{ScreenCapturer, XcapCapturer};
use snaptext::clipboard::ClipboardManager;
use snaptext::config::AppConfig;
use snaptext::domain::capture::CaptureTarget;
use snaptext::domain::snapshot::Snapshot;
use snaptext::gui::{OverlayAction, OverlayWindow};
use snaptext::hotkey::HotkeyManager;
use snaptext::ocr::OcrOrchestrator;
use snaptext::tray::{TrayAction, TrayManager};
use snaptext::{permissions, utils};

/// Main entry point — runs the macOS event loop on the main thread
/// so the tray icon renders properly.
fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tracing::info!("SnapText v{} starting", snaptext::VERSION);

    // Check screen recording permission
    if !permissions::check_screen_recording_permission()? {
        permissions::print_permission_help();
        std::process::exit(1);
    }

    // Load config and create application context
    let config = AppConfig::load()?;
    tracing::info!("Config loaded, hotkey: {}", config.hotkey);

    let mut ctx = AppContext::new(config.clone());

    // Subscribe a debug logging listener
    ctx.event_bus()
        .subscribe(Box::new(LoggingListener));

    // Ensure save directory exists
    let _save_dir = utils::ensure_save_dir(&config)?;

    // Initialize OCR orchestrator
    let ocr = OcrOrchestrator::new(&config.ocr_language);

    // Register global hotkey
    let hotkey_manager = HotkeyManager::new(&config.hotkey)?;
    let hotkey_id = hotkey_manager.hotkey_id();

    // Set up capturer
    let capturer = XcapCapturer;

    // Create menu bar tray icon (must be on main thread for macOS)
    let tray = TrayManager::new()?;

    println!("\nSnapText is running!");
    println!("  Press {} to capture screenshot + OCR", config.hotkey);
    println!("  Click the menu bar icon for options");
    println!("  Press Ctrl+C to exit\n");

    // Track active overlay action receiver
    let mut overlay_rx: Option<std::sync::mpsc::Receiver<OverlayAction>> = None;

    // Set up Ctrl+C handler
    let running = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let r = running.clone();
    ctrlc::handler(move || {
        r.store(false, std::sync::atomic::Ordering::SeqCst);
    });

    // Main event loop on the main thread (required for macOS tray icon)
    let hotkey_receiver = GlobalHotKeyEvent::receiver();

    while running.load(std::sync::atomic::Ordering::SeqCst) {
        // Process hotkey events (non-blocking)
        if let Ok(event) = hotkey_receiver.try_recv() {
            if event.id() == hotkey_id {
                tracing::info!("Hotkey pressed, capturing...");
                do_capture(
                    &capturer,
                    &ocr,
                    &mut ctx,
                    &mut overlay_rx,
                );
            }
        }

        // Process tray menu actions
        if let Some(tray_action) = tray.poll_action() {
            match tray_action {
                TrayAction::Capture => {
                    tracing::info!("Capture from tray menu");
                    do_capture(
                        &capturer,
                        &ocr,
                        &mut ctx,
                        &mut overlay_rx,
                    );
                }
                TrayAction::Quit => {
                    println!("\nQuitting SnapText...");
                    tracing::info!("Quit from tray menu");
                    break;
                }
            }
        }

        // Process overlay actions (non-blocking)
        if let Some(ref rx_overlay) = overlay_rx {
            match rx_overlay.try_recv() {
                Ok(action) => {
                    handle_overlay_action(&action, &mut ctx);
                    if matches!(action, OverlayAction::Close) {
                        let _ = ctx.transition(AppEvent::OverlayClosed);
                        overlay_rx = None;
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    let _ = ctx.transition(AppEvent::OverlayClosed);
                    overlay_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }

        // Sleep briefly to avoid busy-spinning (16ms ~ 60fps)
        std::thread::sleep(std::time::Duration::from_millis(16));
    }

    drop(hotkey_manager);
    tracing::info!("SnapText shutdown complete");
    Ok(())
}

/// Capture screenshot, run OCR, and open overlay.
fn do_capture(
    capturer: &XcapCapturer,
    ocr: &OcrOrchestrator,
    ctx: &mut AppContext,
    overlay_rx: &mut Option<std::sync::mpsc::Receiver<OverlayAction>>,
) {
    // Transition: -> Capturing
    if let Err(e) = ctx.transition(AppEvent::CaptureRequested {
        target: CaptureTarget::FullScreen,
    }) {
        tracing::warn!("State transition failed: {}", e);
    }

    match handle_capture(capturer, ocr) {
        Ok((img, text, confidence)) => {
            tracing::info!(
                "Captured {}x{}, OCR: {} chars",
                img.width(),
                img.height(),
                text.len()
            );

            // Create domain snapshot
            let snapshot = Snapshot::new(img.clone(), text.clone(), confidence);

            // Auto-copy text to clipboard
            if ctx.config().copy_text_on_capture && !text.is_empty() {
                if let Ok(mut clipboard) = ClipboardManager::new() {
                    let _ = clipboard.copy_text(&text);
                }
            }

            // Show notification
            if ctx.config().show_notifications {
                let preview = snapshot.text_preview(50);
                utils::show_notification("SnapText Captured", &preview);
            }

            // Transition: Capturing -> DisplayingResult
            if let Err(e) = ctx.capture_completed(snapshot) {
                tracing::error!("Failed to transition after capture: {}", e);
            }

            // Spawn overlay window
            let rx = OverlayWindow::spawn(img, text);
            *overlay_rx = Some(rx);
        }
        Err(e) => {
            eprintln!("Capture failed: {}", e);
            tracing::error!("Capture failed: {}", e);
            let _ = ctx.transition(AppEvent::ErrorOccurred {
                error: e.to_string(),
            });
        }
    }
}

/// Capture full screen and run OCR. Returns (image, text, confidence).
fn handle_capture(
    capturer: &impl ScreenCapturer,
    ocr: &OcrOrchestrator,
) -> anyhow::Result<(image::RgbaImage, String, f64)> {
    let img = capturer.capture_full_screen()?;
    tracing::info!("Captured {}x{} image", img.width(), img.height());

    let dynamic_img = DynamicImage::ImageRgba8(img.clone());
    let (text, confidence) = match ocr.recognize(&dynamic_img) {
        Ok(result) => {
            tracing::info!(
                "OCR complete: {} chars, confidence: {:.2}",
                result.text.len(),
                result.confidence
            );
            (result.text, result.confidence)
        }
        Err(e) => {
            tracing::warn!("OCR failed: {}, continuing without text", e);
            (String::new(), 0.0)
        }
    };

    Ok((img, text, confidence))
}

/// Handle an action from the overlay window using commands.
fn handle_overlay_action(action: &OverlayAction, ctx: &mut AppContext) {
    // Get snapshot data from current state
    let (img, text) = match ctx.current_snapshot() {
        Some(snap) => (snap.image.clone(), snap.text.clone()),
        None => return,
    };

    match action {
        OverlayAction::CopyText => {
            let cmd = Box::new(CopyTextCommand::new(text));
            if let Err(e) = ctx.execute_command(cmd) {
                tracing::error!("Failed to copy text: {}", e);
            }
        }
        OverlayAction::CopyImage => {
            let cmd = Box::new(CopyImageCommand::new(img));
            if let Err(e) = ctx.execute_command(cmd) {
                tracing::error!("Failed to copy image: {}", e);
            }
        }
        OverlayAction::SaveBoth => {
            let cmd = Box::new(SaveSnapshotCommand::new(img, text));
            if let Err(e) = ctx.execute_command(cmd) {
                tracing::error!("Failed to save snapshot: {}", e);
            }
        }
        OverlayAction::Close => {
            tracing::info!("Overlay closed");
        }
    }
}

/// Set up Ctrl+C handler. Returns a closure-compatible handler.
mod ctrlc {
    pub fn handler(f: impl FnOnce() + Send + 'static) {
        let f = std::sync::Mutex::new(Some(f));
        ::ctrlc::set_handler(move || {
            if let Some(f) = f.lock().ok().and_then(|mut g| g.take()) {
                f();
            }
        })
        .ok();
    }
}
