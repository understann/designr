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

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ShapeCategory {
    Lines,
    Basic,
    Polygons,
    Stars,
    Arrows,
    Flowchart,
}

impl ShapeCategory {
    pub const ALL: &'static [ShapeCategory] = &[
        ShapeCategory::Lines,
        ShapeCategory::Basic,
        ShapeCategory::Polygons,
        ShapeCategory::Stars,
        ShapeCategory::Arrows,
        ShapeCategory::Flowchart,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            ShapeCategory::Lines => "Lines",
            ShapeCategory::Basic => "Basic shapes",
            ShapeCategory::Polygons => "Polygons",
            ShapeCategory::Stars => "Stars",
            ShapeCategory::Arrows => "Arrows",
            ShapeCategory::Flowchart => "Flowchart",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum ShapeKind {
    // Lines
    Line,
    DashedLine,
    DottedLine,
    ArrowLine,
    DoubleArrowLine,
    DotEndLine,
    // Basic shapes
    #[default]
    Rect,
    RoundedRect,
    Ellipse,
    Pill,
    Triangle,
    RightTriangle,
    Diamond,
    Semicircle,
    // Polygons
    Pentagon,
    Hexagon,
    Octagon,
    Parallelogram,
    Trapezoid,
    // Stars
    Star4,
    Star5,
    Star6,
    Star8,
    Star12,
    // Arrows
    ArrowRight,
    ArrowLeft,
    ArrowUp,
    ArrowDown,
    ArrowDouble,
    ChevronRight,
    // Flowchart & Callouts
    SpeechBubble,
    FlowDecision,
    FlowCylinder,
    FlowDocument,
    Cross,
}

impl ShapeKind {
    pub const ALL: &'static [ShapeKind] = &[
        // Lines
        ShapeKind::Line,
        ShapeKind::DashedLine,
        ShapeKind::DottedLine,
        ShapeKind::ArrowLine,
        ShapeKind::DoubleArrowLine,
        ShapeKind::DotEndLine,
        // Basic shapes
        ShapeKind::Rect,
        ShapeKind::RoundedRect,
        ShapeKind::Ellipse,
        ShapeKind::Pill,
        ShapeKind::Triangle,
        ShapeKind::RightTriangle,
        ShapeKind::Diamond,
        ShapeKind::Semicircle,
        // Polygons
        ShapeKind::Pentagon,
        ShapeKind::Hexagon,
        ShapeKind::Octagon,
        ShapeKind::Parallelogram,
        ShapeKind::Trapezoid,
        // Stars
        ShapeKind::Star4,
        ShapeKind::Star5,
        ShapeKind::Star6,
        ShapeKind::Star8,
        ShapeKind::Star12,
        // Arrows
        ShapeKind::ArrowRight,
        ShapeKind::ArrowLeft,
        ShapeKind::ArrowUp,
        ShapeKind::ArrowDown,
        ShapeKind::ArrowDouble,
        ShapeKind::ChevronRight,
        // Flowchart & Callouts
        ShapeKind::SpeechBubble,
        ShapeKind::FlowDecision,
        ShapeKind::FlowCylinder,
        ShapeKind::FlowDocument,
        ShapeKind::Cross,
    ];

