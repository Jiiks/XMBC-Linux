/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::{
    Element, Length, alignment,
    widget::{Column, button, column, combo_box, container, row, space, text, text_input},
};

use crate::{
    Layer, Rebind,
    ui::{
        uimessage::{LayersViewMessage, UiMessage},
        uistate::UiState,
    },
};

pub struct LayersView {
    simkey: bool,
}

impl Default for LayersView {
    fn default() -> Self {
        Self { simkey: false }
    }
}

impl LayersView {
    pub fn update(&mut self, msg: LayersViewMessage, state: &mut UiState) -> iced::Task<UiMessage> {
        match msg {
            LayersViewMessage::LayerNameChanged(new_name) => {
                if let Some(profile) = state.selected_ui_profile_mut() {
                    profile.layer.name = new_name;
                }
            }
            LayersViewMessage::LayerComboChanged(index, rebind) => {
                if let Some(rbc) = state
                    .selected_ui_profile_mut()
                    .and_then(|p| p.layer.rebinds.get_mut(index))
                {
                    rbc.selected = Some(rebind);
                    if rebind == Rebind::SimKey {
                        self.simkey = true;
                        return iced::Task::done(UiMessage::SimKey(rbc.trigger, index));
                    } else {
                        rbc.simkey = None;
                    }
                }
            }
            LayersViewMessage::ClearCombo(index) => {
                if let Some(rbc) = state
                    .selected_ui_profile_mut()
                    .and_then(|p| p.layer.rebinds.get_mut(index))
                {
                    rbc.selected = None;
                }
            }
            LayersViewMessage::KeyPressed(_key) => {
                if self.simkey {
                    self.simkey = false;
                }
            }
        }

        iced::Task::none()
    }

    // TODO: Surely just use a const[]
    fn left_col<'a>(&self) -> Element<'a, UiMessage> {
        let text_height = 24;
        column![
            text("Layer Name").size(16).height(text_height),
            space(),
            text("Left Button").size(16).height(text_height),
            text("Right Button").size(16).height(text_height),
            text("Middle Button").size(16).height(text_height),
            text("Mouse Button 4").size(16).height(text_height),
            text("Mouse Button 5").size(16).height(text_height),
            text("Wheel Up").size(16).height(text_height),
            text("Wheel Down").size(16).height(text_height),
            text("Tilt Wheel Left").size(16).height(text_height),
            text("Tilt Wheel Right").size(16).height(text_height)
        ]
        .spacing(8)
        .into()
    }

    pub fn view<'a>(&self, ui_layer: &'a Layer) -> Element<'a, UiMessage> {
        let col_left = self.left_col();

        let mut col_right = Column::new().spacing(2);

        col_right =
            col_right.push(text_input("Default", &ui_layer.name).on_input(|value| {
                UiMessage::LayersView(LayersViewMessage::LayerNameChanged(value))
            }));
        col_right = col_right.push(space());

        for (index, combo) in ui_layer.rebinds.iter().enumerate() {
            let mut item_row = row![
                combo_box(
                    &combo.state,
                    "** No Change **",
                    combo.selected.as_ref(),
                    move |value| UiMessage::LayersView(LayersViewMessage::LayerComboChanged(
                        index, value
                    )),
                )
                .size(16),
            ];

            if let Some(sk) = combo.simkey {
                item_row = item_row
                    .push(container(text(sk.to_string()).size(16).center()).padding([4, 6]));
            }

            if combo.selected.is_some() {
                item_row = item_row.push(
                    button("X")
                        .on_press(UiMessage::LayersView(LayersViewMessage::ClearCombo(index))),
                );
            }

            col_right = col_right.push(item_row);
        }

        container(row![col_left, space().width(20), col_right])
            .width(Length::Fill)
            .into()
    }
}
