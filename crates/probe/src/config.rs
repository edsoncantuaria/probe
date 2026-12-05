use iced::Font;

pub const FONT_UI: Font = Font::with_name("Ubuntu");
pub const FONT_CODE: Font = Font::with_name("DM Mono");

pub const WINDOW_WIDTH: f32 = 1280.0;
pub const WINDOW_HEIGHT: f32 = 800.0;

pub fn embedded_fonts() -> Vec<std::borrow::Cow<'static, [u8]>> {
    vec![
        include_bytes!("../../../assets/fonts/Ubuntu-Regular.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../../assets/fonts/Ubuntu-Medium.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../../assets/fonts/Ubuntu-Bold.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../../assets/fonts/DMMono-Regular.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../../assets/fonts/DMMono-Medium.ttf")
            .as_slice()
            .into(),
    ]
}

#[cfg(test)]
pub fn test_simulator<'a, Message>(
    element: impl Into<iced::Element<'a, Message, iced::Theme, iced::Renderer>>,
) -> iced_test::Simulator<'a, Message, iced::Theme, iced::Renderer> {
    let settings = iced_test::core::Settings {
        fonts: embedded_fonts(),
        default_font: FONT_UI,
        ..iced_test::core::Settings::default()
    };
    iced_test::Simulator::with_size(
        settings,
        iced_test::core::Size::new(WINDOW_WIDTH, WINDOW_HEIGHT),
        element,
    )
}

#[cfg(test)]
mod tests {
    use super::embedded_fonts;

    /// A failed download once left HTML error pages in font folders elsewhere; fonts must be real TrueType data.
    #[test]
    fn embedded_fonts_are_truetype_files() {
        for (index, font) in embedded_fonts().iter().enumerate() {
            let magic = &font[..4];
            assert!(
                magic == [0, 1, 0, 0] || magic == b"true" || magic == b"OTTO",
                "embedded font #{index} is not a TrueType/OpenType file"
            );
        }
    }
}
