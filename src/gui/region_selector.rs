//! Region selection overlay for choosing which part of the screen to capture.
//!
//! Shows a semi-transparent overlay covering the entire screen where users can
//! drag to select a rectangular region for OCR.

use eframe::egui;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};

/// Result of region selection.
#[derive(Debug, Clone)]
pub enum SelectionResult {
    /// User selected a region (x, y, width, height).
    Selected { x: u32, y: u32, width: u32, height: u32 },
    /// User cancelled the selection.
    Cancelled,
}

/// Internal state for the region selector.
struct RegionSelectorState {
    /// Starting point of the drag (screen coordinates).
    drag_start: Option<egui::Pos2>,
    /// Current mouse position during drag.
    drag_current: Option<egui::Pos2>,
    /// Whether we're currently dragging.
    is_dragging: bool,
    /// Result sender.
    result_tx: Option<Sender<SelectionResult>>,
}

/// Region selector overlay window.
pub struct RegionSelector {
    state: Arc<Mutex<RegionSelectorState>>,
}

impl RegionSelector {
    /// Create a new region selector.
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(RegionSelectorState {
                drag_start: None,
                drag_current: None,
                is_dragging: false,
                result_tx: None,
            })),
        }
    }

    /// Show the region selector and return the selection result (blocking).
    ///
    /// IMPORTANT: This must be called from the main thread on macOS.
    pub fn show(&mut self) -> SelectionResult {
        let (tx, rx) = mpsc::channel();
        let state = self.state.clone();

        // Set the sender in state
        {
            let mut s = state.lock().unwrap();
            s.result_tx = Some(tx);
            s.drag_start = None;
            s.drag_current = None;
            s.is_dragging = false;
        }

        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_decorations(false)
                .with_transparent(true)
                .with_fullscreen(true)
                .with_always_on_top()
                .with_mouse_passthrough(false),
            ..Default::default()
        };

        // Run on main thread (blocking)
        let _ = eframe::run_native(
            "SnapText - Select Region",
            options,
            Box::new(move |_cc| Ok(Box::new(RegionSelectorApp { state }) as Box<dyn eframe::App>)),
        );

        // Wait for result (will be sent when window closes)
        match rx.recv() {
            Ok(result) => result,
            Err(_) => SelectionResult::Cancelled,
        }
    }
}

impl Default for RegionSelector {
    fn default() -> Self {
        Self::new()
    }
}

/// Internal egui app implementation.
struct RegionSelectorApp {
    state: Arc<Mutex<RegionSelectorState>>,
}

impl eframe::App for RegionSelectorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut state = self.state.lock().unwrap();

        // Handle escape key to cancel
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if let Some(tx) = state.result_tx.take() {
                let _ = tx.send(SelectionResult::Cancelled);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        // Full-screen transparent panel
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let screen_rect = ui.max_rect();

                // Draw semi-transparent dark overlay
                ui.painter().rect_filled(
                    screen_rect,
                    0.0,
                    egui::Color32::from_black_alpha(100),
                );

                // Handle mouse input
                let response = ui.interact(
                    screen_rect,
                    egui::Id::new("region_selector"),
                    egui::Sense::click_and_drag(),
                );

                // Start dragging
                if response.drag_started() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        state.drag_start = Some(pos);
                        state.is_dragging = true;
                    }
                }

                // Update current position while dragging
                if state.is_dragging {
                    if let Some(pos) = response.interact_pointer_pos() {
                        state.drag_current = Some(pos);
                    }
                }

                // Draw selection rectangle
                if let (Some(start), Some(current)) = (state.drag_start, state.drag_current) {
                    let min_x = start.x.min(current.x);
                    let min_y = start.y.min(current.y);
                    let max_x = start.x.max(current.x);
                    let max_y = start.y.max(current.y);

                    let selection_rect = egui::Rect::from_min_max(
                        egui::pos2(min_x, min_y),
                        egui::pos2(max_x, max_y),
                    );

                    // Draw bright selection rectangle
                    ui.painter().rect_stroke(
                        selection_rect,
                        0.0,
                        egui::Stroke::new(2.0, egui::Color32::from_rgb(0, 150, 255)),
                    );

                    // Draw semi-transparent fill
                    ui.painter().rect_filled(
                        selection_rect,
                        0.0,
                        egui::Color32::from_rgba_unmultiplied(0, 150, 255, 30),
                    );

                    // Draw dimensions text
                    let width = (max_x - min_x) as u32;
                    let height = (max_y - min_y) as u32;
                    let text = format!("{}×{}", width, height);

                    ui.painter().text(
                        egui::pos2(min_x + 5.0, min_y + 5.0),
                        egui::Align2::LEFT_TOP,
                        text,
                        egui::FontId::proportional(14.0),
                        egui::Color32::WHITE,
                    );
                }

                // Finish selection on drag release
                if response.drag_stopped() {
                    if let (Some(start), Some(end)) = (state.drag_start, state.drag_current) {
                        let min_x = start.x.min(end.x) as u32;
                        let min_y = start.y.min(end.y) as u32;
                        let max_x = start.x.max(end.x) as u32;
                        let max_y = start.y.max(end.y) as u32;

                        let width = max_x - min_x;
                        let height = max_y - min_y;

                        // Only send result if selection is large enough (at least 10x10)
                        if width >= 10 && height >= 10 {
                            if let Some(tx) = state.result_tx.take() {
                                let _ = tx.send(SelectionResult::Selected {
                                    x: min_x,
                                    y: min_y,
                                    width,
                                    height,
                                });
                            }
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                }

                // Draw help text at top
                ui.painter().text(
                    egui::pos2(screen_rect.center().x, 20.0),
                    egui::Align2::CENTER_TOP,
                    "Drag to select a region • ESC to cancel",
                    egui::FontId::proportional(16.0),
                    egui::Color32::WHITE,
                );
            });

        // Request repaint to keep UI responsive
        ctx.request_repaint();
    }
}
