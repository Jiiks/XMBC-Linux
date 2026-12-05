/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::{
    Color, Element, Length, Theme,
    widget::{
        Column, button, checkbox, column, container, mouse_area, row, scrollable, space, text,
    },
};

use crate::{
    Profile,
    backend::XmbclWindow,
    ui::{
        uimessage::{ProfilesViewMessage, UiMessage},
        uistate::UiState,
    },
};

#[derive(Default)]
pub struct ProfilesView {}

impl ProfilesView {
    pub fn view<'a>(
        &self,
        state: &UiState,
        profiles: &[Profile],
        active_window: &Option<XmbclWindow>,
    ) -> Element<'a, UiMessage> {
        let mut profile_list = Column::new().height(Length::Fill).width(Length::Fill);
        for (index, profile) in profiles.iter().enumerate() {
            let active = active_window
                .as_ref()
                .is_some_and(|aw| aw.class == profile.window_class);

            let pr = self.profile_row(
                index,
                profile,
                active,
                index == state.selected_profile_index,
            );
            profile_list = profile_list.push(pr);
        }

        let buttons = row![
            button("Add").on_press(UiMessage::ShowNewProfileDialog(true)),
            space().width(5),
            button("Remove").on_press(UiMessage::RemoveSelectedProfile),
        ];

        let content = column![
            scrollable(profile_list)
                .height(Length::Fill)
                .width(Length::Fill),
            buttons
        ];

        container(content).into()
    }

    pub fn update(
        &mut self,
        msg: ProfilesViewMessage,
        state: &mut UiState,
    ) -> iced::Task<UiMessage> {
        println!("ProfilesView update: {:?}", msg);
        match msg {
            ProfilesViewMessage::CheckboxToggle(index, value) => {
                if let Some(profile) = state.profile_by_index_mut(index) {
                    profile.enabled = value;
                }
            }
            ProfilesViewMessage::SelectProfile(index) => {
                state.select_profile(index);
            }
            ProfilesViewMessage::EditProfile(index) => println!("Edit Profile {index}"),
        }
        iced::Task::none()
    }

    fn profile_row<'a>(
        &self,
        index: usize,
        profile: &Profile,
        active: bool,
        selected: bool,
    ) -> Element<'a, UiMessage> {
        let selectable_row = StyleSelectableRow { selected };

        let profile_row = row![
            checkbox(profile.enabled).size(20).on_toggle(move |value| {
                UiMessage::ProfileList(ProfilesViewMessage::CheckboxToggle(index, value))
            }),
            space().width(5),
            text(format!("{}{}", profile.name, tern!(active ? "*" : ""))).width(Length::Fill)
        ];

        let fake_btn = button(
            mouse_area(profile_row)
                .on_double_click(UiMessage::ShowEditProfileDialog(true, index))
                .on_press(UiMessage::ProfileList(ProfilesViewMessage::SelectProfile(
                    index,
                ))),
        )
        .style(move |theme: &Theme, status: button::Status| selectable_row.style(theme, status))
        .width(Length::Fill)
        .padding(3)
        .on_press(UiMessage::ProfileList(ProfilesViewMessage::SelectProfile(
            index,
        )));

        fake_btn.into()
    }
}

pub struct StyleSelectableRow {
    pub selected: bool,
}

impl StyleSelectableRow {
    pub fn style(&self, theme: &Theme, status: button::Status) -> iced::widget::button::Style {
        iced::widget::button::Style {
            background: Some(self.background(theme, status).into()),
            text_color: self.text_color(theme, status),
            ..Default::default()
        }
    }

    pub fn text_color(&self, theme: &Theme, status: button::Status) -> Color {
        let p = theme.extended_palette().primary.weak.color;
        let brighten = |v: f32| (v * 1.2).clamp(0.0, 1.0);

        if self.selected {
            Color::WHITE
        } else {
            match status {
                button::Status::Active => {
                    Color::from_rgb(brighten(p.r), brighten(p.g), brighten(p.b))
                }
                button::Status::Hovered => Color::WHITE,
                button::Status::Pressed => Color::WHITE,
                button::Status::Disabled => Color::from_rgb8(50, 50, 50),
            }
        }
    }

    pub fn background(&self, theme: &Theme, status: button::Status) -> Color {
        if self.selected {
            //let p = theme.extended_palette().primary.weak.color;
            theme.palette().primary
            //let brighten = |v: f32| (v * 1.2).clamp(0.0, 1.0);
            //Color::from_rgb(
            //    brighten(p.r),
            //    brighten(p.g),
            //    brighten(p.b)
            //)
            //brighten(theme.extended_palette().background.base.color)
        } else {
            match status {
                button::Status::Hovered => theme.extended_palette().background.strong.color,
                _ => theme.extended_palette().background.base.color,
            }
        }
    }
}
