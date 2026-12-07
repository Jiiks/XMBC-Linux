/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::{
    Element, Length, Renderer, Theme,
    widget::{button, column, container, row, text},
};
use iced_aw::{Menu, menu, menu_bar, menu_items, style::Status};

use crate::ui::uimessage::UiMessage;

#[derive(Debug, Clone)]
pub struct MenuBar {}

impl MenuBar {
    pub fn new() -> Self {
        Self {}
    }

    fn theme_menu<'a>(
        &self,
        current_theme: &Option<Theme>,
    ) -> Menu<'a, UiMessage, Theme, Renderer> {
        let theme_items: Vec<_> = Theme::ALL
            .iter()
            .cloned() // Converts &Theme into owned Theme
            .map(|theme| {
                let btn = button(text(theme.to_string()).width(Length::Fill).center())
                    .width(Length::Fill)
                    .style(|theme, status| {
                        let mut style = button::primary(theme, status);
                        style.border.radius = 0.0.into();
                        style.border.width = 0.2_f32;
                        style
                    })
                    .on_press_maybe(
                        (current_theme.as_ref() != Some(&theme))
                            .then_some(UiMessage::SelectTheme(theme)),
                    );

                menu::Item::new(btn)
            })
            .collect();
        Menu::new(theme_items).width(200)
    }

    pub fn view<'a>(&self, ct: &Option<Theme>) -> Element<'a, UiMessage> {
        let mb = menu_bar!(
            (
                button(text("File").width(60).center()).on_press(UiMessage::DebugConsumeEvent),
                {
                    Menu::new(menu_items!(
                        (button(text("Save").width(Length::Fill).center())
                            .style(button::subtle)
                            .width(Length::Fill)
                            .on_press(UiMessage::Save))
                    ))
                    .width(100)
                    .offset(10.0)
                    .spacing(10)
                }
            ),
            (
                button(text("Edit").width(60).center()).on_press(UiMessage::DebugConsumeEvent),
                {
                    Menu::new(menu_items!((
                        button(text("Theme").width(Length::Fill).center())
                            .style(button::subtle)
                            .width(Length::Fill)
                            .on_press(UiMessage::DebugConsumeEvent),
                        { self.theme_menu(ct) }
                    )))
                    .width(100)
                    .offset(10.0)
                    .spacing(10)
                }
            ),
            (button(text("About").width(60).center()).on_press(UiMessage::About))
        )
        .draw_path(menu::DrawPath::Backdrop)
        .style(|theme: &iced::Theme, status: Status| {
            let mut style = menu::primary(theme, status);
            style.bar_background = theme.palette().primary.into();
            style.menu_border.radius = 0.0.into();
            style.path_border.radius = 0.0.into();
            style
        });

        fn back_style(theme: &iced::Theme) -> container::Style {
            container::Style {
                background: Some(theme.extended_palette().primary.base.color.into()),
                ..Default::default()
            }
        }

        container(column![row![mb]])
            .width(Length::Fill)
            .height(30)
            .style(back_style)
            .into()
    }
}
