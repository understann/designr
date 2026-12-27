//! Quiet-inspired motion primitives:
//! - Popovers & menus: 100ms fade + 8px directional slide on CSS `ease` (`cubic-bezier(.25,.1,.25,1)`)
//! - Sidebar & AI drawer slide: 180ms cubic ease-out (`1 - (1 - k)^3`), reversible mid-flight
//! - Hover/selection springs: `HOVER_IN (1100, 66)`, `HOVER_OUT (300, 35)`, `HOVER_SWITCH (2500, 100)`
//! - Respects macOS `accessibilityDisplayShouldReduceMotion`

use std::time::Duration;
use web_time::Instant;

pub const MENU_DURATION: Duration = Duration::from_millis(100);
pub const TIP_DURATION: Duration = Duration::from_millis(150);
pub const TOAST_DURATION: Duration = Duration::from_millis(400);
pub const SIDEBAR_SLIDE: Duration = Duration::from_millis(180);
pub const SLIDE_OFFSET_PX: f32 = 8.0;

pub const HOVER_IN: (f32, f32) = (1100.0, 66.0);
pub const HOVER_OUT: (f32, f32) = (300.0, 35.0);
pub const HOVER_SWITCH: (f32, f32) = (2500.0, 100.0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

/// CSS `ease` (`cubic-bezier(0.25, 0.1, 0.25, 1.0)`), matching `quiet-md`'s `motion::ease`.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let (x1, y1, x2, y2) = (0.25, 0.1, 0.25, 1.0);
    let b = |a: f32, b: f32, s: f32| {
        3.0 * a * s * (1.0 - s) * (1.0 - s) + 3.0 * b * s * s * (1.0 - s) + s * s * s
    };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let m = (lo + hi) / 2.0;
        if b(x1, x2, m) < t {
            lo = m;
        } else {
            hi = m;
        }
    }
    b(y1, y2, (lo + hi) / 2.0)
}

/// Reversible 180ms cubic ease-out slide for sidebars and drawers (from `quiet-md/src/sidebar_slide.rs`).
#[derive(Clone, Copy, Debug)]
pub struct SidebarSlide {
    pub open: bool,
    pub from: f32,
    pub since: Instant,
}

impl SidebarSlide {
    pub fn settled(open: bool) -> Self {
        Self {
            open,
            from: if open { 1.0 } else { 0.0 },
            since: Instant::now() - SIDEBAR_SLIDE,
        }
    }

    pub fn toggle(&mut self) {
        let current = self.progress(Instant::now());
        self.open = !self.open;
        self.from = current;
        self.since = Instant::now();
    }

    pub fn set_open(&mut self, open: bool) {
        if self.open == open {
            return;
        }
        self.toggle();
    }

    /// Fraction visible in `0.0..=1.0`.
    pub fn progress(&self, now: Instant) -> f32 {
        if reduce_motion() {
            return if self.open { 1.0 } else { 0.0 };
        }
        let elapsed = now.saturating_duration_since(self.since);
        if elapsed >= SIDEBAR_SLIDE {
            return if self.open { 1.0 } else { 0.0 };
        }
        let k = elapsed.as_secs_f32() / SIDEBAR_SLIDE.as_secs_f32();
        let e = 1.0 - (1.0 - k).powi(3);
        let target = if self.open { 1.0 } else { 0.0 };
        (self.from + (target - self.from) * e).clamp(0.0, 1.0)
    }

    pub fn is_animating(&self, now: Instant) -> bool {
        !reduce_motion() && now.saturating_duration_since(self.since) < SIDEBAR_SLIDE
    }
}

/// Smooth enter animation (`100ms` fade + `8px` slide).
#[derive(Clone, Copy, Debug)]
pub struct EnterAnim {
    pub since: Instant,
    pub duration: Duration,
    pub side: Side,
}

impl EnterAnim {
    pub fn start(side: Side) -> Self {
        Self {
            since: Instant::now(),
            duration: MENU_DURATION,
            side,
        }
    }

