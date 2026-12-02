/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use std::{hash::Hash, hash::Hasher, sync::Arc};

use iced::Alignment;
use iced::futures::prelude::sink::SinkExt;
use iced::futures::prelude::stream::StreamExt;
use iced::widget::{responsive, scrollable};
use iced::{
    Element, Length, Subscription, Task, Theme,
    futures::{channel::mpsc, prelude::Stream},
    stream,
    widget::{button, column as col, container, row, text},
};
use tokio::sync::Mutex;

use crate::backend::XmbclWindow;
use crate::ui::views::{LayersView, ProfilesView};
use crate::{
    BackendEvent, UiCommand,
    ui::{
        uimessage::UiMessage,
        uistate::UiState,
        views::{MenuBar, top_bar},
        widgets::SpacedRule,
    },
};

struct Views {
    menubar: MenuBar,
    profiles_view: ProfilesView,
    layers_view: LayersView,
}

impl Default for Views {
    fn default() -> Self {
        Self {
            menubar: MenuBar::new(),
            profiles_view: ProfilesView::default(),
            layers_view: LayersView {},
        }
    }
}

#[derive(Clone)]
struct RxHandle(Arc<Mutex<mpsc::UnboundedReceiver<BackendEvent>>>);
impl Hash for RxHandle {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.0).hash(state);
    }
}

enum RightPaneView {
    Layers,
    NewProfile,
}

pub struct App {
    state: UiState,
    views: Views,
    loading: bool,
    tx: mpsc::UnboundedSender<UiCommand>,
    rx: RxHandle,
    focused_window: Option<XmbclWindow>,
    right_pane: RightPaneView,
    test_windows: Vec<XmbclWindow>,
}

fn pop_test_windows() -> Vec<XmbclWindow> {
    let mut res = vec![];
    for i in 1..=30 {
        res.push(XmbclWindow {
            window: i,
            title: format!("Long TitleLong TitleLong TitleLong TitleLong TitleLong TitleLong TitleLong TitleLong Title {}", i),
            instance: format!("test_instance_{}", i),
            class: format!("test_class_{}", i),
        });
    }

    res
}

impl App {
    pub fn new(
        tx: mpsc::UnboundedSender<UiCommand>,
        rx: mpsc::UnboundedReceiver<BackendEvent>,
        ui_state: Option<UiState>,
    ) -> (Self, Task<UiMessage>) {
        (
            Self {
                state: ui_state.unwrap_or_default(),
                views: Views::default(),
                loading: true,
                tx,
                rx: RxHandle(Arc::new(Mutex::new(rx))),
                focused_window: None,
                right_pane: RightPaneView::Layers,
                test_windows: pop_test_windows(),
            },
            Self::load(),
        )
    }

    fn load() -> Task<UiMessage> {
        Task::none().chain(Task::done(UiMessage::Loaded))
    }

