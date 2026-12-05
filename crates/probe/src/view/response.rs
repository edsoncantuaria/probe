//! The response panel: status chip, timing, body and headers.

use super::{code, line_button, ui};
use crate::config::FONT_CODE;
use crate::state::{App, Message, ResponseTab};
use crate::theme;
use iced::widget::{Space, button, column, container, row, scrollable, text_editor};
use iced::{Alignment, Element, Fill, Length};
use probe_core::i18n::Key;
use probe_core::model::Response;

/// `1.2 KB`-style size for the status line.
pub fn human_size(bytes: usize) -> String {
    match bytes {
        0..=1023 => format!("{bytes} B"),
        1024..=1_048_575 => format!("{:.1} KB", bytes as f64 / 1024.0),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
    }
}

impl App {
    pub(super) fn response_panel(&self) -> Element<'_, Message> {
        let p = theme::palette(self.dark);
        let inner: Element<'_, Message> = match &self.response {
            None => container(ui(self.tr(Key::NoResponse)).size(14).color(p.dim))
                .center(Fill)
                .into(),
            Some(response) => column![self.response_head(response), self.response_body(response)]
                .spacing(10)
                .into(),
        };
        container(inner)
            .padding(10)
            .width(Fill)
            .height(Fill)
            .style(theme::panel(self.dark))
            .into()
    }

    fn response_head<'a>(&'a self, response: &'a Response) -> Element<'a, Message> {
        let p = theme::palette(self.dark);
        let color = theme::status_color(self.dark, response.status);
        let chip = container(code(format!("{} {}", response.status, response.reason)).size(13))
            .padding([3, 10])
            .style(theme::chip(color, p.bg));
        row![
            chip,
            code(format!(
                "{} {} ms",
                self.tr(Key::Time).to_lowercase(),
                response.elapsed_ms
            ))
            .size(12)
            .color(p.dim),
            code(format!(
                "{} {}",
                self.tr(Key::Size).to_lowercase(),
                human_size(response.body.len())
            ))
            .size(12)
            .color(p.dim),
            Space::new().width(Length::Fill),
            self.response_tab_button(ResponseTab::Body, Key::Body),
            self.response_tab_button(ResponseTab::Headers, Key::Headers),
            line_button(self, Key::CopyCurl, Message::CopyCurl),
            line_button(self, Key::ExportTest, Message::ExportTest),
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .into()
    }

    fn response_tab_button(&self, tab: ResponseTab, key: Key) -> Element<'_, Message> {
        let p = theme::palette(self.dark);
        let text = self.tr(key).to_lowercase();
        let (shown, color) = if self.response_tab == tab {
            (format!("[ {text} ]"), p.text)
        } else {
            (format!("  {text}  "), p.dim)
        };
        button(code(shown).size(13).color(color))
            .padding([2, 4])
            .on_press(Message::ResponseTab(tab))
            .style(theme::button_tab(self.dark))
            .into()
    }

    fn response_body<'a>(&'a self, response: &'a Response) -> Element<'a, Message> {
        match self.response_tab {
            ResponseTab::Body => text_editor(&self.response_view)
                .on_action(Message::ResponseAction)
                .font(FONT_CODE)
                .size(13)
                .height(Fill)
                .into(),
            ResponseTab::Headers => {
                let mut lines = column![].spacing(3);
                for header in &response.headers {
                    lines = lines.push(code(format!("{}: {}", header.name, header.value)).size(13));
                }
                scrollable(lines).height(Fill).into()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::human_size;

    #[test]
    fn sizes_are_human() {
        assert_eq!(human_size(12), "12 B");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(human_size(3 * 1_048_576), "3.0 MB");
    }
}
