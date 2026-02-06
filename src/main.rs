use std::sync::{Arc, Mutex};
use std::time::Instant;

use chrono::Local;
use global_hotkey::GlobalHotKeyEvent;
use image::DynamicImage;
use snaptext::app::commands::{CopyImageCommand, CopyTextCommand, SaveSnapshotCommand};
use snaptext::app::event_bus::LoggingListener;
use snaptext::app::state::AppContext;
use snaptext::app::state_machine::AppEvent;
use snaptext::capture::{ScreenCapturer, XcapCapturer};
use snaptext::clipboard::ClipboardManager;
use snaptext::config::{AppConfig, ConfigWatcher};
use snaptext::domain::capture::CaptureTarget;
use snaptext::domain::snapshot::Snapshot;
use snaptext::gui::{EguiOverlay, OverlayAction, OverlayView, RegionSelector, SelectionResult};
use snaptext::hotkey::HotkeyManager;
use snaptext::ocr::cache::CachingOcrEngine;
use snaptext::ocr::{OcrEngine, OcrOrchestrator};
use snaptext::persistence::{InMemorySnapshotRepository, SnapshotRepository, SqliteSnapshotRepository};
use snaptext::telemetry::{LocalTelemetry, TelemetryEvent, TelemetryEventListener, TelemetryModule};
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

    // Parse CLI arguments
    let args: Vec<String> = std::env::args().collect();
    let enable_telemetry = args.contains(&"--telemetry".to_string());
    let show_report = args.contains(&"--telemetry-report".to_string());
    let test_capture = args.contains(&"--test-capture".to_string());

    // Check for --ocr-file mode
    let ocr_file = args.iter()
        .position(|arg| arg == "--ocr-file")
        .and_then(|i| args.get(i + 1))
        .map(|s| s.clone());

    // Handle OCR file mode (run OCR on a specific image file)
    if let Some(file_path) = ocr_file {
        println!("\n📸 Running OCR on: {}", file_path);

        let config = AppConfig::load()?;
        let ocr: Box<dyn OcrEngine> = Box::new(OcrOrchestrator::new(&config.ocr_language));

        // Load the image
        let img = image::open(&file_path)
            .map_err(|e| anyhow::anyhow!("Failed to load image: {}", e))?;

        // Run OCR
        match ocr.recognize(&img) {
            Ok(result) => {
                println!("\n✅ OCR Complete!");
                println!("Confidence: {:.1}%", result.confidence * 100.0);
                println!("\n{}", "=".repeat(50));
                println!("📝 Extracted Text:");
                println!("{}", "=".repeat(50));
                println!("{}", result.text);
                println!("{}", "=".repeat(50));

                // Copy to clipboard
                if let Ok(mut clipboard) = ClipboardManager::new() {
                    if clipboard.copy_text(&result.text).is_ok() {
                        println!("\n📋 Copied to clipboard!");
                    }
                }

                return Ok(());
            }
            Err(e) => {
                eprintln!("❌ OCR failed: {}", e);
                std::process::exit(1);
            }
        }
    }

    // Handle test capture mode (for testing without hotkey)
    if test_capture {
        println!("\n🧪 Test Capture Mode");
        println!("The region selector will appear in 2 seconds...\n");

        // Load minimal config for testing
        let config = AppConfig::load()?;
        let repository: Arc<dyn SnapshotRepository> = Arc::new(InMemorySnapshotRepository::new());
        let mut ctx = AppContext::new(config.clone(), repository);
        let ocr: Box<dyn OcrEngine> = Box::new(OcrOrchestrator::new(&config.ocr_language));
        let capturer = XcapCapturer;
        let mut overlay: Box<dyn OverlayView> = Box::new(EguiOverlay::new());
        let mut overlay_rx = None;

        std::thread::sleep(std::time::Duration::from_secs(2));

        do_capture_with_selection(
            &capturer,
            ocr.as_ref(),
            &mut ctx,
            &mut overlay,
            &mut overlay_rx,
            None,
        );

        // Keep app alive to show results
        println!("Press Ctrl+C to exit\n");
        loop {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }

    // Handle telemetry report mode (exits early)
    if show_report {
        match LocalTelemetry::new() {
            Ok(telemetry) => match telemetry.report() {
                Ok(report) => {
                    println!("\n=== SnapText Telemetry Report ===");
                    println!("Total Events:       {}", report.total_events);
                    println!("Total Captures:     {}", report.total_captures);
                    println!("Total Errors:       {}", report.total_errors);
                    println!("Avg OCR Duration:   {:.2}ms", report.avg_ocr_duration_ms);
                    println!("Avg OCR Confidence: {:.2}%", report.avg_confidence * 100.0);
                    println!("Uptime:             {}s\n", report.uptime_seconds);
                    return Ok(());
                }
                Err(e) => {
                    eprintln!("Failed to generate telemetry report: {}", e);
                    std::process::exit(1);
                }
            },
            Err(e) => {
                eprintln!("Failed to initialize telemetry: {}", e);
                std::process::exit(1);
            }
        }
    }

    // Check screen recording permission
    if !permissions::check_screen_recording_permission()? {
        permissions::print_permission_help();
        std::process::exit(1);
    }

    // Load config and create application context
    let config = AppConfig::load()?;
    tracing::info!("Config loaded, hotkey: {}", config.hotkey);

    // Create repository based on config (factory pattern)
    let repository: Arc<dyn SnapshotRepository> = match config.storage_backend.as_str() {
        "sqlite" => {
            let db_path = config.db_path.to_str().ok_or_else(|| {
                anyhow::anyhow!("Invalid database path")
            })?;
            tracing::info!("Using SQLite storage at: {}", db_path);
            Arc::new(SqliteSnapshotRepository::new(db_path)?)
        }
        _ => {
            tracing::info!("Using in-memory storage");
            Arc::new(InMemorySnapshotRepository::new())
        }
    };

    let mut ctx = AppContext::new(config.clone(), repository);

    // Subscribe a debug logging listener
    ctx.event_bus()
        .subscribe(Box::new(LoggingListener));

    // Track app start time for uptime calculation
    let app_start_time = Instant::now();

    // Initialize telemetry if enabled
    let telemetry: Option<Arc<Mutex<Box<dyn TelemetryModule>>>> = if enable_telemetry {
        match LocalTelemetry::new() {
            Ok(mut t) => {
                // Record app started event
                let _ = t.record(TelemetryEvent::AppStarted {
                    timestamp: Local::now(),
                    version: snaptext::VERSION.to_string(),
                });
                let _ = t.flush();

                let telemetry_arc = Arc::new(Mutex::new(Box::new(t) as Box<dyn TelemetryModule>));

                // Subscribe telemetry event listener
                ctx.event_bus()
                    .subscribe(Box::new(TelemetryEventListener::new(telemetry_arc.clone())));

                tracing::info!("Telemetry enabled");
                Some(telemetry_arc)
            }
            Err(e) => {
                tracing::warn!("Failed to initialize telemetry: {}", e);
                None
            }
        }
    } else {
        None
    };

    // Ensure save directory exists
    let _save_dir = utils::ensure_save_dir(&config)?;

    // Initialize OCR orchestrator and optionally wrap with cache
    let (ocr, cache_handle): (Box<dyn OcrEngine>, Option<Arc<CachingOcrEngine>>) = {
        let base = OcrOrchestrator::new(&config.ocr_language);
        if config.ocr_cache_size > 0 {
            let cached = Arc::new(CachingOcrEngine::new(Box::new(base), config.ocr_cache_size));
            tracing::info!("OCR cache enabled with capacity: {}", config.ocr_cache_size);
            (Box::new(cached.clone()) as Box<dyn OcrEngine>, Some(cached))
        } else {
            tracing::info!("OCR cache disabled");
            (Box::new(base) as Box<dyn OcrEngine>, None)
        }
    };

    // Register global hotkey (mutable for hot-reload)
    let mut hotkey_manager = HotkeyManager::new(&config.hotkey)?;
    let mut hotkey_id = hotkey_manager.hotkey_id();

    // Set up capturer
    let capturer = XcapCapturer;

    // Create menu bar tray icon (must be on main thread for macOS)
    let tray = TrayManager::new()?;

    // Initialize config watcher for hot-reload
    let mut config_watcher = ConfigWatcher::new()?;
    tracing::info!("Config hot-reload enabled");

    println!("\nSnapText is running!");
    println!("  Press {} to capture screenshot + OCR", config.hotkey);
    println!("  Click the menu bar icon for options");
    println!("  Press Ctrl+C to exit\n");

    // Initialize overlay (trait object for flexibility)
    let mut overlay: Box<dyn OverlayView> = Box::new(EguiOverlay::new());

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
                tracing::info!("Hotkey pressed, showing region selector...");
                do_capture_with_selection(
                    &capturer,
                    ocr.as_ref(),
                    &mut ctx,
                    &mut overlay,
                    &mut overlay_rx,
                    telemetry.as_ref(),
                );
            }
        }

        // Process tray menu actions
        if let Some(tray_action) = tray.poll_action() {
            match tray_action {
                TrayAction::Capture => {
                    tracing::info!("Capture from tray menu");
                    do_capture_with_selection(
                        &capturer,
                        ocr.as_ref(),
                        &mut ctx,
                        &mut overlay,
                        &mut overlay_rx,
                        telemetry.as_ref(),
                    );
                }
                TrayAction::ClearCache => {
                    tracing::info!("Clear OCR cache from tray menu");
                    if let Some(ref cache) = cache_handle {
                        cache.clear_cache();
                        let stats = cache.cache_stats();
                        tracing::info!("OCR cache cleared (was: {} hits, {} misses)", stats.hits, stats.misses);
                        if ctx.config().show_notifications {
                            utils::show_notification("SnapText", "OCR cache cleared");
                        }
                    }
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
                    handle_overlay_action(&action, &mut ctx, &mut overlay);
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

        // Check for config file changes (hot-reload)
        if let Some(new_config) = config_watcher.check_for_changes() {
            let changes = ctx.config().diff(&new_config);

            if !changes.is_empty() {
                tracing::info!("Config reloaded with {} changes", changes.len());

                // Re-register hotkey if changed
                if ctx.config().hotkey != new_config.hotkey {
                    tracing::info!("Hotkey changed: {} -> {}", ctx.config().hotkey, new_config.hotkey);
                    match HotkeyManager::new(&new_config.hotkey) {
                        Ok(new_manager) => {
                            hotkey_id = new_manager.hotkey_id();
                            hotkey_manager = new_manager; // Old manager is dropped automatically
                            println!("✓ Hotkey updated to: {}", new_config.hotkey);
                        }
                        Err(e) => {
                            tracing::error!("Failed to register new hotkey: {}", e);
                            eprintln!("⚠️  Failed to update hotkey: {}", e);
                            // Keep old hotkey manager
                        }
                    }
                }

                // Ensure new save_dir exists
                if ctx.config().save_dir != new_config.save_dir {
                    if let Err(e) = utils::ensure_save_dir(&new_config) {
                        tracing::warn!("Failed to create new save directory: {}", e);
                    }
                }

                // Update context config
                *ctx.config_mut() = new_config.clone();

                // Show notification
                if ctx.config().show_notifications {
                    let change_summary = if changes.len() == 1 {
                        changes[0].description()
                    } else {
                        format!("{} settings changed", changes.len())
                    };
                    utils::show_notification("Config Reloaded", &change_summary);
                }
            }
        }

        // Sleep briefly to avoid busy-spinning (16ms ~ 60fps)
        std::thread::sleep(std::time::Duration::from_millis(16));
    }

    // Record shutdown telemetry
    if let Some(telemetry_arc) = &telemetry {
        if let Ok(mut t) = telemetry_arc.lock() {
            let uptime_seconds = app_start_time.elapsed().as_secs();
            let _ = t.record(TelemetryEvent::AppShutdown {
                timestamp: Local::now(),
                uptime_seconds,
            });
            let _ = t.flush();
        }
    }

    drop(hotkey_manager);
    tracing::info!("SnapText shutdown complete");
    Ok(())
}

/// Show region selector, then capture the selected region.
fn do_capture_with_selection(
    capturer: &XcapCapturer,
    ocr: &dyn OcrEngine,
    ctx: &mut AppContext,
    overlay: &mut Box<dyn OverlayView>,
    overlay_rx: &mut Option<std::sync::mpsc::Receiver<OverlayAction>>,
    telemetry: Option<&Arc<Mutex<Box<dyn TelemetryModule>>>>,
) {
    tracing::info!("Showing region selector...");

    // Show region selector (blocking - must run on main thread)
    let mut selector = RegionSelector::new();
    let result = selector.show();

    // Handle selection result
    match result {
        SelectionResult::Selected { x, y, width, height } => {
            tracing::info!("Region selected: {}x{} at ({}, {})", width, height, x, y);
            do_capture_region(capturer, ocr, ctx, overlay, overlay_rx, telemetry, x, y, width, height);
        }
        SelectionResult::Cancelled => {
            tracing::info!("Region selection cancelled");
        }
    }
}

/// Capture a specific region, run OCR, and open overlay.
fn do_capture_region(
    capturer: &XcapCapturer,
    ocr: &dyn OcrEngine,
    ctx: &mut AppContext,
    overlay: &mut Box<dyn OverlayView>,
    overlay_rx: &mut Option<std::sync::mpsc::Receiver<OverlayAction>>,
    telemetry: Option<&Arc<Mutex<Box<dyn TelemetryModule>>>>,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) {
    // Transition: -> Capturing
    let target = CaptureTarget::Region { x, y, width, height };
    if let Err(e) = ctx.transition(AppEvent::CaptureRequested {
        target: target.clone(),
    }) {
        tracing::warn!("State transition failed: {}", e);
    }

    match handle_capture_region(capturer, ocr, telemetry, x, y, width, height) {
        Ok((img, text, confidence, ocr_duration_ms)) => {
            tracing::info!(
                "Captured {}x{}, OCR: {} chars",
                img.width(),
                img.height(),
                text.len()
            );

            // Create domain snapshot
            let snapshot = Snapshot::new(img.clone(), text.clone(), confidence);
            let snapshot_id = snapshot.id;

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

            // Record capture completed telemetry with OCR duration
            if let Some(telemetry_arc) = telemetry {
                if let Ok(mut t) = telemetry_arc.lock() {
                    let _ = t.record(TelemetryEvent::CaptureCompleted {
                        timestamp: Local::now(),
                        snapshot_id,
                        text_length: text.len(),
                        ocr_duration_ms,
                        confidence,
                    });
                    let _ = t.flush();
                }
            }

            // Transition: Capturing -> DisplayingResult
            if let Err(e) = ctx.capture_completed(snapshot) {
                tracing::error!("Failed to transition after capture: {}", e);
            }

            // Show overlay window
            let rx = overlay.show(img, text);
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

/// Capture a specific region and run OCR. Returns (image, text, confidence, duration_ms).
fn handle_capture_region(
    capturer: &impl ScreenCapturer,
    ocr: &dyn OcrEngine,
    telemetry: Option<&Arc<Mutex<Box<dyn TelemetryModule>>>>,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> anyhow::Result<(image::RgbaImage, String, f64, u64)> {
    let img = capturer.capture_region(x, y, width, height)?;
    tracing::info!("Captured {}x{} region at ({}, {})", width, height, x, y);

    let dynamic_img = DynamicImage::ImageRgba8(img.clone());

    // Time the OCR operation
    let ocr_start = Instant::now();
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
    let ocr_duration_ms = ocr_start.elapsed().as_millis() as u64;

    tracing::info!("OCR took {}ms", ocr_duration_ms);

    // Record OCR performance telemetry
    if let Some(telemetry_arc) = telemetry {
        if let Ok(mut t) = telemetry_arc.lock() {
            let _ = t.record(TelemetryEvent::OcrPerformance {
                timestamp: Local::now(),
                duration_ms: ocr_duration_ms,
                text_length: text.len(),
                confidence,
            });
            let _ = t.flush();
        }
    }

    Ok((img, text, confidence, ocr_duration_ms))
}

/// Handle an action from the overlay window using commands.
fn handle_overlay_action(action: &OverlayAction, ctx: &mut AppContext, overlay: &mut Box<dyn OverlayView>) {
    // Get snapshot data from current state (if available)
    let current_snapshot = ctx.current_snapshot().map(|snap| (snap.image.clone(), snap.text.clone()));

    match action {
        OverlayAction::CopyText => {
            if let Some((_, text)) = current_snapshot {
                let cmd = Box::new(CopyTextCommand::new(text));
                if let Err(e) = ctx.execute_command(cmd) {
                    tracing::error!("Failed to copy text: {}", e);
                }
            }
        }
        OverlayAction::CopyImage => {
            if let Some((img, _)) = current_snapshot {
                let cmd = Box::new(CopyImageCommand::new(img));
                if let Err(e) = ctx.execute_command(cmd) {
                    tracing::error!("Failed to copy image: {}", e);
                }
            }
        }
        OverlayAction::SaveBoth => {
            if let Some((img, text)) = current_snapshot {
                let cmd = Box::new(SaveSnapshotCommand::new(img, text));
                if let Err(e) = ctx.execute_command(cmd) {
                    tracing::error!("Failed to save snapshot: {}", e);
                }
            }
        }
        OverlayAction::ViewHistory => {
            tracing::info!("View history requested");
            // Load recent snapshots metadata
            match ctx.list_snapshot_metadata(50, 0) {
                Ok(history) => {
                    overlay.update_history(history);
                }
                Err(e) => {
                    tracing::error!("Failed to load snapshot history: {}", e);
                }
            }
        }
        OverlayAction::LoadSnapshot(snapshot_id) => {
            tracing::info!("Load snapshot requested: {}", snapshot_id);
            // Load snapshot by ID and display it
            let id = snaptext::domain::snapshot::SnapshotId::new(*snapshot_id);
            match ctx.get_snapshot(&id) {
                Ok(Some(_snapshot)) => {
                    tracing::info!("Loaded snapshot {} from history", snapshot_id);
                    // Update overlay to show the loaded snapshot
                    // Note: This will require the overlay to support updating the displayed snapshot
                    // For now, we just log it
                }
                Ok(None) => {
                    tracing::warn!("Snapshot {} not found", snapshot_id);
                }
                Err(e) => {
                    tracing::error!("Failed to load snapshot {}: {}", snapshot_id, e);
                }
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