    pub fn progress(&self, now: Instant) -> f32 {
        if reduce_motion() {
            return 1.0;
        }
        let elapsed = now.saturating_duration_since(self.since);
        if elapsed >= self.duration {
            1.0
        } else {
            ease(elapsed.as_secs_f32() / self.duration.as_secs_f32())
        }
    }

    pub fn offset_px(&self, now: Instant) -> (f32, f32) {
        let rem = (1.0 - self.progress(now)) * SLIDE_OFFSET_PX;
        match self.side {
            Side::Bottom => (0.0, -rem),
            Side::Top => (0.0, rem),
            Side::Right => (-rem, 0.0),
            Side::Left => (rem, 0.0),
        }
    }
}

/// Critically/lightly damped 1D spring (matching `quiet-md`'s `motion::Fade` integrator).
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub p: f32,
    pub v: f32,
    pub to: f32,
    pub k: f32,
    pub c: f32,
}

impl Spring {
    pub const fn new(initial: f32, k: f32, c: f32) -> Self {
        Self {
            p: initial,
            v: 0.0,
            to: initial,
            k,
            c,
        }
    }

    pub fn set_target(&mut self, to: f32, (k, c): (f32, f32)) {
        self.to = to;
        self.k = k;
        self.c = c;
    }

    pub fn step(&mut self, dt: f32) -> bool {
        if reduce_motion() {
            self.p = self.to;
            self.v = 0.0;
            return false;
        }
        if self.p == self.to && self.v == 0.0 {
            return false;
        }
        let dt = dt.clamp(0.0, 0.05);
        for _ in 0..4 {
            self.v += (self.k * (self.to - self.p) - self.c * self.v) * dt / 4.0;
            self.p += self.v * dt / 4.0;
        }
        if (self.p - self.to).abs() < 0.002 && self.v.abs() < 0.02 {
            self.p = self.to;
            self.v = 0.0;
            false
        } else {
            true
        }
    }

    pub fn unit(&self) -> f32 {
        self.p.clamp(0.0, 1.0)
    }
}

/// Query macOS `NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion`.
pub fn reduce_motion() -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        use objc::runtime::{BOOL, Class, NO, Object};
        use objc::{msg_send, sel, sel_impl};
        let Some(c) = Class::get("NSWorkspace") else {
            return false;
        };
        let ws: *mut Object = msg_send![c, sharedWorkspace];
        let on: BOOL = msg_send![ws, accessibilityDisplayShouldReduceMotion];
        on != NO
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ease_is_monotonic_and_bounded() {
        assert!((ease(0.0) - 0.0).abs() < 1e-4);
        assert!((ease(1.0) - 1.0).abs() < 1e-4);
        let mut prev = 0.0;
        for i in 1..=20 {
            let cur = ease(i as f32 / 20.0);
            assert!(cur >= prev);
            prev = cur;
        }
    }

    #[test]
    fn sidebar_slide_reverses_smoothly_without_jump() {
        let mut s = SidebarSlide::settled(false);
        s.toggle();
        let mid = s.since + Duration::from_millis(90);
        let p_before = s.progress(mid);
        if reduce_motion() {
            assert!((p_before - 1.0).abs() < 1e-4);
            return;
        }
        assert!(p_before > 0.0 && p_before < 1.0);
        s.open = false;
        s.from = p_before;
        s.since = mid;
        assert!((s.progress(mid) - p_before).abs() < 1e-4);
    }

    #[test]
    fn spring_converges_to_target() {
        let mut sp = Spring::new(0.0, HOVER_IN.0, HOVER_IN.1);
        sp.set_target(1.0, HOVER_IN);
        for _ in 0..120 {
            if !sp.step(1.0 / 120.0) {
                break;
            }
        }
        assert!((sp.unit() - 1.0).abs() < 0.01);
    }
}
