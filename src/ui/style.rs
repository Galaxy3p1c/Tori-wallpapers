//! Tori's visual building blocks: cards, chips, badges and the playback bar.
//!
//! Every colour is read from the active theme, so the same styles look right
//! with Tori's brand theme (black #0B0A0F + purple #8B5CF6) and with the
//! user's COSMIC theme, in dark and light mode.

use cosmic::iced::{Background, Border, Color, Shadow, Vector};
use cosmic::theme;
use cosmic::widget::button;

/// Corner radius of cards and the playback bar.
pub const CARD_RADIUS: f32 = 16.0;
/// Corner radius of thumbnails inside cards.
pub const THUMB_RADIUS: f32 = 12.0;
/// Fully rounded ends for chips and badges.
pub const PILL_RADIUS: f32 = 999.0;

struct Palette {
    surface: Color,
    surface_hi: Color,
    line: Color,
    text: Color,
    accent: Color,
    on_accent: Color,
}

fn palette(t: &cosmic::Theme) -> Palette {
    let c = t.cosmic();
    Palette {
        surface: c.primary_container_color().into(),
        surface_hi: c.primary_component_color().into(),
        line: c.primary_container_divider().into(),
        text: c.on_primary_container_color().into(),
        accent: c.accent_color().into(),
        on_accent: c.on_accent_color().into(),
    }
}

fn with_alpha(mut c: Color, a: f32) -> Color {
    c.a = a;
    c
}

/// Secondary text: the theme's text colour at reduced opacity.
pub fn muted_text() -> theme::Text {
    let c: Color = theme::active().cosmic().on_bg_color().into();
    theme::Text::Color(with_alpha(c, 0.62))
}

/// Wallpaper card. The active wallpaper gets a purple border and glow.
pub fn card(active: bool) -> theme::Container<'static> {
    theme::Container::custom(move |t| {
        let p = palette(t);
        cosmic::widget::container::Style {
            background: Some(Background::Color(p.surface)),
            text_color: Some(p.text),
            border: Border {
                color: if active { p.accent } else { p.line },
                width: if active { 2.0 } else { 1.0 },
                radius: CARD_RADIUS.into(),
            },
            shadow: if active {
                Shadow { color: with_alpha(p.accent, 0.35), offset: Vector::new(0.0, 6.0), blur_radius: 22.0 }
            } else {
                Shadow { color: Color::from_rgba(0.0, 0.0, 0.0, 0.25), offset: Vector::new(0.0, 4.0), blur_radius: 14.0 }
            },
            ..Default::default()
        }
    })
}

/// Floating panel used by the playback bar and banners.
pub fn panel() -> theme::Container<'static> {
    theme::Container::custom(|t| {
        let p = palette(t);
        cosmic::widget::container::Style {
            background: Some(Background::Color(p.surface)),
            text_color: Some(p.text),
            border: Border { color: p.line, width: 1.0, radius: (CARD_RADIUS + 2.0).into() },
            shadow: Shadow { color: Color::from_rgba(0.0, 0.0, 0.0, 0.35), offset: Vector::new(0.0, 8.0), blur_radius: 24.0 },
            ..Default::default()
        }
    })
}

/// Small label over a thumbnail ("Vídeo", "Imagen").
pub fn badge() -> theme::Container<'static> {
    theme::Container::custom(|_| cosmic::widget::container::Style {
        background: Some(Background::Color(Color::from_rgba(0.043, 0.039, 0.059, 0.78))),
        text_color: Some(Color::WHITE),
        icon_color: Some(Color::WHITE),
        border: Border { radius: PILL_RADIUS.into(), ..Default::default() },
        ..Default::default()
    })
}

/// Purple label for highlighted states ("Activo", wallpaper count).
pub fn badge_accent(soft: bool) -> theme::Container<'static> {
    theme::Container::custom(move |t| {
        let p = palette(t);
        let (bg, fg) = if soft { (with_alpha(p.accent, 0.18), p.accent) } else { (p.accent, p.on_accent) };
        cosmic::widget::container::Style {
            background: Some(Background::Color(bg)),
            text_color: Some(fg),
            icon_color: Some(fg),
            border: Border { radius: PILL_RADIUS.into(), ..Default::default() },
            ..Default::default()
        }
    })
}

