//! System-styled confirmation dialog: dimmed backdrop, alert dialog, danger tone.

use super::{line_button, ui};
use crate::state::{App, Message};
use crate::theme;
use iced::widget::{Space, button, column, container, mouse_area, row, stack};
use iced::{Alignment, Color, Element, Fill, Length};
use probe_core::i18n::Key;

impl App {
    /// Wraps `base` with the confirmation dialog when one is open.
    pub(super) fn with_modal<'a>(&'a self, base: Element<'a, Message>) -> Element<'a, Message> {
        if !self.confirm_delete {
            return base;
        }
        let p = theme::palette(self.dark);
        let backdrop = mouse_area(
            container(Space::new())
                .width(Fill)
                .height(Fill)
                .style(|_t| iced::widget::container::Style {
                    background: Some(
                        Color {
                            a: 0.55,
                            ..Color::BLACK
                        }
                        .into(),
                    ),
                    ..Default::default()
                }),
        )
        .on_press(Message::CancelDelete);
        let danger = button(ui(self.tr(Key::DeleteRequest)).size(13))
            .padding([6, 14])
            .on_press(Message::DeleteRequest)
            .style(theme::button_danger(self.dark));
        let dialog = container(
            column![
                ui(self.tr(Key::DeleteTitle)).size(18).color(p.bad),
                ui(self.tr(Key::DeleteBody)).size(14),
                row![
                    Space::new().width(Length::Fill),
                    line_button(self, Key::Cancel, Message::CancelDelete),
                    danger
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            ]
            .spacing(14),
        )
        .padding(20)
        .width(420)
        .style(theme::panel(self.dark));
        stack![base, backdrop, container(dialog).center(Fill)].into()
    }
}
