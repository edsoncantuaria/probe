//! "Cyanotype" identity: a deep cobalt print with white lines (Blueprint) and its daylight twin.
//! Square panels with a hairline, bracketed tab callouts and one capsule button: Send.

use iced::border::Radius;
use iced::widget::button::{Status as ButtonStatus, Style as ButtonStyle};
use iced::widget::container::Style as ContainerStyle;
use iced::widget::text_input::{Status as InputStatus, Style as InputStyle};
use iced::{Background, Border, Color, Shadow, Theme};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub panel: Color,
    pub line: Color,
    pub text: Color,
    pub dim: Color,
    pub accent: Color,
    pub ok: Color,
    pub warn: Color,
    pub bad: Color,
}

fn hex(value: &str) -> Color {
    let v = value.trim_start_matches('#');
    let channel = |i: usize| u8::from_str_radix(&v[i..i + 2], 16).unwrap_or(0);
    Color::from_rgb8(channel(0), channel(2), channel(4))
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: hex("#0B2A63"),
            panel: hex("#0F3478"),
            line: hex("#6E9AE8"),
            text: hex("#EEF5FF"),
            dim: hex("#B4CBF2"),
            accent: hex("#FFFFFF"),
            ok: hex("#8CF2C8"),
            warn: hex("#FFD27A"),
            bad: hex("#FFA3A3"),
        }
    } else {
        Palette {
            bg: hex("#F3F7FF"),
            panel: hex("#E3ECFB"),
            line: hex("#7F9FD6"),
            text: hex("#0B2A63"),
            dim: hex("#3C5A94"),
            accent: hex("#0B2A63"),
            ok: hex("#0B6B4A"),
            warn: hex("#8A5300"),
            bad: hex("#A3151F"),
        }
    }
}

pub fn build_theme(dark: bool) -> Theme {
    let p = palette(dark);
    Theme::custom(
        "probe".to_string(),
        iced::theme::Palette {
            background: p.bg,
            text: p.text,
            primary: p.accent,
            success: p.ok,
            danger: p.bad,
            warning: p.warn,
        },
    )
}

fn radius(value: f32) -> Radius {
    Radius::from(value)
}