    pub const FEATURED: &'static [ShapeKind] = &[
        ShapeKind::RoundedRect,
        ShapeKind::Ellipse,
        ShapeKind::Line,
        ShapeKind::ArrowLine,
        ShapeKind::Triangle,
        ShapeKind::Star5,
    ];

    pub fn all() -> &'static [ShapeKind] {
        Self::ALL
    }

    pub fn by_category(cat: ShapeCategory) -> Vec<ShapeKind> {
        Self::ALL
            .iter()
            .copied()
            .filter(|s| s.category() == cat)
            .collect()
    }

    pub const fn category(self) -> ShapeCategory {
        match self {
            ShapeKind::Line
            | ShapeKind::DashedLine
            | ShapeKind::DottedLine
            | ShapeKind::ArrowLine
            | ShapeKind::DoubleArrowLine
            | ShapeKind::DotEndLine => ShapeCategory::Lines,

            ShapeKind::Rect
            | ShapeKind::RoundedRect
            | ShapeKind::Ellipse
            | ShapeKind::Pill
            | ShapeKind::Triangle
            | ShapeKind::RightTriangle
            | ShapeKind::Diamond
            | ShapeKind::Semicircle => ShapeCategory::Basic,

            ShapeKind::Pentagon
            | ShapeKind::Hexagon
            | ShapeKind::Octagon
            | ShapeKind::Parallelogram
            | ShapeKind::Trapezoid => ShapeCategory::Polygons,

            ShapeKind::Star4
            | ShapeKind::Star5
            | ShapeKind::Star6
            | ShapeKind::Star8
            | ShapeKind::Star12 => ShapeCategory::Stars,

            ShapeKind::ArrowRight
            | ShapeKind::ArrowLeft
            | ShapeKind::ArrowUp
            | ShapeKind::ArrowDown
            | ShapeKind::ArrowDouble
            | ShapeKind::ChevronRight => ShapeCategory::Arrows,

            ShapeKind::SpeechBubble
            | ShapeKind::FlowDecision
            | ShapeKind::FlowCylinder
            | ShapeKind::FlowDocument
            | ShapeKind::Cross => ShapeCategory::Flowchart,
        }
    }

    pub const fn slug(self) -> &'static str {
        match self {
            ShapeKind::Line => "line",
            ShapeKind::DashedLine => "dashed_line",
            ShapeKind::DottedLine => "dotted_line",
            ShapeKind::ArrowLine => "arrow_line",
            ShapeKind::DoubleArrowLine => "double_arrow_line",
            ShapeKind::DotEndLine => "dot_end_line",
            ShapeKind::Rect => "rect",
            ShapeKind::RoundedRect => "rounded_rect",
            ShapeKind::Ellipse => "ellipse",
            ShapeKind::Pill => "pill",
            ShapeKind::Triangle => "triangle",
            ShapeKind::RightTriangle => "right_triangle",
            ShapeKind::Diamond => "diamond",
            ShapeKind::Semicircle => "semicircle",
            ShapeKind::Pentagon => "pentagon",
            ShapeKind::Hexagon => "hexagon",
            ShapeKind::Octagon => "octagon",
            ShapeKind::Parallelogram => "parallelogram",
            ShapeKind::Trapezoid => "trapezoid",
            ShapeKind::Star4 => "star4",
            ShapeKind::Star5 => "star5",
            ShapeKind::Star6 => "star6",
            ShapeKind::Star8 => "star8",
            ShapeKind::Star12 => "star12",
            ShapeKind::ArrowRight => "arrow_right",
            ShapeKind::ArrowLeft => "arrow_left",
            ShapeKind::ArrowUp => "arrow_up",
            ShapeKind::ArrowDown => "arrow_down",
            ShapeKind::ArrowDouble => "arrow_double",
            ShapeKind::ChevronRight => "chevron_right",
            ShapeKind::SpeechBubble => "speech_bubble",
            ShapeKind::FlowDecision => "flow_decision",
            ShapeKind::FlowCylinder => "flow_cylinder",
            ShapeKind::FlowDocument => "flow_document",
            ShapeKind::Cross => "cross",
        }
    }

    pub fn from_slug(slug: &str) -> Option<ShapeKind> {
        Self::ALL.iter().copied().find(|s| s.slug() == slug)
    }

    pub const fn label(self) -> &'static str {
        match self {
            ShapeKind::Line => "Line",
            ShapeKind::DashedLine => "Dashed Line",
            ShapeKind::DottedLine => "Dotted Line",
            ShapeKind::ArrowLine => "Arrow Line",
            ShapeKind::DoubleArrowLine => "Double Arrow",
            ShapeKind::DotEndLine => "Connector Line",
            ShapeKind::Rect => "Square",
            ShapeKind::RoundedRect => "Rounded Square",
            ShapeKind::Ellipse => "Circle",
            ShapeKind::Pill => "Pill",
            ShapeKind::Triangle => "Triangle",
            ShapeKind::RightTriangle => "Right Triangle",
            ShapeKind::Diamond => "Diamond",
            ShapeKind::Semicircle => "Semicircle",
            ShapeKind::Pentagon => "Pentagon",
            ShapeKind::Hexagon => "Hexagon",
            ShapeKind::Octagon => "Octagon",
            ShapeKind::Parallelogram => "Parallelogram",
            ShapeKind::Trapezoid => "Trapezoid",
            ShapeKind::Star4 => "4-Point Star",
            ShapeKind::Star5 => "5-Point Star",
            ShapeKind::Star6 => "6-Point Star",
            ShapeKind::Star8 => "8-Point Burst",
            ShapeKind::Star12 => "12-Point Seal",
            ShapeKind::ArrowRight => "Right Arrow",
            ShapeKind::ArrowLeft => "Left Arrow",
            ShapeKind::ArrowUp => "Up Arrow",
            ShapeKind::ArrowDown => "Down Arrow",
            ShapeKind::ArrowDouble => "Two-Way Arrow",
            ShapeKind::ChevronRight => "Chevron",
            ShapeKind::SpeechBubble => "Speech Bubble",
            ShapeKind::FlowDecision => "Decision",
            ShapeKind::FlowCylinder => "Database",
            ShapeKind::FlowDocument => "Document",
            ShapeKind::Cross => "Plus / Cross",
        }
    }

    pub const fn keywords(self) -> &'static [&'static str] {
        match self {
            ShapeKind::Line => &["line", "divider", "rule", "stroke"],
            ShapeKind::DashedLine => &["line", "dashed", "divider", "separator"],
            ShapeKind::DottedLine => &["line", "dotted", "divider", "dots"],
            ShapeKind::ArrowLine => &["line", "arrow", "pointer", "connector"],
            ShapeKind::DoubleArrowLine => &["line", "arrow", "double", "bidirectional"],
            ShapeKind::DotEndLine => &["line", "dot", "connector", "node"],
            ShapeKind::Rect => &["square", "rectangle", "box", "card", "basic"],
            ShapeKind::RoundedRect => &["rounded", "square", "rectangle", "card", "box"],
            ShapeKind::Ellipse => &["circle", "oval", "ellipse", "round", "dot"],
            ShapeKind::Pill => &["pill", "capsule", "button", "stadium", "rounded"],
            ShapeKind::Triangle => &["triangle", "pyramid", "cone", "delta", "basic"],
            ShapeKind::RightTriangle => &["triangle", "right", "corner", "wedge"],
            ShapeKind::Diamond => &["diamond", "rhombus", "gem", "basic"],
            ShapeKind::Semicircle => &["semicircle", "half", "dome", "arc"],
            ShapeKind::Pentagon => &["pentagon", "polygon", "5-sided"],
            ShapeKind::Hexagon => &["hexagon", "polygon", "6-sided", "honeycomb"],
            ShapeKind::Octagon => &["octagon", "polygon", "8-sided", "stop"],
            ShapeKind::Parallelogram => &["parallelogram", "polygon", "slant", "skew"],
            ShapeKind::Trapezoid => &["trapezoid", "polygon", "funnel"],
            ShapeKind::Star4 => &["star", "sparkle", "4-point", "glint"],
            ShapeKind::Star5 => &["star", "5-point", "rating", "favorite"],
            ShapeKind::Star6 => &["star", "6-point", "hexagram", "burst"],
            ShapeKind::Star8 => &["star", "8-point", "burst", "badge", "seal"],
            ShapeKind::Star12 => &["star", "12-point", "seal", "sunburst", "sticker"],
            ShapeKind::ArrowRight => &["arrow", "right", "next", "forward", "direction"],
            ShapeKind::ArrowLeft => &["arrow", "left", "back", "previous", "direction"],
            ShapeKind::ArrowUp => &["arrow", "up", "increase", "growth", "direction"],
            ShapeKind::ArrowDown => &["arrow", "down", "decrease", "drop", "direction"],
            ShapeKind::ArrowDouble => &["arrow", "double", "both", "swap", "two-way"],
            ShapeKind::ChevronRight => &["chevron", "arrow", "step", "process", "banner"],
            ShapeKind::SpeechBubble => &["speech", "bubble", "callout", "chat", "quote"],
            ShapeKind::FlowDecision => &["flowchart", "decision", "diamond", "branch"],
            ShapeKind::FlowCylinder => &["flowchart", "database", "cylinder", "storage"],
            ShapeKind::FlowDocument => &["flowchart", "document", "page", "file", "wave"],
            ShapeKind::Cross => &["plus", "cross", "add", "medical", "symbol"],
        }
    }

    pub const fn default_size(self) -> (f32, f32) {
        match self {
            ShapeKind::Line
            | ShapeKind::DashedLine
            | ShapeKind::DottedLine
            | ShapeKind::ArrowLine
            | ShapeKind::DoubleArrowLine
            | ShapeKind::DotEndLine => (560.0, 40.0),
            ShapeKind::Pill => (360.0, 120.0),
            ShapeKind::Semicircle => (320.0, 170.0),
            ShapeKind::ArrowRight
            | ShapeKind::ArrowLeft
            | ShapeKind::ArrowDouble
            | ShapeKind::ChevronRight => (340.0, 160.0),
            ShapeKind::ArrowUp | ShapeKind::ArrowDown => (160.0, 320.0),
            ShapeKind::SpeechBubble => (360.0, 260.0),
            ShapeKind::FlowCylinder | ShapeKind::FlowDocument => (260.0, 220.0),
            _ => (280.0, 280.0),
        }
    }

    pub const fn is_line_like(self) -> bool {
        matches!(
            self,
            ShapeKind::Line
                | ShapeKind::DashedLine
                | ShapeKind::DottedLine
                | ShapeKind::ArrowLine
                | ShapeKind::DoubleArrowLine
                | ShapeKind::DotEndLine
        )
    }

    pub fn matches_query(self, query: &str) -> bool {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        self.label().to_ascii_lowercase().contains(&q)
            || self.category().label().to_ascii_lowercase().contains(&q)
            || self.keywords().iter().any(|kw| kw.contains(&q))
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FrameCategory {
    Basic,
    FilmAndPhoto,
    Devices,
    PaperAndOrganic,
}

impl FrameCategory {
    pub const ALL: &'static [FrameCategory] = &[
        FrameCategory::Basic,
        FrameCategory::FilmAndPhoto,
        FrameCategory::Devices,
        FrameCategory::PaperAndOrganic,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            FrameCategory::Basic => "Basic shapes",
            FrameCategory::FilmAndPhoto => "Film and photo",
            FrameCategory::Devices => "Devices",
            FrameCategory::PaperAndOrganic => "Paper & organic",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum FrameMask {
    // Basic shapes
    Rect,
    #[default]
    RoundedRect,
    Circle,
    Squircle,
    Arch,
    Pill,
    Triangle,
    Hexagon,
    Diamond,
    Star,
    // Film and photo
    Polaroid,
    FilmStrip,
    Postcard,
    // Devices
    Phone,
    Monitor,
    Tablet,
    Laptop,
    // Paper & Organic
    TornPaper,
    Flower,
    BlobSoft,
    BlobWave,
}

impl FrameMask {
    pub const ALL: &'static [FrameMask] = &[
        // Basic shapes
        FrameMask::Rect,
        FrameMask::RoundedRect,
        FrameMask::Circle,
        FrameMask::Squircle,
        FrameMask::Arch,
        FrameMask::Pill,
        FrameMask::Triangle,
        FrameMask::Hexagon,
        FrameMask::Diamond,
        FrameMask::Star,
        // Film and photo
        FrameMask::Polaroid,
        FrameMask::FilmStrip,
        FrameMask::Postcard,
        // Devices
        FrameMask::Phone,
        FrameMask::Monitor,
        FrameMask::Tablet,
        FrameMask::Laptop,
        // Paper & Organic
        FrameMask::TornPaper,
        FrameMask::Flower,
        FrameMask::BlobSoft,
        FrameMask::BlobWave,
    ];

    pub const FEATURED: &'static [FrameMask] = &[
        FrameMask::RoundedRect,
        FrameMask::Circle,
        FrameMask::Polaroid,
        FrameMask::Phone,
    ];

    pub fn all() -> &'static [FrameMask] {
        Self::ALL
    }

    pub fn by_category(cat: FrameCategory) -> Vec<FrameMask> {
        Self::ALL
            .iter()
            .copied()
            .filter(|m| m.category() == cat)
            .collect()
    }

    pub const fn category(self) -> FrameCategory {
        match self {
            FrameMask::Rect
            | FrameMask::RoundedRect
            | FrameMask::Circle
            | FrameMask::Squircle
            | FrameMask::Arch
            | FrameMask::Pill
            | FrameMask::Triangle
            | FrameMask::Hexagon
            | FrameMask::Diamond
            | FrameMask::Star => FrameCategory::Basic,

            FrameMask::Polaroid | FrameMask::FilmStrip | FrameMask::Postcard => {
                FrameCategory::FilmAndPhoto
            }

            FrameMask::Phone | FrameMask::Monitor | FrameMask::Tablet | FrameMask::Laptop => {
                FrameCategory::Devices
            }

            FrameMask::TornPaper
            | FrameMask::Flower
            | FrameMask::BlobSoft
            | FrameMask::BlobWave => FrameCategory::PaperAndOrganic,
        }
    }

    pub const fn slug(self) -> &'static str {
        match self {
            FrameMask::Rect => "rect",
            FrameMask::RoundedRect => "rounded_rect",
            FrameMask::Circle => "circle",
            FrameMask::Squircle => "squircle",
            FrameMask::Arch => "arch",
            FrameMask::Pill => "pill",
            FrameMask::Triangle => "triangle",
            FrameMask::Hexagon => "hexagon",
            FrameMask::Diamond => "diamond",
            FrameMask::Star => "star",
            FrameMask::Polaroid => "polaroid",
            FrameMask::FilmStrip => "film_strip",
            FrameMask::Postcard => "postcard",
            FrameMask::Phone => "phone",
            FrameMask::Monitor => "monitor",
            FrameMask::Tablet => "tablet",
            FrameMask::Laptop => "laptop",
            FrameMask::TornPaper => "torn_paper",
            FrameMask::Flower => "flower",
            FrameMask::BlobSoft => "blob_soft",
            FrameMask::BlobWave => "blob_wave",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            FrameMask::Rect => "Square",
            FrameMask::RoundedRect => "Rounded",
            FrameMask::Circle => "Circle",
            FrameMask::Squircle => "Squircle",
            FrameMask::Arch => "Arch",
            FrameMask::Pill => "Pill",
            FrameMask::Triangle => "Triangle",
            FrameMask::Hexagon => "Hexagon",
            FrameMask::Diamond => "Diamond",
            FrameMask::Star => "Star",
            FrameMask::Polaroid => "Polaroid",
            FrameMask::FilmStrip => "Film Strip",
            FrameMask::Postcard => "Postcard",
            FrameMask::Phone => "Phone",
            FrameMask::Monitor => "Monitor",
            FrameMask::Tablet => "Tablet",
            FrameMask::Laptop => "Laptop",
            FrameMask::TornPaper => "Torn Paper",
            FrameMask::Flower => "Flower",
            FrameMask::BlobSoft => "Soft Blob",
            FrameMask::BlobWave => "Organic Blob",
        }
    }

    pub const fn keywords(self) -> &'static [&'static str] {
        match self {
            FrameMask::Rect => &["square", "rectangle", "box", "basic", "frame"],
            FrameMask::RoundedRect => &["rounded", "square", "card", "basic", "frame"],
            FrameMask::Circle => &["circle", "round", "avatar", "profile", "basic"],
            FrameMask::Squircle => &["squircle", "ios", "app", "rounded"],
            FrameMask::Arch => &["arch", "window", "door", "editorial"],
            FrameMask::Pill => &["pill", "capsule", "oval", "stadium"],
            FrameMask::Triangle => &["triangle", "pyramid", "basic"],
            FrameMask::Hexagon => &["hexagon", "polygon", "honeycomb"],
            FrameMask::Diamond => &["diamond", "rhombus", "gem"],
            FrameMask::Star => &["star", "sparkle", "badge"],
            FrameMask::Polaroid => &["polaroid", "photo", "instant", "film", "camera"],
            FrameMask::FilmStrip => &["film", "strip", "cinema", "movie", "photo"],
            FrameMask::Postcard => &["postcard", "photo", "border", "gallery", "print"],
            FrameMask::Phone => &["phone", "iphone", "mobile", "smartphone", "device", "mockup"],
            FrameMask::Monitor => &["monitor", "desktop", "imac", "screen", "device", "mockup"],
            FrameMask::Tablet => &["tablet", "ipad", "screen", "device", "mockup"],
            FrameMask::Laptop => &["laptop", "macbook", "computer", "device", "mockup"],
            FrameMask::TornPaper => &["paper", "torn", "ripped", "collage", "scrapbook"],
            FrameMask::Flower => &["flower", "scallop", "bloom", "petal", "organic"],
            FrameMask::BlobSoft => &["blob", "organic", "abstract", "splash", "fluid"],
            FrameMask::BlobWave => &["blob", "wave", "organic", "abstract", "pebble"],
        }
    }

    pub const fn default_size(self) -> (f32, f32) {
        match self {
            FrameMask::Circle | FrameMask::Squircle | FrameMask::Hexagon | FrameMask::Diamond | FrameMask::Star | FrameMask::Flower => (460.0, 460.0),
            FrameMask::Arch => (500.0, 640.0),
            FrameMask::Pill => (680.0, 340.0),
            FrameMask::Triangle => (500.0, 440.0),
            FrameMask::Polaroid => (460.0, 560.0),
            FrameMask::FilmStrip => (680.0, 260.0),
            FrameMask::Postcard => (640.0, 460.0),
            FrameMask::Phone => (340.0, 680.0),
            FrameMask::Monitor => (720.0, 520.0),
            FrameMask::Tablet => (480.0, 640.0),
            FrameMask::Laptop => (760.0, 480.0),
            FrameMask::TornPaper => (640.0, 460.0),
            FrameMask::BlobSoft | FrameMask::BlobWave => (520.0, 460.0),
            FrameMask::Rect | FrameMask::RoundedRect => (640.0, 480.0),
        }
    }

    pub fn matches_query(self, query: &str) -> bool {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        self.label().to_ascii_lowercase().contains(&q)
            || self.category().label().to_ascii_lowercase().contains(&q)
            || self.keywords().iter().any(|kw| kw.contains(&q))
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
