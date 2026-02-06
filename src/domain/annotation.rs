//! Domain-level annotation types, independent of GUI framework.
//!
//! These types represent the logical structure of annotations.
//! The GUI layer converts to/from framework-specific types (e.g., egui).

/// A simple RGBA color (0-255 per channel).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const RED: Self = Self {
        r: 255,
        g: 0,
        b: 0,
        a: 255,
    };
    pub const YELLOW_TRANSLUCENT: Self = Self {
        r: 255,
        g: 255,
        b: 0,
        a: 80,
    };

    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

/// A 2D point (screen coordinates).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// The kind of annotation drawn on a snapshot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnnotationKind {
    Arrow,
    Rectangle,
    Highlight,
    TextBox,
}

/// A single annotation on a snapshot image.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum Annotation {
    Arrow {
        start: Point,
        end: Point,
        color: Color,
    },
    Rectangle {
        min: Point,
        max: Point,
        color: Color,
    },
    Highlight {
        min: Point,
        max: Point,
    },
    TextBox {
        position: Point,
        text: String,
        color: Color,
    },
}

impl Annotation {
    pub fn kind(&self) -> AnnotationKind {
        match self {
            Self::Arrow { .. } => AnnotationKind::Arrow,
            Self::Rectangle { .. } => AnnotationKind::Rectangle,
            Self::Highlight { .. } => AnnotationKind::Highlight,
            Self::TextBox { .. } => AnnotationKind::TextBox,
        }
    }
}
