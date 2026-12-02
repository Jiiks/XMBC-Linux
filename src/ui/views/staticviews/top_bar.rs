/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */
use iced::{
    Element, Length,
    widget::{row, text},
};

use crate::ui::uimessage::UiMessage;

pub fn top_bar<'a>() -> Element<'a, UiMessage> {
    row![
        text("Application / Window Profiles")
            .width(300)
            .align_x(text::Alignment::Center),
        text("Layers")
            .width(Length::Fill)
            .align_x(text::Alignment::Center)
    ]
    .into()
}
/*
pub fn top_bar<'a>() -> Element<'a, Message> {
    row![
        text("Application / Window Profiles")
            .width(300)
            .align_x(text::Alignment::Center)
            .font(FONT_NOTO_BOLD),
        text("Layers")
            .width(Length::Fill)
            .align_x(text::Alignment::Center)
            .font(FONT_NOTO_BOLD)
    ]
    .into()
}
*/
