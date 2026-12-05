//! Collections, history and the local echo server switch.

use super::{code, label, line_button, ui};
use crate::state::{App, Message, Screen};
use crate::theme;
use iced::widget::{Space, button, column, container, row, scrollable};
use iced::{Alignment, Color, Element, Fill, Length};
use probe_core::i18n::{Key, fill};
use probe_core::model::Method;

pub(super) fn method_color(dark: bool, method: Method) -> Color {
    let p = theme::palette(dark);
    match method {
        Method::Get => p.ok,
        Method::Post => p.warn,
        Method::Delete => p.bad,
        _ => p.text,
    }
}

impl App {
    pub(super) fn sidebar(&self) -> Element<'_, Message> {
        let p = theme::palette(self.dark);
        let mut list = column![].spacing(2);
        for (ci, collection) in self.ws.collections.iter().enumerate() {
            list = list.push(code(collection.name.to_uppercase()).size(11).color(p.dim));
            for (ri, request) in collection.requests.iter().enumerate() {
                list = list.push(self.request_row(ci, ri, &request.name, request.method));
            }
            list = list.push(Space::new().height(8));
        }
        let mut history = column![].spacing(2);
        if self.ws.history.is_empty() {
            history = history.push(ui(self.tr(Key::HistoryEmpty)).size(13).color(p.dim));
        }
        for (i, entry) in self.ws.history.iter().enumerate().take(8) {
            history = history.push(self.history_row(i, entry));
        }
        let content = column![
            row![
                label(self, Key::Collections),
                Space::new().width(Length::Fill),
                line_button(self, Key::NewRequest, Message::NewRequest)
            ]
            .align_y(Alignment::Center),
            scrollable(list).height(Length::FillPortion(3)),
            label(self, Key::History),
            scrollable(history).height(Length::FillPortion(2)),
            self.echo_block(),
            line_button(self, Key::Import, Message::Navigate(Screen::Transfer)),
        ]
        .spacing(10);
        container(content)
            .padding(14)
            .width(300)
            .height(Fill)
            .style(theme::panel(self.dark))
            .into()
    }

    fn request_row(
        &self,
        ci: usize,
        ri: usize,
        name: &str,
        method: Method,
    ) -> Element<'_, Message> {
        let selected = self.selected == Some((ci, ri));
        let color = method_color(self.dark, method);
        let content = row![
            code(method.as_str()).size(11).color(color).width(52),
            ui(name.to_owned())
                .size(13)
                .wrapping(iced::widget::text::Wrapping::None),
        ]
        .align_y(Alignment::Center);
        button(content)
            .width(Fill)
            .padding([5, 8])
            .on_press(Message::SelectRequest(ci, ri))
            .style(theme::button_row(self.dark, selected))
            .into()
    }

    fn history_row<'a>(
        &self,
        index: usize,
        entry: &'a probe_core::store::HistoryEntry,
    ) -> Element<'a, Message> {
        let p = theme::palette(self.dark);
        let color = theme::status_color(self.dark, entry.status);
        let content = row![
            code(entry.status.to_string())
                .size(11)
                .color(color)
                .width(34),
            code(entry.request.method.as_str())
                .size(11)
                .color(p.dim)
                .width(52),
            ui(entry.request.name.clone())
                .size(13)
                .wrapping(iced::widget::text::Wrapping::None),
        ]
        .align_y(Alignment::Center);
        button(content)
            .width(Fill)
            .padding([4, 8])
            .on_press(Message::SelectHistory(index))
            .style(theme::button_row(self.dark, false))
            .into()
    }

    fn echo_block(&self) -> Element<'_, Message> {
        let p = theme::palette(self.dark);
        let (key, hint) = match &self.echo {
            Some(server) => (
                Key::EchoStop,
                fill(
                    self.tr(Key::EchoRunning),
                    &[("addr", &server.addr.to_string())],
                ),
            ),
            None => (Key::EchoStart, self.tr(Key::EchoHint).to_owned()),
        };
        column![
            line_button(self, key, Message::EchoToggle),
            ui(hint).size(12).color(p.dim),
        ]
        .spacing(6)
        .into()
    }
}