fn button_style(bg: Option<Color>, fg: Color, border: Color, radius: f32) -> button::Style {
    let mut s = button::Style::new();
    s.background = bg.map(Background::Color);
    s.text_color = Some(fg);
    s.icon_color = Some(fg);
    s.border_radius = radius.into();
    s.border_width = if border.a > 0.0 { 1.0 } else { 0.0 };
    s.border_color = border;
    s
}

/// Filter chip. Selected chips are solid purple; the rest are quiet.
pub fn chip(selected: bool) -> theme::Button {
    theme::Button::Custom {
        active: Box::new(move |_, t| {
            let p = palette(t);
            if selected {
                button_style(Some(p.accent), p.on_accent, Color::TRANSPARENT, PILL_RADIUS)
            } else {
                button_style(Some(p.surface), with_alpha(p.text, 0.8), p.line, PILL_RADIUS)
            }
        }),
        disabled: Box::new(|t| {
            let p = palette(t);
            button_style(Some(p.surface), with_alpha(p.text, 0.4), p.line, PILL_RADIUS)
        }),
        hovered: Box::new(move |_, t| {
            let p = palette(t);
            if selected {
                button_style(Some(p.accent), p.on_accent, Color::TRANSPARENT, PILL_RADIUS)
            } else {
                button_style(Some(p.surface_hi), p.text, p.accent, PILL_RADIUS)
            }
        }),
        pressed: Box::new(|_, t| {
            let p = palette(t);
            button_style(Some(with_alpha(p.accent, 0.8)), p.on_accent, Color::TRANSPARENT, PILL_RADIUS)
        }),
    }
}

/// Round translucent button laid over a thumbnail (favourite, remove).
/// `on` tints the icon purple, e.g. for a wallpaper already in favourites.
pub fn overlay_button(on: bool) -> theme::Button {
    let make = move |hover: bool, t: &cosmic::Theme| {
        let p = palette(t);
        let bg = if hover { Color::from_rgba(0.043, 0.039, 0.059, 0.92) } else { Color::from_rgba(0.043, 0.039, 0.059, 0.66) };
        let fg = if on { p.accent } else { Color::WHITE };
        button_style(Some(bg), fg, Color::TRANSPARENT, PILL_RADIUS)
    };
    theme::Button::Custom {
        active: Box::new(move |_, t| make(false, t)),
        disabled: Box::new(move |t| make(false, t)),
        hovered: Box::new(move |_, t| make(true, t)),
        pressed: Box::new(move |_, t| make(true, t)),
    }
}

/// Big circular purple play/pause button of the playback bar.
pub fn play_button() -> theme::Button {
    let make = |alpha: f32, t: &cosmic::Theme| {
        let p = palette(t);
        button_style(Some(with_alpha(p.accent, alpha)), p.on_accent, Color::TRANSPARENT, PILL_RADIUS)
    };
    theme::Button::Custom {
        active: Box::new(move |_, t| make(1.0, t)),
        disabled: Box::new(move |t| make(0.35, t)),
        hovered: Box::new(move |_, t| make(0.88, t)),
        pressed: Box::new(move |_, t| make(0.75, t)),
    }
}

pub fn glass_bar() -> theme::Container<'static> {
    theme::Container::custom(|t| {
        let p = palette(t);
        cosmic::widget::container::Style {
            background: Some(Background::Color(with_alpha(p.surface, 0.82))),
            text_color: Some(p.text),
            border: Border { color: with_alpha(p.line, 0.65), width: 1.0, radius: CARD_RADIUS.into() },
            ..Default::default()
        }
    })
}

pub fn mint_apply() -> theme::Button {
    let make = |background: Color| {
        button_style(
            Some(background),
            Color::from_rgb(0.055, 0.10, 0.085),
            Color::TRANSPARENT,
            PILL_RADIUS,
        )
    };
    theme::Button::Custom {
        active: Box::new(move |_, _| make(Color::from_rgb(0.58, 0.90, 0.69))),
        disabled: Box::new(move |_| make(Color::from_rgb(0.46, 0.57, 0.50))),
        hovered: Box::new(move |_, _| make(Color::from_rgb(0.71, 0.96, 0.80))),
        pressed: Box::new(move |_, _| make(Color::from_rgb(0.48, 0.80, 0.59))),
    }
}
