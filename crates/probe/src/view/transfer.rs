//! Import and export screen.

use super::{code, label, line_button, ui};
use crate::config::FONT_CODE;
use crate::state::{App, ExportKind, ImportKind, Message, Screen};
use crate::theme;
use iced::widget::{column, container, row, text_input};
use iced::{Alignment, Element, Fill};
use probe_core::i18n::Key;

impl App {
    pub(super) fn transfer(&self) -> Element<'_, Message> {
        let p = theme::palette(self.dark);
        let curl = column![
            label(self, Key::PasteCurl),
            row![
                text_input("curl https://…", &self.curl_input)
                    .on_input(Message::CurlInput)
                    .on_submit(Message::ImportCurl)
                    .font(FONT_CODE)
                    .size(13)
                    .padding(9)
                    .style(theme::input(self.dark)),
                line_button(self, Key::ImportCurlButton, Message::ImportCurl),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(8);
        let files = column![
            label(self, Key::FilePath),
            text_input("/path/to/file.json", &self.path_input)
                .on_input(Message::PathInput)
                .font(FONT_CODE)
                .size(13)
                .padding(9)
                .style(theme::input(self.dark)),
            row![
                line_button(
                    self,
                    Key::ImportPostman,
                    Message::ImportFile(ImportKind::Postman)
                ),
                line_button(
                    self,
                    Key::ImportOpenApi,
                    Message::ImportFile(ImportKind::OpenApi)
                ),
                line_button(
                    self,
                    Key::ImportProbe,
                    Message::ImportFile(ImportKind::Probe)
                ),
            ]
            .spacing(8),
        ]
        .spacing(8);
        let export = column![
            label(self, Key::Export),
            row![
                line_button(
                    self,
                    Key::ExportProbe,
                    Message::ExportFile(ExportKind::Probe)
                ),
                line_button(
                    self,
                    Key::ExportOpenApi,
                    Message::ExportFile(ExportKind::OpenApi)
                ),
            ]
            .spacing(8),
            code(self.export_dir.display().to_string())
                .size(12)
                .color(p.dim),
        ]
        .spacing(8);
        let mut layout = column![
            row![
                ui(self.tr(Key::Import)).size(22),
                line_button(self, Key::Close, Message::Navigate(Screen::Workbench))
            ]
            .spacing(16)
            .align_y(Alignment::Center),
        ]
        .spacing(14);
        if let Some(notice) = &self.notice {
            layout = layout.push(self.notice_bar(notice));
        }
        container(layout.push(curl).push(files).push(export))
            .padding(16)
            .width(Fill)
            .height(Fill)
            .style(theme::panel(self.dark))
            .into()
    }
}
