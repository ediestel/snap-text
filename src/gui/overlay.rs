//! Floating overlay window for displaying OCR results and providing actions.

use eframe::egui;
use image::RgbaImage;
use std::sync::mpsc;

use super::annotation::{AnnotationState, AnnotationTool};

/// Actions the overlay can send back to the main event loop.
#[derive(Debug, Clone)]
pub enum OverlayAction {
    CopyText,
    CopyImage,
    SaveBoth,
    Close,
}

/// Floating overlay window displaying captured image + OCR text.
pub struct OverlayWindow {
    image: RgbaImage,
    text: String,
    action_tx: mpsc::Sender<OverlayAction>,
    texture: Option<egui::TextureHandle>,
    annotation: AnnotationState,
}

impl OverlayWindow {
    /// Spawn the overlay window in a blocking thread.
    ///
    /// Returns a receiver for overlay actions. The overlay runs on its own
    /// thread and communicates back via the channel.
    pub fn spawn(image: RgbaImage, text: String) -> mpsc::Receiver<OverlayAction> {
        let (tx, rx) = mpsc::channel();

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
                    Ok(Box::new(OverlayWindow {
                        image,
                        text,
                        action_tx: tx,
                        texture: None,
                        annotation: AnnotationState::default(),
                    }) as Box<dyn eframe::App>)
                }),
            );
        });

        rx
    }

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

impl eframe::App for OverlayWindow {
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
