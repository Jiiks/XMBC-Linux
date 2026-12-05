/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::{
    Element,
    widget::{button, column as col, row, text},
};

use crate::{
    Profile,
    ui::uimessage::{EditProfileViewMessage, UiMessage},
};

pub struct EditProfileView {}

impl EditProfileView {
    pub fn view<'a>(&self, profile: Option<&Profile>) -> Element<'a, UiMessage> {
        if let Some(profile) = profile {
            col![
                row![text("Name: "), text(profile.name.clone())],
                row![text("Class: "), text(profile.window_class.clone())],
                row!(button("Cancel").on_press(UiMessage::ShowEditProfileDialog(false, 0)))
            ]
            .into()
        } else {
            col![
                row![text("Invalid Profile")],
                row!(button("Cancel").on_press(UiMessage::ShowEditProfileDialog(false, 0)))
            ]
            .into()
        }
    }

    pub fn update(&mut self, _msg: EditProfileViewMessage) -> iced::Task<UiMessage> {
        iced::Task::none()
    }
}
