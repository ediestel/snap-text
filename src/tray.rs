//! System tray (menu bar) icon for SnapText.
//!
//! Displays a menu bar icon with options to capture, open settings, and quit.

use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// Actions from the tray menu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrayAction {
    Capture,
    ClearCache,
    Quit,
}

/// Manages the system tray icon and menu.
pub struct TrayManager {
    _tray: TrayIcon,
    capture_id: muda::MenuId,
    clear_cache_id: muda::MenuId,
    quit_id: muda::MenuId,
}

impl TrayManager {
    pub fn new() -> anyhow::Result<Self> {
        let icon = load_embedded_icon();

        let menu = Menu::new();

        let capture_item = MenuItem::new("Capture Screenshot", true, None);
        let clear_cache_item = MenuItem::new("Clear OCR Cache", true, None);
        let quit_item = MenuItem::new("Quit SnapText", true, None);

        let capture_id = capture_item.id().clone();
        let clear_cache_id = clear_cache_item.id().clone();
        let quit_id = quit_item.id().clone();

        menu.append(&capture_item)
            .map_err(|e| anyhow::anyhow!("Menu error: {}", e))?;
        menu.append(&clear_cache_item)
            .map_err(|e| anyhow::anyhow!("Menu error: {}", e))?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| anyhow::anyhow!("Menu error: {}", e))?;
        menu.append(&quit_item)
            .map_err(|e| anyhow::anyhow!("Menu error: {}", e))?;

        let tray = TrayIconBuilder::new()
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_tooltip("SnapText — Screenshot + OCR")
            .build()
            .map_err(|e| anyhow::anyhow!("Tray icon error: {}", e))?;

        tracing::info!("Menu bar tray icon created");

        Ok(Self {
            _tray: tray,
            capture_id,
            clear_cache_id,
            quit_id,
        })
    }

    /// Check for tray menu events (non-blocking).
    pub fn poll_action(&self) -> Option<TrayAction> {
        if let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id == self.capture_id {
                return Some(TrayAction::Capture);
            }
            if event.id == self.clear_cache_id {
                return Some(TrayAction::ClearCache);
            }
            if event.id == self.quit_id {
                return Some(TrayAction::Quit);
            }
        }
        None
    }
}

/// Load the embedded tray icon from the compiled-in PNG bytes.
fn load_embedded_icon() -> Icon {
    let png_bytes = include_bytes!("../assets/tray_icon.png");
    let img = image::load_from_memory(png_bytes).expect("Failed to load embedded tray icon");
    let rgba = img.to_rgba8();
    let (w, h) = (rgba.width(), rgba.height());
    Icon::from_rgba(rgba.into_raw(), w, h).expect("Failed to create icon from RGBA data")
}
