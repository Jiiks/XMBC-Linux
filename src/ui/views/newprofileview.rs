/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::{
    Alignment, Element, Length, Size, Theme,
    widget::{button, column as col, container, row, scrollable, space, text, text_input},
};

use crate::{
    backend::XmbclWindow,
    ui::{
        SpacedRule, UiState,
        uimessage::{NewProfileViewMessage, UiMessage},
        views::profilesview::StyleSelectableRow,
    },
};

pub struct NewProfileView {
    name: String,
    selected: usize,
    selected_window: Option<XmbclWindow>,
}

impl Default for NewProfileView {
    fn default() -> Self {
        Self {
            name: "New Profile".to_string(),
            selected: 0,
            selected_window: None,
        }
    }
}

const SPACING: f32 = 20.0;
const PADDING: [u16; 2] = [1, 10];
const COL_PROCESS: Length = Length::Fixed(100.0);
const COL_ID: Length = Length::Fixed(100.0);
const COL_INSTANCE: Length = Length::Fixed(100.0);
const COL_CLASS: Length = Length::Fixed(100.0);

// TODO: Fix layout issues with the table and overflow(ellipsis maybe).
// Font size should be changed as well maybe.
const FIXED_USE: f32 =
    (100.0 * 4.0) + SPACING * 4.0 + PADDING[0] as f32 * 2.0 + PADDING[1] as f32 * 2.0;

impl NewProfileView {
    pub fn view<'a>(&self, size: Size, windows: &'a [XmbclWindow]) -> Element<'a, UiMessage> {
        let table_header = container(
            row![
                text("Process Name")
                    .wrapping(text::Wrapping::None)
                    .width(COL_PROCESS),
                text("ID").wrapping(text::Wrapping::None).width(COL_ID),
                text("Instance")
                    .wrapping(text::Wrapping::None)
                    .width(COL_INSTANCE),
                text("Class")
                    .wrapping(text::Wrapping::None)
                    .width(COL_CLASS),
                text("Title")
                    .wrapping(text::Wrapping::None)
                    .width((size.width - FIXED_USE).max(300.0)),
            ]
            .spacing(SPACING)
            .padding(PADDING)
            .align_y(Alignment::Center),
        )
        .style(container::rounded_box);

        let window_rows =
            windows
                .iter()
                .enumerate()
                .fold(col![].spacing(4), |col, (index, win)| {
                    let selectable_row = StyleSelectableRow {
                        selected: index == self.selected,
                    };

                    let row_item = container(
                        row![
                            text("Process Name")
                                .wrapping(text::Wrapping::None)
                                .width(COL_PROCESS),
                            text(win.window)
                                .wrapping(text::Wrapping::None)
                                .width(COL_ID),
                            text(&win.instance)
                                .wrapping(text::Wrapping::None)
                                .width(COL_INSTANCE),
                            text(&win.class)
                                .wrapping(text::Wrapping::None)
                                .width(COL_CLASS),
                            container(text(&win.title).wrapping(text::Wrapping::None))
                                .width((size.width - FIXED_USE).max(300.0)),
                        ]
                        .spacing(SPACING)
                        .padding(PADDING)
                        .align_y(Alignment::Center),
                    );

                    let fake_btn = button(row_item)
                        .style(move |theme: &Theme, status: button::Status| {
                            selectable_row.style(theme, status)
                        })
                        .width(Length::Fill)
                        .padding(3)
                        .on_press(UiMessage::NewProfileView(
                            NewProfileViewMessage::SelectProcess(index, win.clone()),
                        ));

                    col.push(fake_btn)
                });

        let table_body = scrollable(window_rows)
            .width(Length::Fill)
            .height(Length::Fill);

        container(
            col![
                row![
                    text("Select from the list of running applications:").width(Length::Fill),
                    button("Refresh").on_press(UiMessage::GetWindows(true))
                ]
                .align_y(Alignment::Center),
                scrollable(col![
                    table_header,
                    SpacedRule::horizontal(2).spacing(4),
                    table_body,
                ])
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::default()
                ))
                .spacing(4)
                .width(Length::Fill)
                .height(Length::Fill),
                col![
                    row![
                        text("Profile Name").width(Length::Fixed(150.0)),
                        text_input("Placeholder", &self.name).on_input(|value| {
                            UiMessage::NewProfileView(NewProfileViewMessage::ChangeProfileName(
                                value,
                            ))
                        })
                    ]
                    .align_y(Alignment::Center),
                    row![
                        space().width(Length::Fill),
                        button(text("OK").center()).width(100.0).on_press(
                            UiMessage::CreateProfile(
                                self.name.clone(),
                                self.selected_window.clone()
                            ) //UiMessage::NewProfileView(NewProfileViewMessage::CreateProfile(
                              //    self.name.clone(),
                              //    self.selected_window.clone(),
                              //))
                        ),
                        button(text("Cancel").center())
                            .width(100.0)
                            .on_press(UiMessage::ShowNewProfileDialog(false)),
                    ]
                    .spacing(10)
                ]
                .spacing(5)
            ]
            .width(Length::Fill)
            .spacing(2)
            .padding(2),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    pub fn update(
        &mut self,
        msg: NewProfileViewMessage,
        _state: &mut UiState,
    ) -> iced::Task<UiMessage> {
        match msg {
            NewProfileViewMessage::SelectProcess(index, window) => {
                self.selected = index;
                self.selected_window = Some(window);
                self.name = self
                    .selected_window
                    .as_ref()
                    .map_or_else(|| "New Profile".to_string(), |win| win.class.clone());
            }
            NewProfileViewMessage::ChangeProfileName(new_name) => {
                self.name = new_name;
            }
        }
        iced::Task::none()
    }
}
