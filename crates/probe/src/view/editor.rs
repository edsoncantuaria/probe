//! Toolbar (method, URL, Send) and the request editor tabs.

use super::{code, line_button, ui};
use crate::config::FONT_CODE;
use crate::state::{App, EditorTab, Message};
use crate::theme;
use iced::widget::{
    Space, button, column, container, pick_list, row, scrollable, text_editor, text_input,
};
use iced::{Alignment, Element, Fill, Length};
use probe_core::i18n::Key;
use probe_core::model::Method;

impl App {
    pub(super) fn toolbar(&self) -> Element<'_, Message> {
        let p = theme::palette(self.dark);
        let methods = pick_list(
            Method::ALL.to_vec(),
            Some(self.draft.method),
            Message::MethodChanged,
        )
        .font(FONT_CODE)
        .text_size(14)
        .padding([9, 10]);
        let url = text_input(self.tr(Key::UrlPlaceholder), &self.draft.url)
            .on_input(Message::UrlChanged)
            .on_submit(Message::Send)
            .font(FONT_CODE)
            .size(14)
            .padding([9, 10])
            .style(theme::input(self.dark));
        let ring_color = match &self.response {
            Some(r) if !self.sending => theme::status_color(self.dark, r.status),
            _ => p.dim,
        };
        let label_key = if self.sending {
            Key::Sending
        } else {
            Key::Send
        };
        let send = button(ui(self.tr(label_key)).size(14).font(crate::config::FONT_UI))
            .padding([9, 22])
            .on_press_maybe((!self.sending).then_some(Message::Send))
            .style(theme::button_send(self.dark));
        row![
            methods,
            url,
            super::ping::widget(self.ping_phase, self.sending, ring_color),
            send
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .into()
    }

    pub(super) fn editor(&self) -> Element<'_, Message> {
        let content: Element<'_, Message> = match self.tab {
            EditorTab::Headers => self.headers_tab(),
            EditorTab::Body => self.body_tab(),
            EditorTab::Variables => self.variables_tab(),
        };
        column![
            row![
                self.tab_button(EditorTab::Headers, Key::Headers),
                self.tab_button(EditorTab::Body, Key::Body),
                self.tab_button(EditorTab::Variables, Key::Variables),
                Space::new().width(Length::Fill),
                line_button(self, Key::DeleteRequest, Message::AskDelete),
            ]
            .spacing(14)
            .align_y(Alignment::Center),
            container(content)
                .padding(10)
                .width(Fill)
                .height(Fill)
                .style(theme::panel(self.dark)),
        ]
        .spacing(8)
        .into()
    }

    /// Active tab is drawn as a bracketed callout: `[ headers ]`.
    fn tab_button(&self, tab: EditorTab, key: Key) -> Element<'_, Message> {
        let text = self.tr(key).to_lowercase();
        let shown = if self.tab == tab {
            format!("[ {text} ]")
        } else {
            format!("  {text}  ")
        };
        let p = theme::palette(self.dark);
        let color = if self.tab == tab { p.text } else { p.dim };
        button(code(shown).size(13).color(color))
            .padding([2, 4])
            .on_press(Message::EditorTab(tab))
            .style(theme::button_tab(self.dark))
            .into()
    }

    fn headers_tab(&self) -> Element<'_, Message> {
        let mut rows = column![].spacing(6);
        for (i, header) in self.draft.headers.iter().enumerate() {
            rows = rows.push(
                row![
                    text_input(self.tr(Key::HeaderName), &header.name)
                        .on_input(move |t| Message::HeaderName(i, t))
                        .font(FONT_CODE)
                        .size(13)
                        .width(Length::FillPortion(2))
                        .style(theme::input(self.dark)),
                    text_input(self.tr(Key::VarValue), &header.value)
                        .on_input(move |t| Message::HeaderValue(i, t))
                        .font(FONT_CODE)
                        .size(13)
                        .width(Length::FillPortion(5))
                        .style(theme::input(self.dark)),
                    button(ui("×").size(14))
                        .padding([4, 10])
                        .on_press(Message::HeaderRemove(i))
                        .style(theme::button_line(self.dark)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
        }
        scrollable(column![rows, line_button(self, Key::HeaderAdd, Message::HeaderAdd)].spacing(10))
            .into()
    }

    fn body_tab(&self) -> Element<'_, Message> {
        text_editor(&self.body)
            .on_action(Message::BodyAction)
            .font(FONT_CODE)
            .size(13)
            .height(Fill)
            .into()
    }
}
