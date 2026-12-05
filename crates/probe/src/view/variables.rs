//! The environment's variables. Secret values are masked and live in the OS keychain.

use super::{code, line_button, ui};
use crate::config::FONT_CODE;
use crate::state::{App, Message};
use crate::theme;
use iced::widget::{button, column, row, scrollable, text_input};
use iced::{Alignment, Element, Length};
use probe_core::i18n::Key;
use probe_core::model::Variable;
use probe_core::vault::mask;

impl App {
    pub(super) fn variables_tab(&self) -> Element<'_, Message> {
        let p = theme::palette(self.dark);
        let mut rows = column![].spacing(8);
        if let Some(env) = self.ws.environment() {
            rows = rows.push(code(env.name.clone()).size(12).color(p.dim));
            for (i, variable) in env.variables.iter().enumerate() {
                rows = rows.push(self.variable_row(i, variable));
            }
        }
        scrollable(column![rows, line_button(self, Key::VarAdd, Message::VarAdd)].spacing(10))
            .into()
    }

    fn variable_row<'a>(&'a self, index: usize, variable: &'a Variable) -> Element<'a, Message> {
        let p = theme::palette(self.dark);
        let name = text_input(self.tr(Key::VarName), &variable.name)
            .on_input(move |t| Message::VarName(index, t))
            .font(FONT_CODE)
            .size(13)
            .width(Length::FillPortion(2))
            .style(theme::input(self.dark));
        let value: Element<'_, Message> = if variable.secret {
            row![
                code(mask(&variable.value)).size(13).color(p.dim),
                ui(self.tr(Key::SecretInKeychain)).size(12).color(p.dim),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .width(Length::FillPortion(5))
            .into()
        } else {
            text_input(self.tr(Key::VarValue), &variable.value)
                .on_input(move |t| Message::VarValue(index, t))
                .font(FONT_CODE)
                .size(13)
                .width(Length::FillPortion(5))
                .style(theme::input(self.dark))
                .into()
        };
        let toggle = button(
            code(format!(
                "{} {}",
                if variable.secret { "[x]" } else { "[ ]" },
                self.tr(Key::VarSecret)
            ))
            .size(12),
        )
        .padding([5, 8])
        .on_press(Message::VarSecretToggle(index))
        .style(theme::button_line(self.dark));
        let mut line = row![name, value, toggle]
            .spacing(8)
            .align_y(Alignment::Center);
        if variable.secret {
            line = line.push(self.secret_entry(index));
        }
        line = line.push(
            button(ui("×").size(14))
                .padding([4, 10])
                .on_press(Message::VarRemove(index))
                .style(theme::button_line(self.dark)),
        );
        line.into()
    }

    fn secret_entry(&self, index: usize) -> Element<'_, Message> {
        let mut entry = row![].spacing(6).align_y(Alignment::Center);
        if self.secret_target == Some(index) {
            entry = entry.push(
                text_input(self.tr(Key::SecretPlaceholder), &self.secret_input)
                    .on_input(Message::SecretInput)
                    .on_submit(Message::SecretSet(index))
                    .secure(true)
                    .font(FONT_CODE)
                    .size(13)
                    .width(180)
                    .style(theme::input(self.dark)),
            );
        }
        entry
            .push(line_button(self, Key::SecretSet, Message::SecretSet(index)))
            .into()
    }
}
