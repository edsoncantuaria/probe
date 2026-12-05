mod actions;
mod config;
mod state;
mod theme;
mod transfer;
mod update;
mod view;

#[cfg(test)]
mod ui_tests;

use iced::{Subscription, time};
use state::{App, Message};
use std::time::Duration;

fn subscription(app: &App) -> Subscription<Message> {
    if app.sending {
        time::every(Duration::from_millis(40)).map(|_| Message::Tick)
    } else {
        Subscription::none()
    }
}

pub fn main() -> iced::Result {
    let mut app = iced::application(App::boot, App::update, App::view)
        .title(|app: &App| app.title())
        .theme(|app: &App| app.theme())
        .subscription(subscription)
        .window_size((config::WINDOW_WIDTH, config::WINDOW_HEIGHT))
        .default_font(config::FONT_UI);
    for font in config::embedded_fonts() {
        app = app.font(font);
    }
    app.run()
}
