//! The sonar ping next to Send: rings expand while a request is in flight and freeze,
//! colored by status, when the echo arrives. This is Probe's signature interaction.

use crate::state::Message;
use iced::mouse::Cursor;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke};
use iced::{Color, Element, Point, Rectangle, Renderer, Theme};

pub struct Ping {
    pub phase: f32,
    pub active: bool,
    pub color: Color,
}

impl canvas::Program<Message> for Ping {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let center = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let max = bounds.width.min(bounds.height) / 2.0 - 1.0;
        frame.fill(&Path::circle(center, 3.0), self.color);
        for (radius, alpha) in rings(self.phase, self.active, max) {
            frame.stroke(
                &Path::circle(center, radius),
                Stroke::default()
                    .with_color(Color {
                        a: alpha,
                        ..self.color
                    })
                    .with_width(1.5),
            );
        }
        vec![frame.into_geometry()]
    }
}

/// Radii and opacities of the rings. Idle: two fixed rings, so reduced-motion and screenshots stay still.
pub fn rings(phase: f32, active: bool, max: f32) -> Vec<(f32, f32)> {
    if !active {
        return vec![(max * 0.55, 0.9), (max, 0.5)];
    }
    (0..3)
        .map(|i| {
            let t = (phase + i as f32 / 3.0) % 1.0;
            (max * t.max(0.15), 1.0 - t)
        })
        .collect()
}

pub fn widget<'a>(phase: f32, active: bool, color: Color) -> Element<'a, Message> {
    Canvas::new(Ping {
        phase,
        active,
        color,
    })
    .width(34)
    .height(34)
    .into()
}

#[cfg(test)]
mod tests {
    use super::rings;

    #[test]
    fn idle_rings_do_not_move() {
        assert_eq!(rings(0.1, false, 16.0), rings(0.9, false, 16.0));
    }

    #[test]
    fn active_rings_expand_and_fade_within_bounds() {
        for step in 0..100 {
            for (radius, alpha) in rings(step as f32 / 100.0, true, 16.0) {
                assert!((0.0..=16.0).contains(&radius) && (0.0..=1.0).contains(&alpha));
            }
        }
        let early = rings(0.2, true, 16.0)[0];
        let late = rings(0.8, true, 16.0)[0];
        assert!(late.0 > early.0 && late.1 < early.1);
    }
}
