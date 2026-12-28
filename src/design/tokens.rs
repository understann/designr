use gpui::{Hsla, rgb};
use std::sync::atomic::{AtomicBool, Ordering};

static DARK_MODE: AtomicBool = AtomicBool::new(false);

pub fn is_dark() -> bool {
    DARK_MODE.load(Ordering::Relaxed)
}

pub fn set_dark(dark: bool) {
    DARK_MODE.store(dark, Ordering::Relaxed);
}

pub fn toggle_dark() -> bool {
    let next = !is_dark();
    set_dark(next);
    next
}

pub fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

pub fn alpha(mut h: Hsla, a: f32) -> Hsla {
    h.a *= a;
    h
}

pub fn pick(light: u32, dark: u32) -> Hsla {
    hex(if is_dark() { dark } else { light })
}

pub fn parse_hex(s: &str) -> Hsla {
    let (r, g, b, a) = deisgnr_core::parse_hex_rgba(s);
    let mut h: Hsla = rgb(((r as u32) << 16) | ((g as u32) << 8) | (b as u32)).into();
    h.a = (a as f32) / 255.0;
    h
}

/// Quiet's Nova Neutral palette (shadcn/ui Neutral + Quiet's Craft blue accent).
pub struct Palette;

impl Palette {
    pub fn foreground() -> Hsla {
        pick(0x0a0a0a, 0xfafafa)
    }
    pub fn muted_foreground() -> Hsla {
        pick(0x737373, 0xa1a1a1)
    }
    pub fn background() -> Hsla {
        pick(0xffffff, 0x1c1c1c)
    }
    pub fn desk() -> Hsla {
        pick(0xf4f4f5, 0x141414)
    }
    pub fn sidebar_tint() -> Hsla {
        if is_dark() {
            alpha(hex(0x1c1c1c), 0.72)
        } else {
            alpha(hex(0xf5f5f5), 0.68)
        }
    }
    pub fn popover() -> Hsla {
        pick(0xffffff, 0x262626)
    }
    pub fn card() -> Hsla {
        Self::popover()
    }
    pub fn primary() -> Hsla {
        pick(0x171717, 0xe5e5e5)
    }
    pub fn primary_foreground() -> Hsla {
        pick(0xfafafa, 0x171717)
    }
    pub fn secondary() -> Hsla {
        pick(0xf5f5f5, 0x262626)
    }
    pub fn secondary_hover() -> Hsla {
        pick(0xe7e7e7, 0x2f2f2f)
    }
    pub fn muted() -> Hsla {
        pick(0xf5f5f5, 0x262626)
    }
    pub fn accent() -> Hsla {
        pick(0xf5f5f5, 0x404040)
    }
    pub fn accent_hover() -> Hsla {
        if is_dark() {
            alpha(hex(0xffffff), 0.06)
        } else {
            Self::accent()
        }
    }
    pub fn border() -> Hsla {
        if is_dark() {
            alpha(hex(0xffffff), 0.10)
        } else {
            hex(0xe5e5e5)
        }
    }
    pub fn input() -> Hsla {
        if is_dark() {
            alpha(hex(0xffffff), 0.15)
        } else {
            hex(0xe5e5e5)
        }
    }
    pub fn selection_blue() -> Hsla {
        hex(0x3a85f7)
    }
    pub fn selection_fill() -> Hsla {
        alpha(hex(0x3a85f7), 0.14)
    }
    /// Subtle, balanced mid-slate accent for canvas hover/selection outlines, handles & snap guides
    /// (readable on both light and dark slides without distracting from the design).
    pub fn canvas_outline() -> Hsla {
        hex(0x7c8594)
    }
    pub fn destructive() -> Hsla {
        pick(0xe7000b, 0xff6467)
    }
    pub fn destructive_soft() -> Hsla {
        alpha(Self::destructive(), if is_dark() { 0.2 } else { 0.1 })
    }
    pub fn success() -> Hsla {
        pick(0x00a63e, 0x00c950)
    }
    pub fn warning() -> Hsla {
        pick(0xfe9a00, 0xffb900)
    }
}

/// Vega geometry tokens anchored to base radius R = 12.
pub mod geo {
    use gpui::{Pixels, px};

    pub const BASE_RADIUS: f32 = 12.0;
    pub fn radius_row() -> Pixels {
        px(8.0)
    }
    pub fn radius_control() -> Pixels {
        px(10.0)
    }
    pub fn radius_card() -> Pixels {
        px(16.0)
    }
    pub fn control_h() -> Pixels {
        px(34.0)
    }
    pub fn row_h() -> Pixels {
        px(32.0)
    }
    pub fn sidebar_w() -> f32 {
        244.0
    }
    pub fn ai_panel_w() -> f32 {
        364.0
    }
}

/// affectUI-inspired crisp 0.5px ring + soft distant drop shadows (exact quiet-md elevation scale).
pub mod shadow {
    use super::{alpha, hex, is_dark};
    use gpui::{BoxShadow, point, px};

    /// Main canvas plane floating over the translucent left sidebar.
    pub fn plane() -> Vec<BoxShadow> {
        let a = if is_dark() { 0.36 } else { 0.045 };
        vec![
            BoxShadow {
                color: alpha(hex(0x000000), a * 0.6),
                offset: point(px(0.), px(0.)),
                blur_radius: px(1.),
                spread_radius: px(0.),
                inset: false,
            },
            BoxShadow {
                color: alpha(hex(0x000000), a),
                offset: point(px(-1.), px(0.)),
                blur_radius: px(8.),
                spread_radius: px(0.),
                inset: false,
            },
        ]
    }

    /// Floating toolbar, popover, and contextual inspector (affectUI 0.5px ring + soft drop).
    pub fn popover() -> Vec<BoxShadow> {
        let ring = if is_dark() {
            alpha(hex(0xffffff), 0.12)
        } else {
            alpha(hex(0x000000), 0.08)
        };
        let drop = if is_dark() {
            alpha(hex(0x000000), 0.45)
        } else {
            alpha(hex(0x000000), 0.08)
        };
        vec![
            BoxShadow {
                color: ring,
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(0.5),
                inset: false,
            },
            BoxShadow {
                color: drop,
                offset: point(px(0.), px(6.)),
                blur_radius: px(20.),
                spread_radius: px(-2.),
                inset: false,
            },
        ]
    }

    /// Crisp paper elevation for the 16:9 slide stage.
    pub fn slide_paper() -> Vec<BoxShadow> {
        let ring = if is_dark() {
            alpha(hex(0xffffff), 0.10)
        } else {
            alpha(hex(0x000000), 0.07)
        };
        let drop = if is_dark() {
            alpha(hex(0x000000), 0.55)
        } else {
            alpha(hex(0x000000), 0.10)
        };
        vec![
            BoxShadow {
                color: ring,
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(0.5),
                inset: false,
            },
            BoxShadow {
                color: drop,
                offset: point(px(0.), px(12.)),
                blur_radius: px(32.),
                spread_radius: px(-6.),
                inset: false,
            },
        ]
    }

    /// Subtle control shadow (light mode only, matching quiet-md `xs()`).
    pub fn xs() -> Vec<BoxShadow> {
        if is_dark() {
            Vec::new()
        } else {
            vec![BoxShadow {
                color: alpha(hex(0x000000), 0.05),
                offset: point(px(0.), px(1.)),
                blur_radius: px(2.),
                spread_radius: px(0.),
                inset: false,
            }]
        }
    }
}
