/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use std::{hash::Hash, hash::Hasher, sync::Arc};

use iced::futures::prelude::sink::SinkExt;
use iced::futures::prelude::stream::StreamExt;
use iced::widget::responsive;
use iced::{
    Element, Length, Subscription, Task, Theme,
    futures::{channel::mpsc, prelude::Stream},
    stream,
    widget::{button, column as col, container, row, text},
};
use tokio::sync::Mutex;

use crate::backend::XmbclWindow;
use crate::ui::views::{LayersView, NewProfileView, ProfilesView};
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
    new_profile_view: NewProfileView,
    layers_view: LayersView,
}

impl Default for Views {
    fn default() -> Self {
        Self {
            menubar: MenuBar::new(),
            profiles_view: ProfilesView::default(),
            new_profile_view: NewProfileView::default(),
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
            pid: i,
            proc_name: format!("test_process_{}", i),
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
                // TODO: Windows should be preloaded
                let _ = self.tx.unbounded_send(UiCommand::GetWindows(true));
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
            UiMessage::WindowsLoaded(_windows) => {
                //for w in windows {
                //    println!("Window {w}");
                //}
            }
            UiMessage::Save => {
                // TODO Save spinner
                let _ = self.tx.unbounded_send(UiCommand::Save(self.state.clone()));
            }
            UiMessage::BackendEvent(event) => match event {
                BackendEvent::StatusUpdated(_) => println!("Status Updated"),
                BackendEvent::WindowsLoaded(windows) => {
                    // TODO: Move to state
                    self.test_windows = windows;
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
            UiMessage::ShowNewProfileDialog(show) => {
                if show {
                    self.right_pane = RightPaneView::NewProfile;
                } else {
                    self.right_pane = RightPaneView::Layers;
                }
            }
            UiMessage::NewProfileView(msg) => {
                return self.views.new_profile_view.update(msg, &mut self.state);
            }
            UiMessage::CreateProfile(name, xmbcl_window) => {
                let Some(win) = xmbcl_window else {
                    eprintln!("No window selected for profile: {}", name);
                    return Task::none();
                };
                println!(
                    "Creating profile in app with name: {} and window: {:?}",
                    name, win
                );

                self.state.add_profile_for(name, win);
                self.state.select_profile(self.state.profiles.len() - 1);
                self.right_pane = RightPaneView::Layers;
            }
            UiMessage::RemoveSelectedProfile => {
                self.state.remove_profile(self.state.selected_profile_index);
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

            RightPaneView::NewProfile => {
                responsive(|size| self.views.new_profile_view.view(size, &self.test_windows))
            }
        };

        let mid_row = row![
            self.views
                .profiles_view
                .view(&self.state, &self.state.profiles, &self.focused_window),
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
