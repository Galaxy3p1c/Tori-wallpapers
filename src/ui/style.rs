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
    line: Color,
    text: Color,
    accent: Color,
    on_accent: Color,
}

fn palette(t: &cosmic::Theme) -> Palette {
    let c = t.cosmic();
    Palette {
        surface: c.primary_container_color().into(),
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

/// Opaque pill behind text fields that float over the preview.
pub fn field() -> theme::Container<'static> {
    theme::Container::custom(|t| {
        let p = palette(t);
        cosmic::widget::container::Style {
            background: Some(Background::Color(p.surface)),
            text_color: Some(p.text),
            border: Border { color: p.line, width: 1.0, radius: PILL_RADIUS.into() },
            ..Default::default()
        }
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

/// Colour of the user's chosen accent (Appearance → Accent).
pub fn accent(accent: crate::config::UiAccent) -> Color {
    let (r, g, b) = accent.rgb();
    Color::from_rgb(r, g, b)
}

/// Dark text that stays readable on every accent swatch.
const ON_ACCENT: Color = Color { r: 0.055, g: 0.10, b: 0.085, a: 1.0 };
/// Text over the wallpaper preview.
pub const ON_GLASS: Color = Color::WHITE;

/// Text colour for labels drawn over the wallpaper preview.
pub fn on_glass_text(alpha: f32) -> theme::Text {
    theme::Text::Color(with_alpha(ON_GLASS, alpha))
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::from_rgba(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

/// Sober "glass": a dark translucent surface with a hairline border.
///
/// No blur, so it costs nothing to draw. `opacity` goes up for panels that
/// hold several lines of text, which keeps them readable over bright images.
pub fn glass(opacity: f32, radius: f32) -> theme::Container<'static> {
    theme::Container::custom(move |_| cosmic::widget::container::Style {
        background: Some(Background::Color(Color::from_rgba(0.035, 0.045, 0.05, opacity))),
        text_color: Some(ON_GLASS),
        icon_color: Some(ON_GLASS),
        border: Border { color: Color::from_rgba(1.0, 1.0, 1.0, 0.12), width: 1.0, radius: radius.into() },
        shadow: Shadow { color: Color::from_rgba(0.0, 0.0, 0.0, 0.30), offset: Vector::new(0.0, 6.0), blur_radius: 18.0 },
        ..Default::default()
    })
}

/// Darkens the top and bottom of the preview so the floating controls and
/// the title stay legible on any wallpaper.
pub fn preview_scrim() -> theme::Container<'static> {
    use cosmic::iced::gradient::Linear;
    use cosmic::iced::{Gradient, Radians};
    theme::Container::custom(|_| cosmic::widget::container::Style {
        background: Some(Background::Gradient(Gradient::Linear(
            Linear::new(Radians(std::f32::consts::PI))
                .add_stop(0.0, Color::from_rgba(0.0, 0.0, 0.0, 0.45))
                .add_stop(0.22, Color::from_rgba(0.0, 0.0, 0.0, 0.0))
                .add_stop(0.50, Color::from_rgba(0.0, 0.0, 0.0, 0.0))
                .add_stop(1.0, Color::from_rgba(0.0, 0.0, 0.0, 0.78)),
        ))),
        border: Border { radius: CARD_RADIUS.into(), ..Default::default() },
        ..Default::default()
    })
}

/// Opaque backdrop behind the preview (seen while a frame is extracted).
pub fn preview_backdrop() -> theme::Container<'static> {
    theme::Container::custom(|_| cosmic::widget::container::Style {
        background: Some(Background::Color(Color::from_rgb(0.043, 0.047, 0.055))),
        text_color: Some(ON_GLASS),
        icon_color: Some(ON_GLASS),
        border: Border { radius: CARD_RADIUS.into(), ..Default::default() },
        ..Default::default()
    })
}

/// Segment of a glass segmented control: accent pill when selected.
pub fn glass_segment(selected: bool, accent: Color) -> theme::Button {
    let make = move |hover: f32| {
        if selected {
            button_style(Some(mix(accent, Color::WHITE, hover * 0.5)), ON_ACCENT, Color::TRANSPARENT, PILL_RADIUS)
        } else {
            let bg = Color::from_rgba(1.0, 1.0, 1.0, hover * 0.12);
            button_style(Some(bg), with_alpha(ON_GLASS, 0.88), Color::TRANSPARENT, PILL_RADIUS)
        }
    };
    theme::Button::Custom {
        active: Box::new(move |_, _| make(0.0)),
        disabled: Box::new(move |_| make(0.0)),
        hovered: Box::new(move |_, _| make(0.6)),
        pressed: Box::new(move |_, _| make(1.0)),
    }
}

/// Round glass icon button (pause, favourite, folder…).
pub fn glass_icon(active: bool, accent: Color) -> theme::Button {
    let make = move |hover: f32| {
        let bg = Color::from_rgba(0.035, 0.045, 0.05, 0.62 + hover * 0.2);
        let fg = if active { accent } else { ON_GLASS };
        button_style(Some(bg), fg, Color::from_rgba(1.0, 1.0, 1.0, 0.14 + hover * 0.1), PILL_RADIUS)
    };
    theme::Button::Custom {
        active: Box::new(move |_, _| make(0.0)),
        disabled: Box::new(move |_| {
            let mut s = make(0.0);
            s.text_color = Some(with_alpha(ON_GLASS, 0.35));
            s.icon_color = Some(with_alpha(ON_GLASS, 0.35));
            s
        }),
        hovered: Box::new(move |_, _| make(0.6)),
        pressed: Box::new(move |_, _| make(1.0)),
    }
}

/// Carousel thumbnail: accent ring around the one being previewed.
pub fn thumb_frame(selected: bool, accent: Color) -> theme::Button {
    let make = move |hover: f32| {
        let border = if selected { accent } else { Color::from_rgba(1.0, 1.0, 1.0, 0.10 + hover * 0.25) };
        let mut s = button_style(None, ON_GLASS, border, THUMB_RADIUS + 3.0);
        s.border_width = if selected { 2.5 } else { 1.0 };
        s
    };
    theme::Button::Custom {
        active: Box::new(move |_, _| make(0.0)),
        disabled: Box::new(move |_| make(0.0)),
        hovered: Box::new(move |_, _| make(1.0)),
        pressed: Box::new(move |_, _| make(1.0)),
    }
}

/// Accent colour swatch in the Appearance panel.
pub fn swatch(color: Color, selected: bool) -> theme::Button {
    let make = move |hover: f32| {
        let mut s = button_style(
            Some(mix(color, Color::WHITE, hover * 0.15)),
            ON_ACCENT,
            if selected { Color::WHITE } else { Color::from_rgba(1.0, 1.0, 1.0, 0.18) },
            PILL_RADIUS,
        );
        s.border_width = if selected { 2.5 } else { 1.0 };
        s
    };
    theme::Button::Custom {
        active: Box::new(move |_, _| make(0.0)),
        disabled: Box::new(move |_| make(0.0)),
        hovered: Box::new(move |_, _| make(1.0)),
        pressed: Box::new(move |_, _| make(1.0)),
    }
}

/// The main "Apply wallpaper" call to action, in the user's accent.
pub fn apply_button(accent: Color) -> theme::Button {
    let make = move |background: Color| button_style(Some(background), ON_ACCENT, Color::TRANSPARENT, PILL_RADIUS);
    theme::Button::Custom {
        active: Box::new(move |_, _| make(accent)),
        disabled: Box::new(move |_| make(with_alpha(accent, 0.45))),
        hovered: Box::new(move |_, _| make(mix(accent, Color::WHITE, 0.22))),
        pressed: Box::new(move |_, _| make(mix(accent, Color::BLACK, 0.15))),
    }
}