    pub fn update(&mut self, message: UiMessage) -> Task<UiMessage> {
        vprintln!("Update: {message:?}");

        match message {
            UiMessage::Loading => {
                println!("Loading");
            }
            UiMessage::Loaded => {
                let _ = self.tx.unbounded_send(UiCommand::UiReady);
            }
            UiMessage::SelectTheme(theme) => {
                self.state.current_theme = Some(theme);
            }
            UiMessage::DebugConsumeEvent => {
                println!("Debug Consume Event");
            }
            UiMessage::GetWindows(refresh) => {
                self.loading = true;
                let _ = self.tx.unbounded_send(UiCommand::GetWindows(refresh));
            }
            UiMessage::WindowsLoaded(windows) => {
                for w in windows {
                    println!("Window {w}");
                }
            }
            UiMessage::Save => {
                // TODO Save spinner
                let _ = self.tx.unbounded_send(UiCommand::Save(self.state.clone()));
            }
            UiMessage::BackendEvent(event) => match event {
                BackendEvent::StatusUpdated(_) => println!("Status Updated"),
                BackendEvent::WindowsLoaded(items) => {
                    for w in items {
                        println!("Window {w}");
                    }
                }
                BackendEvent::DeviceUpdate(device_name) => {
                    self.state.device_name = device_name.into();
                }
                BackendEvent::WindowFocusChanged(window) => {
                    self.focused_window = Some(window);
                }
            },
            UiMessage::ProfileList(msg) => {
                return self.views.profiles_view.update(msg, &mut self.state);
            }
            UiMessage::LayersView(msg) => {
                return self.views.layers_view.update(msg, &mut self.state);
            }
            UiMessage::ShowNewProfileDialog => {
                self.right_pane = RightPaneView::NewProfile;
            }
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, UiMessage> {
        let right_pane = match self.right_pane {
            RightPaneView::Layers => responsive(|_size| {
                if let Some(sp) = self.state.selected_ui_profile() {
                    self.views.layers_view.view(&sp.layer)
                } else {
                    container(
                        text("No profile selected")
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .center(),
                    )
                    .into()
                }
            }),

            RightPaneView::NewProfile => responsive(|size| {
                let spacing = 20.0;
                let padding = [1, 10];

                let col_process = Length::Fixed(100.0);
                let col_id = Length::Fixed(50.0);
                let col_instance = Length::Fixed(100.0);
                let col_class = Length::Fixed(100.0);

                let fixed_used = (100.0 * 3.0 + 50.0)
                    + spacing * 4.0
                    + padding[0] as f32 * 2.0
                    + padding[1] as f32 * 2.0;
                let w_title = (size.width - fixed_used).max(300.0);
                let col_title = Length::Fixed(w_title);

                let table_header = container(
                    row![
                        text("Process Name")
                            .wrapping(text::Wrapping::None)
                            .width(col_process),
                        text("ID").wrapping(text::Wrapping::None).width(col_id),
                        text("Instance")
                            .wrapping(text::Wrapping::None)
                            .width(col_instance),
                        text("Class")
                            .wrapping(text::Wrapping::None)
                            .width(col_class),
                        text("Title")
                            .wrapping(text::Wrapping::None)
                            .width(col_title),
                    ]
                    .spacing(spacing)
                    .padding(padding)
                    .align_y(Alignment::Center),
                )
                .style(container::rounded_box);

                let window_rows = self
                    .test_windows
                    .iter()
                    .fold(col![].spacing(4), |col, win| {
                        let row_item = container(
                            row![
                                text("Process Name")
                                    .wrapping(text::Wrapping::None)
                                    .width(col_process),
                                text(&win.window)
                                    .wrapping(text::Wrapping::None)
                                    .width(col_id),
                                text(&win.instance)
                                    .wrapping(text::Wrapping::None)
                                    .width(col_instance),
                                text(&win.class)
                                    .wrapping(text::Wrapping::None)
                                    .width(col_class),
                                container(text(&win.title).wrapping(text::Wrapping::None))
                                    .width(col_title),
                            ]
                            .spacing(spacing)
                            .padding(padding)
                            .align_y(Alignment::Center),
                        );

                        col.push(row_item)
                    });

                let table_body = scrollable(window_rows)
                    .width(Length::Fill)
                    .height(Length::Fill);

                container(
                    col![
                        row![
                            text("Select from the list of running applications:")
                                .width(Length::Fill),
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
                        row![
                            button("Cancel").on_press(UiMessage::DebugConsumeEvent),
                            button("Add").on_press(UiMessage::DebugConsumeEvent)
                        ]
                    ]
                    .width(Length::Fill)
                    .spacing(2)
                    .padding(2),
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
            }),
        };

        let mid_row = row![
            self.views
                .profiles_view
                .view(&self.state.profiles, &self.focused_window),
            SpacedRule::vertical(2).spacing(4),
            right_pane
        ];

        container(col![
            self.views.menubar.view(&self.state.current_theme),
            top_bar(),
            SpacedRule::horizontal(2).spacing(2),
            mid_row,
            SpacedRule::horizontal(2).spacing(2),
            row![
                row![text(format!(
                    "Device: {} - Active Window: {}",
                    self.state.device_name.as_deref().unwrap_or("Unknown"),
                    self.focused_window
                        .as_ref()
                        .map(|w| w.class.clone())
                        .unwrap_or_else(|| "?".to_string())
                ))]
                .width(Length::Fill),
                row![
                    button("Apply").on_press(UiMessage::GetWindows(true)),
                    button("Apply").on_press(UiMessage::GetWindows(false))
                ]
            ]
        ])
        .into()
    }

    pub fn theme(&self) -> Theme {
        if let Some(ct) = &self.state.current_theme {
            ct.clone()
        } else {
            Theme::Dracula
        }
    }

    pub fn subscription(&self) -> Subscription<UiMessage> {
        Subscription::run_with(self.rx.clone(), listen_backend)
    }
}

fn listen_backend(rx: &RxHandle) -> impl Stream<Item = UiMessage> + use<> {
    let rx = rx.0.clone();

    stream::channel(100, move |mut output: mpsc::Sender<UiMessage>| async move {
        let mut guard = rx.lock().await;
        while let Some(event) = guard.next().await {
            let _ = output.send(UiMessage::BackendEvent(event)).await;
        }
        std::future::pending::<()>().await;
    })
}
