//! Floating overlay window for displaying OCR results and providing actions.

use eframe::egui;
use image::RgbaImage;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

use crate::domain::snapshot::SnapshotMetadata;

use super::annotation::{AnnotationState, AnnotationTool};
use super::traits::{OverlayAction, OverlayView};

/// Internal state for the egui overlay.
struct EguiOverlayState {
    is_open: bool,
    history: Vec<SnapshotMetadata>,
}

/// egui-based overlay window displaying captured image + OCR text.
pub struct EguiOverlay {
    state: Arc<Mutex<EguiOverlayState>>,
}

impl EguiOverlay {
    /// Create a new egui overlay.
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(EguiOverlayState {
                is_open: false,
                history: Vec::new(),
            })),
        }
    }
}

impl Default for EguiOverlay {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayView for EguiOverlay {
    fn show(&mut self, image: RgbaImage, text: String) -> Receiver<OverlayAction> {
        let (tx, rx) = mpsc::channel();
        let state = self.state.clone();

        // Mark as open
        state.lock().unwrap().is_open = true;

        // Clone state for the cleanup thread
        let state_for_cleanup = state.clone();

        std::thread::spawn(move || {
            let options = eframe::NativeOptions {
                viewport: egui::ViewportBuilder::default()
                    .with_inner_size([520.0, 700.0])
                    .with_always_on_top()
                    .with_title("SnapText"),
                ..Default::default()
            };

            let _ = eframe::run_native(
                "SnapText",
                options,
                Box::new(move |_cc| {
                    Ok(Box::new(EguiOverlayApp {
                        image,
                        text,
                        action_tx: tx,
                        texture: None,
                        annotation: AnnotationState::default(),
                    }) as Box<dyn eframe::App>)
                }),
            );

            // Mark as closed when eframe exits
            state_for_cleanup.lock().unwrap().is_open = false;
        });

        rx
    }

    fn close(&mut self) {
        self.state.lock().unwrap().is_open = false;
        // Note: Actual window closing is handled by the overlay itself
    }

    fn is_open(&self) -> bool {
        self.state.lock().unwrap().is_open
    }

    fn update_history(&mut self, history: Vec<SnapshotMetadata>) {
        self.state.lock().unwrap().history = history;
    }
}

/// Internal egui app implementation.
struct EguiOverlayApp {
    image: RgbaImage,
    text: String,
    action_tx: mpsc::Sender<OverlayAction>,
    texture: Option<egui::TextureHandle>,
    annotation: AnnotationState,
}

impl EguiOverlayApp {

    fn send_action(&self, action: OverlayAction) {
        let _ = self.action_tx.send(action);
    }

    fn ensure_texture(&mut self, ctx: &egui::Context) {
        if self.texture.is_none() {
            let size = [self.image.width() as usize, self.image.height() as usize];
            let pixels: Vec<egui::Color32> = self
                .image
                .pixels()
                .map(|p| egui::Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
                .collect();
            let color_image = egui::ColorImage { size, pixels };
            self.texture = Some(ctx.load_texture(
                "capture",
                color_image,
                egui::TextureOptions::LINEAR,
            ));
        }
    }
}

impl eframe::App for EguiOverlayApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ensure_texture(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            // Image preview with annotation overlay
            if let Some(tex) = &self.texture {
                let available_width = ui.available_width();
                let aspect = tex.size()[1] as f32 / tex.size()[0] as f32;
                let preview_width = available_width.min(500.0);
                let preview_height = preview_width * aspect;
                let max_height = 350.0;
                let (w, h) = if preview_height > max_height {
                    (max_height / aspect, max_height)
                } else {
                    (preview_width, preview_height)
                };

                let (response, painter) =
                    ui.allocate_painter(egui::vec2(w, h), egui::Sense::click_and_drag());
                let rect = response.rect;

                // Draw the image
                painter.image(
                    tex.id(),
                    rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );

                // Draw annotations
                self.annotation.draw(&painter, egui::Vec2::ZERO);

                // Handle annotation drag input
                if self.annotation.enabled {
                    if response.drag_started() {
                        if let Some(pos) = response.interact_pointer_pos() {
                            self.annotation.drag_start = Some(pos);
                        }
                    }
                    if response.drag_stopped() {
                        if let Some(pos) = response.interact_pointer_pos() {
                            self.annotation.finish_drag(pos);
                        }
                    }
                }
            }

            ui.separator();

            // Annotation toolbar (when enabled)
            if self.annotation.enabled {
                ui.horizontal(|ui| {
                    ui.label("Tool:");
                    ui.selectable_value(
                        &mut self.annotation.tool,
                        AnnotationTool::Arrow,
                        "Arrow",
                    );
                    ui.selectable_value(
                        &mut self.annotation.tool,
                        AnnotationTool::Rectangle,
                        "Rect",
                    );
                    ui.selectable_value(
                        &mut self.annotation.tool,
                        AnnotationTool::Highlight,
                        "Highlight",
                    );
                    ui.selectable_value(
                        &mut self.annotation.tool,
                        AnnotationTool::TextBox,
                        "Text",
                    );
                    ui.separator();
                    egui::color_picker::color_edit_button_srgba(
                        ui,
                        &mut self.annotation.color,
                        egui::color_picker::Alpha::Opaque,
                    );
                    if ui.button("Undo").clicked() {
                        self.annotation.undo();
                    }
                });

                if self.annotation.tool == AnnotationTool::TextBox {
                    ui.horizontal(|ui| {
                        ui.label("Text:");
                        ui.text_edit_singleline(&mut self.annotation.pending_text);
                    });
                }

                ui.separator();
            }

            // OCR text display
            ui.label(egui::RichText::new("Extracted Text").strong());
            egui::ScrollArea::vertical()
                .max_height(150.0)
                .show(ui, |ui| {
                    ui.label(&self.text);
                });

            ui.separator();

            // Action buttons
            ui.horizontal(|ui| {
                if ui.button("Copy Text").clicked() {
                    self.send_action(OverlayAction::CopyText);
                }
                if ui.button("Copy Image").clicked() {
                    self.send_action(OverlayAction::CopyImage);
                }
                if ui.button("Save Both").clicked() {
                    self.send_action(OverlayAction::SaveBoth);
                }

                let annotate_label = if self.annotation.enabled {
                    "Done Annotating"
                } else {
                    "Annotate"
                };
                if ui.button(annotate_label).clicked() {
                    self.annotation.enabled = !self.annotation.enabled;
                }

                if ui.button("Close").clicked() {
                    self.send_action(OverlayAction::Close);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
    }
}
