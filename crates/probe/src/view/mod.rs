//! The window: a header, the sidebar and either the workbench or the transfer screen.

mod editor;
mod modal;
mod ping;
mod response;
mod sidebar;
mod transfer;
mod variables;

use crate::config::{FONT_CODE, FONT_UI};
use crate::state::{App, Message, Screen};
use crate::theme;
use iced::widget::{Space, button, column, container, pick_list, row, text};
use iced::{Alignment, Element, Fill, Length};
use probe_core::i18n::{Key, Lang};

pub(super) fn ui<'a>(content: impl iced::widget::text::IntoFragment<'a>) -> iced::widget::Text<'a> {
    text(content).font(FONT_UI)
}

pub(super) fn code<'a>(
    content: impl iced::widget::text::IntoFragment<'a>,
) -> iced::widget::Text<'a> {
    text(content).font(FONT_CODE)
}

/// Section label in the blueprint callout style: lowercase mono between brackets.
pub(super) fn label<'a>(app: &App, key: Key) -> iced::widget::Text<'a> {
    code(format!("[ {} ]", app.tr(key).to_lowercase()))
        .size(12)
        .color(theme::palette(app.dark).dim)
}

pub(super) fn line_button<'a>(
    app: &App,
    key: Key,
    message: Message,
) -> iced::widget::Button<'a, Message> {
    button(ui(app.tr(key)).size(13))
        .padding([6, 12])
        .on_press(message)
        .style(theme::button_line(app.dark))
}

impl App {
    pub fn view(&self) -> Element<'_, Message> {
        let body = row![self.sidebar(), self.main_area()].height(Fill);
        let page = container(column![self.header(), body])
            .width(Fill)
            .height(Fill)
            .style(theme::root(self.dark));
        self.with_modal(page.into())
    }

    pub fn title(&self) -> String {
        format!("Probe · {}", self.tr(Key::Tagline))
    }

    pub fn theme(&self) -> iced::Theme {
        theme::build_theme(self.dark)
    }

    fn header(&self) -> Element<'_, Message> {
        let p = theme::palette(self.dark);
        let theme_label = if self.dark {
            Key::ThemeDaylight
        } else {
            Key::ThemeBlueprint
        };
        let langs = pick_list(Lang::ALL.to_vec(), Some(self.lang), Message::SetLang)
            .text_size(13)
            .font(FONT_UI);
        container(
            row![
                ui("probe").font(FONT_CODE).size(22).color(p.text),
                code(self.tr(Key::Tagline)).size(12).color(p.dim),
                Space::new().width(Length::Fill),
                langs,
                line_button(self, theme_label, Message::ToggleTheme),
            ]
            .spacing(16)
            .align_y(Alignment::Center),
        )
        .padding([10, 16])
        .width(Fill)
        .style(theme::panel(self.dark))
        .into()
    }

    fn main_area(&self) -> Element<'_, Message> {
        let screen = match self.screen {
            Screen::Workbench => self.workbench(),
            Screen::Transfer => self.transfer(),
        };
        container(screen)
            .padding(16)
            .width(Fill)
            .height(Fill)
            .into()
    }

    fn workbench(&self) -> Element<'_, Message> {
        let mut layout = column![self.toolbar()].spacing(12);
        if let Some(notice) = &self.notice {
            layout = layout.push(self.notice_bar(notice));
        }
        layout
            .push(
                container(self.editor())
                    .height(Length::FillPortion(2))
                    .width(Fill),
            )
            .push(
                container(self.response_panel())
                    .height(Length::FillPortion(3))
                    .width(Fill),
            )
            .into()
    }

    fn notice_bar<'a>(&self, notice: &'a crate::state::Notice) -> Element<'a, Message> {
        let p = theme::palette(self.dark);
        let color = if notice.error { p.bad } else { p.ok };
        container(
            row![
                ui(notice.text.as_str()).size(13).color(color),
                Space::new().width(Length::Fill),
                button(ui("×").size(14))
                    .padding([0, 8])
                    .on_press(Message::DismissNotice)
                    .style(theme::button_tab(self.dark)),
            ]
            .align_y(Alignment::Center),
        )
        .padding([6, 10])
        .width(Fill)
        .style(theme::panel(self.dark))
        .into()
    }
}
