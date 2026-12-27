use crate::design::tokens::{Palette, geo, shadow};
use gpui::{Div, InteractiveElement, ParentElement, Stateful, Styled, div, px};

/// Quiet-styled pill/button surface following Vega geometry (`rounded-md` = 10px, crisp borders).
pub fn ghost_button(id: impl Into<gpui::ElementId>, label: impl Into<String>, active: bool) -> Stateful<Div> {
    let bg = if active {
        Palette::accent()
    } else {
        gpui::transparent_black()
    };
    div()
        .id(id)
        .h(px(30.0))
        .px(px(10.0))
        .rounded(geo::radius_row())
        .bg(bg)
        .text_color(Palette::foreground())
        .text_size(px(12.5))
        .font_weight(if active {
            gpui::FontWeight::MEDIUM
        } else {
            gpui::FontWeight::NORMAL
        })
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.0))
        .cursor_pointer()
        .hover(|s| s.bg(Palette::accent_hover()))
        .child(label.into())
}

pub fn primary_button(id: impl Into<gpui::ElementId>, label: impl Into<String>) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(30.0))
        .px(px(12.0))
        .rounded(geo::radius_row())
        .bg(Palette::primary())
        .text_color(Palette::primary_foreground())
        .text_size(px(12.5))
        .font_weight(gpui::FontWeight::MEDIUM)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.0))
        .cursor_pointer()
        .shadow(shadow::xs())
        .hover(|s| s.opacity(0.88))
        .child(label.into())
}

pub fn outline_button(id: impl Into<gpui::ElementId>, label: impl Into<String>) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(30.0))
        .px(px(10.0))
        .rounded(geo::radius_row())
        .bg(Palette::popover())
        .border_1()
        .border_color(Palette::input())
        .text_color(Palette::foreground())
        .text_size(px(12.5))
        .font_weight(gpui::FontWeight::MEDIUM)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.0))
        .cursor_pointer()
        .shadow(shadow::xs())
        .hover(|s| s.bg(Palette::secondary()))
        .child(label.into())
}

pub fn chip(label: impl Into<String>, active: bool) -> Div {
    div()
        .h(px(24.0))
        .px(px(9.0))
        .rounded(px(12.0))
        .bg(if active {
            Palette::selection_fill()
        } else {
            Palette::secondary()
        })
        .border_1()
        .border_color(if active {
            Palette::selection_blue()
        } else {
            Palette::border()
        })
        .text_color(if active {
            Palette::selection_blue()
        } else {
            Palette::muted_foreground()
        })
        .text_size(px(11.5))
        .font_weight(gpui::FontWeight::MEDIUM)
        .flex()
        .items_center()
        .justify_center()
        .child(label.into())
}
