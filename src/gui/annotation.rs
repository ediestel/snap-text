//! Annotation types for the overlay window.

use eframe::egui;

/// Types of annotations that can be drawn on captured images.
#[derive(Debug, Clone)]
pub enum Annotation {
    Arrow {
        start: egui::Pos2,
        end: egui::Pos2,
        color: egui::Color32,
    },
    Rectangle {
        min: egui::Pos2,
        max: egui::Pos2,
        color: egui::Color32,
    },
    Highlight {
        min: egui::Pos2,
        max: egui::Pos2,
    },
    TextBox {
        position: egui::Pos2,
        text: String,
        color: egui::Color32,
    },
}

/// Currently selected annotation tool.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnnotationTool {
    Arrow,
    Rectangle,
    Highlight,
    TextBox,
}

/// State for annotation drawing mode.
#[derive(Debug)]
pub struct AnnotationState {
    pub enabled: bool,
    pub tool: AnnotationTool,
    pub annotations: Vec<Annotation>,
    pub drag_start: Option<egui::Pos2>,
    pub color: egui::Color32,
    pub pending_text: String,
}

impl Default for AnnotationState {
    fn default() -> Self {
        Self {
            enabled: false,
            tool: AnnotationTool::Arrow,
            annotations: Vec::new(),
            drag_start: None,
            color: egui::Color32::RED,
            pending_text: String::new(),
        }
    }
}

impl AnnotationState {
    /// Draw all annotations onto a painter.
    pub fn draw(&self, painter: &egui::Painter, offset: egui::Vec2) {
        for ann in &self.annotations {
            match ann {
                Annotation::Arrow { start, end, color } => {
                    let s = *start + offset;
                    let e = *end + offset;
                    painter.line_segment([s, e], egui::Stroke::new(2.0, *color));
                    // Arrowhead
                    let dir = (e - s).normalized();
                    let perp = egui::vec2(-dir.y, dir.x);
                    let tip_len = 10.0;
                    let left = e - dir * tip_len + perp * 5.0;
                    let right = e - dir * tip_len - perp * 5.0;
                    painter.line_segment([e, left], egui::Stroke::new(2.0, *color));
                    painter.line_segment([e, right], egui::Stroke::new(2.0, *color));
                }
                Annotation::Rectangle { min, max, color } => {
                    let rect = egui::Rect::from_min_max(*min + offset, *max + offset);
                    painter.rect_stroke(rect, 0.0, egui::Stroke::new(2.0, *color));
                }
                Annotation::Highlight { min, max } => {
                    let rect = egui::Rect::from_min_max(*min + offset, *max + offset);
                    painter.rect_filled(
                        rect,
                        0.0,
                        egui::Color32::from_rgba_unmultiplied(255, 255, 0, 80),
                    );
                }
                Annotation::TextBox {
                    position,
                    text,
                    color,
                } => {
                    let pos = *position + offset;
                    painter.text(
                        pos,
                        egui::Align2::LEFT_TOP,
                        text,
                        egui::FontId::proportional(14.0),
                        *color,
                    );
                }
            }
        }
    }

    /// Finish the current drag and create an annotation.
    pub fn finish_drag(&mut self, end: egui::Pos2) {
        if let Some(start) = self.drag_start.take() {
            let ann = match self.tool {
                AnnotationTool::Arrow => Annotation::Arrow {
                    start,
                    end,
                    color: self.color,
                },
                AnnotationTool::Rectangle => Annotation::Rectangle {
                    min: egui::Pos2::new(start.x.min(end.x), start.y.min(end.y)),
                    max: egui::Pos2::new(start.x.max(end.x), start.y.max(end.y)),
                    color: self.color,
                },
                AnnotationTool::Highlight => Annotation::Highlight {
                    min: egui::Pos2::new(start.x.min(end.x), start.y.min(end.y)),
                    max: egui::Pos2::new(start.x.max(end.x), start.y.max(end.y)),
                },
                AnnotationTool::TextBox => {
                    if !self.pending_text.is_empty() {
                        Annotation::TextBox {
                            position: start,
                            text: self.pending_text.clone(),
                            color: self.color,
                        }
                    } else {
                        return;
                    }
                }
            };
            self.annotations.push(ann);
        }
    }

    /// Undo the last annotation.
    pub fn undo(&mut self) {
        self.annotations.pop();
    }
}