fn button(bg: Option<Color>, text: Color, border: Color, width: f32, corner: f32) -> ButtonStyle {
    ButtonStyle {
        background: bg.map(Background::Color),
        text_color: text,
        border: Border {
            color: border,
            width,
            radius: radius(corner),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// The capsule: filled with the print color, label in the paper color.
pub fn button_send(dark: bool) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle {
    let p = palette(dark);
    move |_t, status| match status {
        ButtonStatus::Active | ButtonStatus::Pressed => {
            button(Some(p.accent), p.bg, p.accent, 1.0, 20.0)
        }
        ButtonStatus::Hovered => button(Some(p.text), p.bg, p.text, 2.0, 20.0),
        ButtonStatus::Disabled => button(Some(p.panel), p.dim, p.line, 1.0, 20.0),
    }
}

/// Square, hairline button for secondary actions.
pub fn button_line(dark: bool) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle {
    let p = palette(dark);
    move |_t, status| match status {
        ButtonStatus::Active => button(None, p.text, p.line, 1.0, 2.0),
        ButtonStatus::Hovered | ButtonStatus::Pressed => {
            button(Some(p.panel), p.text, p.text, 1.0, 2.0)
        }
        ButtonStatus::Disabled => button(None, p.dim, p.line, 1.0, 2.0),
    }
}

pub fn button_danger(dark: bool) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle {
    let p = palette(dark);
    move |_t, status| match status {
        ButtonStatus::Active => button(None, p.bad, p.bad, 1.0, 2.0),
        _ => button(Some(p.bad), p.bg, p.bad, 1.0, 2.0),
    }
}

/// Text-only tab, drawn as a bracketed callout by the view; the active one is bold white.
pub fn button_tab(dark: bool) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle {
    let p = palette(dark);
    move |_t, status| match status {
        ButtonStatus::Hovered | ButtonStatus::Pressed => {
            button(None, p.text, Color::TRANSPARENT, 0.0, 0.0)
        }
        _ => button(None, p.dim, Color::TRANSPARENT, 0.0, 0.0),
    }
}

/// Row in the sidebar lists; the selected one gets a full hairline frame.
pub fn button_row(dark: bool, selected: bool) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle {
    let p = palette(dark);
    move |_t, status| {
        let border = if selected { p.text } else { Color::TRANSPARENT };
        let bg = match (selected, status) {
            (true, _) => Some(p.panel),
            (false, ButtonStatus::Hovered | ButtonStatus::Pressed) => Some(p.panel),
            _ => None,
        };
        button(bg, p.text, border, 1.0, 0.0)
    }
}

pub fn input(dark: bool) -> impl Fn(&Theme, InputStatus) -> InputStyle {
    let p = palette(dark);
    move |_t, status| {
        let (color, width) = match status {
            InputStatus::Focused { .. } => (p.text, 2.0),
            InputStatus::Hovered => (p.dim, 1.0),
            _ => (p.line, 1.0),
        };
        InputStyle {
            background: Background::Color(p.bg),
            border: Border {
                color,
                width,
                radius: radius(0.0),
            },
            icon: p.dim,
            placeholder: p.dim,
            value: p.text,
            selection: p.line,
        }
    }
}

pub fn panel(dark: bool) -> impl Fn(&Theme) -> ContainerStyle {
    let p = palette(dark);
    move |_t| ContainerStyle {
        background: Some(Background::Color(p.panel)),
        text_color: Some(p.text),
        border: Border {
            color: p.line,
            width: 1.0,
            radius: radius(0.0),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn root(dark: bool) -> impl Fn(&Theme) -> ContainerStyle {
    let p = palette(dark);
    move |_t| ContainerStyle {
        background: Some(Background::Color(p.bg)),
        text_color: Some(p.text),
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Filled chip used for the response status.
pub fn chip(color: Color, text: Color) -> impl Fn(&Theme) -> ContainerStyle {
    move |_t| ContainerStyle {
        background: Some(Background::Color(color)),
        text_color: Some(text),
        border: Border {
            color,
            width: 1.0,
            radius: radius(10.0),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn status_color(dark: bool, status: u16) -> Color {
    let p = palette(dark);
    match status {
        200..=299 => p.ok,
        300..=399 | 100..=199 => p.warn,
        _ => p.bad,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color) -> f32 {
        let f = |v: f32| {
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
    }

    fn ratio(a: Color, b: Color) -> f32 {
        let (hi, lo) = (
            luminance(a).max(luminance(b)),
            luminance(a).min(luminance(b)),
        );
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn text_pairs_meet_wcag_aa_in_both_themes() {
        for dark in [true, false] {
            let p = palette(dark);
            let pairs = [
                ("text/bg", p.text, p.bg),
                ("text/panel", p.text, p.panel),
                ("dim/bg", p.dim, p.bg),
                ("dim/panel", p.dim, p.panel),
                ("send label", p.bg, p.accent),
                ("ok/bg", p.ok, p.bg),
                ("warn/bg", p.warn, p.bg),
                ("bad/bg", p.bad, p.bg),
                ("ok/panel", p.ok, p.panel),
                ("bad/panel", p.bad, p.panel),
                ("warn/panel", p.warn, p.panel),
            ];
            for (name, fg, bg) in pairs {
                assert!(
                    ratio(fg, bg) >= 4.5,
                    "dark={dark} {name}: {:.2}",
                    ratio(fg, bg)
                );
            }
        }
    }

    #[test]
    fn chip_labels_are_readable_on_every_status_color() {
        for dark in [true, false] {
            let p = palette(dark);
            for status in [200, 301, 404, 503] {
                let c = status_color(dark, status);
                assert!(
                    ratio(c, p.bg).max(ratio(c, p.text)) >= 4.5,
                    "dark={dark} status={status}"
                );
            }
        }
    }
}
