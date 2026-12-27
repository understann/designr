use crate::model::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesignFormat {
    Slides,
    InstagramPost,
    Square,
    Custom,
}

impl DesignFormat {
    pub fn presets() -> &'static [DesignFormat] {
        &[
            DesignFormat::Slides,
            DesignFormat::InstagramPost,
            DesignFormat::Square,
        ]
    }

    pub fn all() -> &'static [DesignFormat] {
        &[
            DesignFormat::Slides,
            DesignFormat::InstagramPost,
            DesignFormat::Square,
            DesignFormat::Custom,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            DesignFormat::Slides => "Slides",
            DesignFormat::InstagramPost => "Instagram Post",
            DesignFormat::Square => "Square",
            DesignFormat::Custom => "Custom Size",
        }
    }

    pub fn default_dimensions(self) -> (f32, f32) {
        match self {
            DesignFormat::Slides => (1920.0, 1080.0),
            DesignFormat::InstagramPost => (1080.0, 1350.0),
            DesignFormat::Square => (1080.0, 1080.0),
            DesignFormat::Custom => (1920.0, 1080.0),
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            DesignFormat::Slides => "1920 × 1080 · 16:9",
            DesignFormat::InstagramPost => "1080 × 1350 · 4:5",
            DesignFormat::Square => "1080 × 1080 · 1:1",
            DesignFormat::Custom => "Enter width & height px",
        }
    }
}

