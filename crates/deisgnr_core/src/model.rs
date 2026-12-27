use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_SLIDE_WIDTH: f32 = 1920.0;
pub const DEFAULT_SLIDE_HEIGHT: f32 = 1080.0;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Deck {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub title: String,
    #[serde(default = "default_slide_width")]
    pub width: f32,
    #[serde(default = "default_slide_height")]
    pub height: f32,
    #[serde(default)]
    pub theme: DeckTheme,
    pub slides: Vec<Slide>,
}

fn default_schema_version() -> u32 {
    SCHEMA_VERSION
}
fn default_slide_width() -> f32 {
    DEFAULT_SLIDE_WIDTH
}
fn default_slide_height() -> f32 {
    DEFAULT_SLIDE_HEIGHT
}

impl Deck {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            title: title.into(),
            width: DEFAULT_SLIDE_WIDTH,
            height: DEFAULT_SLIDE_HEIGHT,
            theme: DeckTheme::default(),
            slides: vec![Slide::blank("Slide 1")],
        }
    }

    pub fn validate(&self) -> Vec<String> {
        let mut errors = Vec::new();
        if self.title.trim().is_empty() {
            errors.push("Deck title must not be empty.".into());
        }
        if self.width <= 0.0 || self.height <= 0.0 {
            errors.push(format!(
                "Deck dimensions must be positive (got {}x{}).",
                self.width, self.height
            ));
        }
        if self.slides.is_empty() {
            errors.push("Deck must contain at least one slide.".into());
        }
        for (si, slide) in self.slides.iter().enumerate() {
            if slide.id.trim().is_empty() {
                errors.push(format!("Slide {} has an empty id.", si + 1));
            }
            for (ei, el) in slide.elements.iter().enumerate() {
                if el.id.trim().is_empty() {
                    errors.push(format!(
                        "Slide {} element {} has an empty id.",
                        si + 1,
                        ei + 1
                    ));
                }
                if el.w <= 0.0 || el.h <= 0.0 {
                    errors.push(format!(
                        "Slide {} element '{}' has non-positive size ({}x{}).",
                        si + 1,
                        el.id,
                        el.w,
                        el.h
                    ));
                }
                if !(0.0..=1.0).contains(&el.opacity) {
                    errors.push(format!(
                        "Slide {} element '{}' opacity {} must be in 0.0..=1.0.",
                        si + 1,
                        el.id,
                        el.opacity
                    ));
                }
            }
        }
        errors
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeckTheme {
    pub background: String,
    pub surface: String,
    pub foreground: String,
    pub muted_foreground: String,
    pub accent: String,
    pub border: String,
    pub heading_font: String,
    pub body_font: String,
}

impl Default for DeckTheme {
    fn default() -> Self {
        Self {
            background: "#FFFFFF".into(),
            surface: "#F5F5F5".into(),
            foreground: "#0A0A0A".into(),
            muted_foreground: "#737373".into(),
            accent: "#3A85F7".into(),
            border: "#E5E5E5".into(),
            heading_font: "SF Pro Display".into(),
            body_font: "SF Pro Text".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Slide {
    pub id: String,
    pub name: String,
    #[serde(default = "default_slide_background")]
    pub background: Fill,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub elements: Vec<Element>,
}

fn default_slide_background() -> Fill {
    Fill::Solid {
        color: "#FFFFFF".into(),
    }
}

impl Slide {
    pub fn blank(name: impl Into<String>) -> Self {
        Self {
            id: short_id("slide"),
            name: name.into(),
            background: default_slide_background(),
            notes: String::new(),
            elements: Vec::new(),
        }
    }

    pub fn element_by_id(&self, id: &str) -> Option<&Element> {
        self.elements.iter().find(|e| e.id == id)
    }

    pub fn element_by_id_mut(&mut self, id: &str) -> Option<&mut Element> {
        self.elements.iter_mut().find(|e| e.id == id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Fill {
    Solid {
        color: String,
    },
    LinearGradient {
        from: String,
        to: String,
        #[serde(default = "default_gradient_angle")]
        angle_deg: f32,
    },
}

fn default_gradient_angle() -> f32 {
    135.0
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Stroke {
    pub color: String,
    pub width: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Element {
    pub id: String,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    #[serde(default)]
    pub rotation: f32,
    #[serde(default = "default_opacity")]
    pub opacity: f32,
    #[serde(default)]
    pub locked: bool,
    #[serde(default = "default_visible")]
    pub visible: bool,
    pub kind: ElementKind,
}

fn default_opacity() -> f32 {
    1.0
}
fn default_visible() -> bool {
    true
}

impl Element {
    pub fn new_text(name: impl Into<String>, content: impl Into<String>, x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            id: short_id("txt"),
            name: name.into(),
            x,
            y,
            w,
            h,
            rotation: 0.0,
            opacity: 1.0,
            locked: false,
            visible: true,
            kind: ElementKind::Text {
                content: content.into(),
                font_family: "SF Pro Display".into(),
                font_size: 48.0,
                font_weight: 600,
                color: "#0A0A0A".into(),
                align: TextAlign::Left,
                line_height: 1.2,
                letter_spacing: -0.5,
            },
        }
    }

    pub fn new_image_frame(name: impl Into<String>, mask: FrameMask, x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            id: short_id("frame"),
            name: name.into(),
            x,
            y,
            w,
            h,
            rotation: 0.0,
            opacity: 1.0,
            locked: false,
            visible: true,
            kind: ElementKind::ImageFrame {
                mask,
                src: None,
                fit: ImageFit::Cover,
                focal_x: 0.5,
                focal_y: 0.5,
                zoom: 1.0,
                corner_radius: 24.0,
                border: Some(Stroke {
                    color: "#E5E5E5".into(),
                    width: 2.0,
                }),
                placeholder_label: "Drop or pick local image".into(),
            },
        }
    }

    pub fn new_shape(name: impl Into<String>, shape: ShapeKind, x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            id: short_id("shp"),
            name: name.into(),
            x,
            y,
            w,
            h,
            rotation: 0.0,
            opacity: 1.0,
            locked: false,
            visible: true,
            kind: ElementKind::Shape {
                shape,
                fill: Fill::Solid {
                    color: "#F5F5F5".into(),
                },
                stroke: Some(Stroke {
                    color: "#E5E5E5".into(),
                    width: 1.5,
                }),
                corner_radius: 20.0,
            },
        }
    }

    pub fn new_badge(name: impl Into<String>, label: impl Into<String>, x: f32, y: f32) -> Self {
        Self {
            id: short_id("bdg"),
            name: name.into(),
            x,
            y,
            w: 220.0,
            h: 48.0,
            rotation: 0.0,
            opacity: 1.0,
            locked: false,
            visible: true,
            kind: ElementKind::Badge {
                label: label.into(),
                bg: "#F0F5FE".into(),
                fg: "#003FA1".into(),
                border: "#BEDBFF".into(),
                radius: 24.0,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ElementKind {
    Text {
        content: String,
        #[serde(default = "default_font_family")]
        font_family: String,
        #[serde(default = "default_font_size")]
        font_size: f32,
        #[serde(default = "default_font_weight")]
        font_weight: u16,
        #[serde(default = "default_text_color")]
        color: String,
        #[serde(default)]
        align: TextAlign,
        #[serde(default = "default_line_height")]
        line_height: f32,
        #[serde(default)]
        letter_spacing: f32,
    },
    Shape {
        shape: ShapeKind,
        fill: Fill,
        #[serde(default)]
        stroke: Option<Stroke>,
        #[serde(default)]
        corner_radius: f32,
    },
    ImageFrame {
        #[serde(default)]
        mask: FrameMask,
        #[serde(default)]
        src: Option<String>,
        #[serde(default)]
        fit: ImageFit,
        #[serde(default = "default_half")]
        focal_x: f32,
        #[serde(default = "default_half")]
        focal_y: f32,
        #[serde(default = "default_one")]
        zoom: f32,
        #[serde(default = "default_frame_radius")]
        corner_radius: f32,
        #[serde(default)]
        border: Option<Stroke>,
        #[serde(default = "default_placeholder")]
        placeholder_label: String,
    },
    Badge {
        label: String,
        bg: String,
        fg: String,
        border: String,
        #[serde(default = "default_badge_radius")]
        radius: f32,
    },
}

fn default_font_family() -> String {
    "SF Pro Display".into()
}
fn default_font_size() -> f32 {
    36.0
}
fn default_font_weight() -> u16 {
    500
}
fn default_text_color() -> String {
    "#0A0A0A".into()
}
fn default_line_height() -> f32 {
    1.25
}
fn default_half() -> f32 {
    0.5
}
fn default_one() -> f32 {
    1.0
}
fn default_frame_radius() -> f32 {
    24.0
}
fn default_placeholder() -> String {
    "Drop or pick local image".into()
}
fn default_badge_radius() -> f32 {
    24.0
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ShapeKind {
    #[default]
    Rect,
    Ellipse,
    Line,
    Pill,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum FrameMask {
    Rect,
    #[default]
    RoundedRect,
    Circle,
    Squircle,
    Arch,
    Pill,
}

impl FrameMask {
    pub fn all() -> &'static [FrameMask] {
        &[
            FrameMask::RoundedRect,
            FrameMask::Circle,
            FrameMask::Arch,
            FrameMask::Squircle,
            FrameMask::Pill,
            FrameMask::Rect,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            FrameMask::Rect => "Rect",
            FrameMask::RoundedRect => "Rounded",
            FrameMask::Circle => "Circle",
            FrameMask::Squircle => "Squircle",
            FrameMask::Arch => "Arch",
            FrameMask::Pill => "Pill",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ImageFit {
    #[default]
    Cover,
    Contain,
}

pub fn short_id(prefix: &str) -> String {
    let raw = Uuid::new_v4().simple().to_string();
    format!("{prefix}_{}", &raw[..8])
}

/// Parse `#RRGGBB` or `#RRGGBBAA` into `(r, g, b, a)` in `0..=255`.
pub fn parse_hex_rgba(hex: &str) -> (u8, u8, u8, u8) {
    let s = hex.trim().trim_start_matches('#');
    match s.len() {
        6 => {
            let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
            (r, g, b, 255)
        }
        8 => {
            let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
            let a = u8::from_str_radix(&s[6..8], 16).unwrap_or(255);
            (r, g, b, a)
        }
        _ => (10, 10, 10, 255),
    }
}