/// Build a clean, validated deck at any custom pixel dimensions (`width × height`).
pub fn build_sized_deck(title: impl Into<String>, width: f32, height: f32) -> Deck {
    let w = width.clamp(200.0, 8192.0);
    let h = height.clamp(200.0, 8192.0);
    let pad = (w.min(h) * 0.08).round();
    let title_str = title.into();

    let mut slide = Slide::blank("01 · Cover");
    let font_size = (w.min(h) * 0.068).clamp(32.0, 84.0).round();
    let mut heading = Element::new_text(
        "Headline",
        "Start designing.",
        pad,
        (h * 0.14).round(),
        (w - pad * 2.0).max(120.0),
        (font_size * 2.2).round(),
    );
    if let ElementKind::Text {
        font_size: fs,
        font_weight,
        ..
    } = &mut heading.kind
    {
        *fs = font_size;
        *font_weight = 700;
    }

    let frame_y = (h * 0.36).round();
    let frame_h = (h - frame_y - pad).max(120.0);
    let frame = Element::new_image_frame(
        "Hero Frame",
        FrameMask::RoundedRect,
        pad,
        frame_y,
        (w - pad * 2.0).max(120.0),
        frame_h,
    );

    slide.elements.push(heading);
    slide.elements.push(frame);

    Deck {
        schema_version: SCHEMA_VERSION,
        title: title_str,
        width: w,
        height: h,
        theme: DeckTheme::default(),
        slides: vec![slide],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeckTemplate {
    Blank,
    EditorialStarter,
    BentoPitch,
    MinimalDark,
}

impl DeckTemplate {
    pub fn all() -> &'static [DeckTemplate] {
        &[
            DeckTemplate::Blank,
            DeckTemplate::EditorialStarter,
            DeckTemplate::BentoPitch,
            DeckTemplate::MinimalDark,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            DeckTemplate::Blank => "Blank 16:9",
            DeckTemplate::EditorialStarter => "Editorial Deck",
            DeckTemplate::BentoPitch => "Bento Pitch",
            DeckTemplate::MinimalDark => "Minimal Dark",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            DeckTemplate::Blank => "Clean white canvas",
            DeckTemplate::EditorialStarter => "Arch & Circle frames",
            DeckTemplate::BentoPitch => "Metrics & product grid",
            DeckTemplate::MinimalDark => "High-contrast executive",
        }
    }

    pub fn build(self, title: impl Into<String>) -> Deck {
        let title = title.into();
        match self {
            DeckTemplate::Blank => {
                let mut slide = Slide::blank("01 · Slide");
                slide.elements.push(Element::new_text(
                    "Title",
                    "Untitled presentation",
                    160.0,
                    430.0,
                    1600.0,
                    140.0,
                ));
                if let ElementKind::Text {
                    font_size,
                    font_weight,
                    align,
                    ..
                } = &mut slide.elements[0].kind
                {
                    *font_size = 76.0;
                    *font_weight = 700;
                    *align = TextAlign::Center;
                }
                Deck {
                    schema_version: SCHEMA_VERSION,
                    title,
                    width: DEFAULT_SLIDE_WIDTH,
                    height: DEFAULT_SLIDE_HEIGHT,
                    theme: DeckTheme::default(),
                    slides: vec![slide],
                }
            }
            DeckTemplate::EditorialStarter => {
                let mut d = starter_deck();
                d.title = title;
                d
            }
            DeckTemplate::BentoPitch => {
                let mut d = starter_deck();
                d.title = title;
                // Lead with the Bento metrics slide first
                if d.slides.len() >= 3 {
                    d.slides.swap(0, 2);
                }
                d
            }
            DeckTemplate::MinimalDark => {
                let slide1 = Slide {
                    id: short_id("slide"),
                    name: "01 · Cover".into(),
                    background: Fill::Solid {
                        color: "#171717".into(),
                    },
                    notes: String::new(),
                    elements: vec![
                        Element {
                            id: short_id("bdg"),
                            name: "Kicker".into(),
                            x: 112.0,
                            y: 136.0,
                            w: 240.0,
                            h: 44.0,
                            rotation: 0.0,
                            opacity: 1.0,
                            locked: false,
                            visible: true,
                            kind: ElementKind::Badge {
                                label: "EXECUTIVE BRIEF".into(),
                                bg: "#262626".into(),
                                fg: "#E5E5E5".into(),
                                border: "#404040".into(),
                                radius: 22.0,
                            },
                        },
                        Element {
                            id: short_id("txt"),
                            name: "Display Title".into(),
                            x: 112.0,
                            y: 236.0,
                            w: 1120.0,
                            h: 280.0,
                            rotation: 0.0,
                            opacity: 1.0,
                            locked: false,
                            visible: true,
                            kind: ElementKind::Text {
                                content: "Clarity at scale.\nBuilt for what's next.".into(),
                                font_family: "SF Pro Display".into(),
                                font_size: 92.0,
                                font_weight: 700,
                                color: "#FAFAFA".into(),
                                align: TextAlign::Left,
                                line_height: 1.08,
                                letter_spacing: -2.0,
                            },
                        },
                        Element {
                            id: short_id("txt"),
                            name: "Subtitle".into(),
                            x: 112.0,
                            y: 560.0,
                            w: 820.0,
                            h: 140.0,
                            rotation: 0.0,
                            opacity: 1.0,
                            locked: false,
                            visible: true,
                            kind: ElementKind::Text {
                                content: "High-contrast dark presentation template crafted for product launches, board reviews, and keynote decks.".into(),
                                font_family: "SF Pro Text".into(),
                                font_size: 30.0,
                                font_weight: 400,
                                color: "#A1A1A1".into(),
                                align: TextAlign::Left,
                                line_height: 1.45,
                                letter_spacing: 0.0,
                            },
                        },
                        Element {
                            id: short_id("frame"),
                            name: "Hero Frame".into(),
                            x: 1220.0,
                            y: 120.0,
                            w: 588.0,
                            h: 840.0,
                            rotation: 0.0,
                            opacity: 1.0,
                            locked: false,
                            visible: true,
                            kind: ElementKind::ImageFrame {
                                mask: FrameMask::RoundedRect,
                                src: None,
                                fit: ImageFit::Cover,
                                focal_x: 0.5,
                                focal_y: 0.5,
                                zoom: 1.0,
                                corner_radius: 28.0,
                                border: Some(Stroke {
                                    color: "#404040".into(),
                                    width: 2.0,
                                }),
                                placeholder_label: "Drop dark editorial visual".into(),
                            },
                        },
                    ],
                };
                Deck {
                    schema_version: SCHEMA_VERSION,
                    title,
                    width: DEFAULT_SLIDE_WIDTH,
                    height: DEFAULT_SLIDE_HEIGHT,
                    theme: DeckTheme {
                        background: "#171717".into(),
                        surface: "#262626".into(),
                        foreground: "#FAFAFA".into(),
                        muted_foreground: "#A1A1A1".into(),
                        accent: "#3A85F7".into(),
                        border: "#404040".into(),
                        heading_font: "SF Pro Display".into(),
                        body_font: "SF Pro Text".into(),
                    },
                    slides: vec![slide1],
                }
            }
        }
    }
}

/// A refined 3-slide starter presentation showcasing Canva-style Image Frames,
/// clean Nova Neutral editorial typography, and AI + human co-editing structure.
pub fn starter_deck() -> Deck {
    let slide1 = Slide {
        id: "slide_hero".into(),
        name: "01 · Cover".into(),
        background: Fill::LinearGradient {
            from: "#FFFFFF".into(),
            to: "#F5F5F5".into(),
            angle_deg: 135.0,
        },
        notes: "Opening hero slide — ask your AI CLI to restyle or populate with your story.".into(),
        elements: vec![
            Element {
                id: "hero_badge".into(),
                name: "Eyebrow Badge".into(),
                x: 112.0,
                y: 132.0,
                w: 290.0,
                h: 48.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Badge {
                    label: "DESIGNED WITH DESIGNR".into(),
                    bg: "#F0F5FE".into(),
                    fg: "#003FA1".into(),
                    border: "#BEDBFF".into(),
                    radius: 24.0,
                },
            },
            Element {
                id: "hero_title".into(),
                name: "Hero Title".into(),
                x: 112.0,
                y: 224.0,
                w: 920.0,
                h: 340.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "Quiet precision.\nAI speed, human\ncraft.".into(),
                    font_family: "SF Pro Display".into(),
                    font_size: 92.0,
                    font_weight: 700,
                    color: "#0A0A0A".into(),
                    align: TextAlign::Left,
                    line_height: 1.08,
                    letter_spacing: -2.2,
                },
            },
            Element {
                id: "hero_sub".into(),
                name: "Subtitle".into(),
                x: 112.0,
                y: 604.0,
                w: 780.0,
                h: 150.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "Edit slides directly on a native 120fps canvas, or let Claude Code, Codex, or Antigravity redesign the local file beside you.".into(),
                    font_family: "SF Pro Text".into(),
                    font_size: 30.0,
                    font_weight: 400,
                    color: "#737373".into(),
                    align: TextAlign::Left,
                    line_height: 1.45,
                    letter_spacing: -0.2,
                },
            },
            Element {
                id: "hero_frame".into(),
                name: "Hero Arch Frame".into(),
                x: 1120.0,
                y: 110.0,
                w: 688.0,
                h: 860.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::ImageFrame {
                    mask: FrameMask::Arch,
                    src: None,
                    fit: ImageFit::Cover,
                    focal_x: 0.5,
                    focal_y: 0.5,
                    zoom: 1.0,
                    corner_radius: 32.0,
                    border: Some(Stroke {
                        color: "#E5E5E5".into(),
                        width: 2.0,
                    }),
                    placeholder_label: "Pick a local image for Hero Arch".into(),
                },
            },
            Element {
                id: "hero_footer".into(),
                name: "Footer Caption".into(),
                x: 112.0,
                y: 924.0,
                w: 600.0,
                h: 44.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "LOCAL-FIRST · DECK.DESIGNR.JSON · 16:9".into(),
                    font_family: "SF Mono".into(),
                    font_size: 18.0,
                    font_weight: 500,
                    color: "#737373".into(),
                    align: TextAlign::Left,
                    line_height: 1.2,
                    letter_spacing: 1.4,
                },
            },
        ],
    };

    let slide2 = Slide {
        id: "slide_editorial".into(),
        name: "02 · Visual Story".into(),
        background: Fill::Solid {
            color: "#FFFFFF".into(),
        },
        notes: "Two-column layout with Canva-style rounded image frame and portrait circle.".into(),
        elements: vec![
            Element {
                id: "ed_main_frame".into(),
                name: "Feature Photo Frame".into(),
                x: 104.0,
                y: 112.0,
                w: 940.0,
                h: 856.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::ImageFrame {
                    mask: FrameMask::RoundedRect,
                    src: None,
                    fit: ImageFit::Cover,
                    focal_x: 0.5,
                    focal_y: 0.5,
                    zoom: 1.0,
                    corner_radius: 28.0,
                    border: Some(Stroke {
                        color: "#E5E5E5".into(),
                        width: 2.0,
                    }),
                    placeholder_label: "Click Assets sidebar to place image".into(),
                },
            },
            Element {
                id: "ed_kicker".into(),
                name: "Section Kicker".into(),
                x: 1128.0,
                y: 148.0,
                w: 220.0,
                h: 44.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Badge {
                    label: "01 / FRAMES".into(),
                    bg: "#F5F5F5".into(),
                    fg: "#171717".into(),
                    border: "#E5E5E5".into(),
                    radius: 22.0,
                },
            },
            Element {
                id: "ed_heading".into(),
                name: "Section Heading".into(),
                x: 1128.0,
                y: 230.0,
                w: 680.0,
                h: 210.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "Drop local photos\ninto any mask.".into(),
                    font_family: "SF Pro Display".into(),
                    font_size: 68.0,
                    font_weight: 700,
                    color: "#0A0A0A".into(),
                    align: TextAlign::Left,
                    line_height: 1.12,
                    letter_spacing: -1.5,
                },
            },
            Element {
                id: "ed_body".into(),
                name: "Body Copy".into(),
                x: 1128.0,
                y: 470.0,
                w: 660.0,
                h: 210.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "Switch seamlessly between Rounded, Circle, Arch, Squircle, and Pill frames. Browse your Mac folders directly with zero cloud uploads.".into(),
                    font_family: "SF Pro Text".into(),
                    font_size: 28.0,
                    font_weight: 400,
                    color: "#737373".into(),
                    align: TextAlign::Left,
                    line_height: 1.5,
                    letter_spacing: -0.1,
                },
            },
            Element {
                id: "ed_avatar".into(),
                name: "Author Circle Frame".into(),
                x: 1128.0,
                y: 780.0,
                w: 120.0,
                h: 120.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::ImageFrame {
                    mask: FrameMask::Circle,
                    src: None,
                    fit: ImageFit::Cover,
                    focal_x: 0.5,
                    focal_y: 0.5,
                    zoom: 1.0,
                    corner_radius: 60.0,
                    border: Some(Stroke {
                        color: "#E5E5E5".into(),
                        width: 2.0,
                    }),
                    placeholder_label: "Avatar".into(),
                },
            },
            Element {
                id: "ed_author".into(),
                name: "Author Caption".into(),
                x: 1276.0,
                y: 804.0,
                w: 480.0,
                h: 84.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "Co-authored locally\nHuman + AI CLI".into(),
                    font_family: "SF Pro Text".into(),
                    font_size: 24.0,
                    font_weight: 500,
                    color: "#171717".into(),
                    align: TextAlign::Left,
                    line_height: 1.35,
                    letter_spacing: 0.0,
                },
            },
        ],
    };

    let slide3 = Slide {
        id: "slide_metrics".into(),
        name: "03 · Highlights".into(),
        background: Fill::Solid {
            color: "#FAFAFA".into(),
        },
        notes: "Three-card grid ideal for key metrics or product pillars.".into(),
        elements: vec![
            Element {
                id: "m_title".into(),
                name: "Grid Heading".into(),
                x: 112.0,
                y: 108.0,
                w: 1100.0,
                h: 100.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "Built for people & agents together.".into(),
                    font_family: "SF Pro Display".into(),
                    font_size: 64.0,
                    font_weight: 700,
                    color: "#0A0A0A".into(),
                    align: TextAlign::Left,
                    line_height: 1.15,
                    letter_spacing: -1.4,
                },
            },
            Element {
                id: "m_card_1".into(),
                name: "Card 1".into(),
                x: 112.0,
                y: 280.0,
                w: 530.0,
                h: 640.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Shape {
                    shape: ShapeKind::Rect,
                    fill: Fill::Solid {
                        color: "#FFFFFF".into(),
                    },
                    stroke: Some(Stroke {
                        color: "#E5E5E5".into(),
                        width: 1.5,
                    }),
                    corner_radius: 24.0,
                },
            },
            Element {
                id: "m_card_1_num".into(),
                name: "Metric 1 Value".into(),
                x: 160.0,
                y: 344.0,
                w: 430.0,
                h: 110.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "120fps".into(),
                    font_family: "SF Pro Display".into(),
                    font_size: 80.0,
                    font_weight: 700,
                    color: "#0A0A0A".into(),
                    align: TextAlign::Left,
                    line_height: 1.0,
                    letter_spacing: -2.0,
                },
            },
            Element {
                id: "m_card_1_desc".into(),
                name: "Metric 1 Desc".into(),
                x: 160.0,
                y: 484.0,
                w: 430.0,
                h: 220.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "Native Rust + GPUI canvas with macOS vibrancy and quiet-md spring motion.".into(),
                    font_family: "SF Pro Text".into(),
                    font_size: 28.0,
                    font_weight: 400,
                    color: "#737373".into(),
                    align: TextAlign::Left,
                    line_height: 1.45,
                    letter_spacing: 0.0,
                },
            },
            Element {
                id: "m_card_2".into(),
                name: "Card 2".into(),
                x: 695.0,
                y: 280.0,
                w: 530.0,
                h: 640.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Shape {
                    shape: ShapeKind::Rect,
                    fill: Fill::Solid {
                        color: "#FFFFFF".into(),
                    },
                    stroke: Some(Stroke {
                        color: "#E5E5E5".into(),
                        width: 1.5,
                    }),
                    corner_radius: 24.0,
                },
            },
            Element {
                id: "m_card_2_num".into(),
                name: "Metric 2 Value".into(),
                x: 743.0,
                y: 344.0,
                w: 430.0,
                h: 110.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "Any CLI".into(),
                    font_family: "SF Pro Display".into(),
                    font_size: 80.0,
                    font_weight: 700,
                    color: "#3A85F7".into(),
                    align: TextAlign::Left,
                    line_height: 1.0,
                    letter_spacing: -2.0,
                },
            },
            Element {
                id: "m_card_2_desc".into(),
                name: "Metric 2 Desc".into(),
                x: 743.0,
                y: 484.0,
                w: 430.0,
                h: 220.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "Pair with Claude Code, Codex, or Antigravity CLI right inside the side drawer.".into(),
                    font_family: "SF Pro Text".into(),
                    font_size: 28.0,
                    font_weight: 400,
                    color: "#737373".into(),
                    align: TextAlign::Left,
                    line_height: 1.45,
                    letter_spacing: 0.0,
                },
            },
            Element {
                id: "m_card_3".into(),
                name: "Card 3".into(),
                x: 1278.0,
                y: 280.0,
                w: 530.0,
                h: 640.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Shape {
                    shape: ShapeKind::Rect,
                    fill: Fill::Solid {
                        color: "#171717".into(),
                    },
                    stroke: None,
                    corner_radius: 24.0,
                },
            },
            Element {
                id: "m_card_3_num".into(),
                name: "Metric 3 Value".into(),
                x: 1326.0,
                y: 344.0,
                w: 430.0,
                h: 110.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "100%".into(),
                    font_family: "SF Pro Display".into(),
                    font_size: 80.0,
                    font_weight: 700,
                    color: "#FAFAFA".into(),
                    align: TextAlign::Left,
                    line_height: 1.0,
                    letter_spacing: -2.0,
                },
            },
            Element {
                id: "m_card_3_desc".into(),
                name: "Metric 3 Desc".into(),
                x: 1326.0,
                y: 484.0,
                w: 430.0,
                h: 220.0,
                rotation: 0.0,
                opacity: 1.0,
                locked: false,
                visible: true,
                kind: ElementKind::Text {
                    content: "Plain local files you own forever. Instant PNG & PDF export at full resolution.".into(),
                    font_family: "SF Pro Text".into(),
                    font_size: 28.0,
                    font_weight: 400,
                    color: "#A1A1A1".into(),
                    align: TextAlign::Left,
                    line_height: 1.45,
                    letter_spacing: 0.0,
                },
            },
        ],
    };

    Deck {
        schema_version: SCHEMA_VERSION,
        title: "Welcome to designr".into(),
        width: DEFAULT_SLIDE_WIDTH,
        height: DEFAULT_SLIDE_HEIGHT,
        theme: DeckTheme::default(),
        slides: vec![slide1, slide2, slide3],
    }
}
