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

use crate::backend::{Key, XmbclWindow};
use crate::ui::views::{EditProfileView, LayersView, NewProfileView, ProfilesView};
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
    edit_profile_view: EditProfileView,
    layers_view: LayersView,
}

impl Default for Views {
    fn default() -> Self {
        Self {
            menubar: MenuBar::new(),
            profiles_view: ProfilesView::default(),
            new_profile_view: NewProfileView::default(),
            edit_profile_view: EditProfileView {},
            layers_view: LayersView::default(),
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
    EditProfile,
}

pub struct App {
    state: UiState,
    views: Views,
    loading: bool,
    tx: mpsc::UnboundedSender<UiCommand>,
    rx: RxHandle,
    focused_window: Option<XmbclWindow>,
    right_pane: RightPaneView,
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
                let _ = self
                    .tx
                    .unbounded_send(UiCommand::UiReady(self.state.clone()));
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
                    self.state.windows = windows;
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
            UiMessage::ShowEditProfileDialog(show, _index) => {
                if show {
                    self.right_pane = RightPaneView::EditProfile;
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
            UiMessage::Apply => {
                self.state.update_mappings();
                let _ = self.tx.unbounded_send(UiCommand::Apply(self.state.clone()));
            }
            UiMessage::EditProfileView(msg) => {
                return self.views.edit_profile_view.update(msg);
            }
            UiMessage::KeyPressed(key) => {
                if let Some(index) = self.state.simkey {
                    let t = self.state.simkey_trigger;
                    if let Some(sp) = self.state.selected_ui_profile_mut() {
                        *sp.layer.rb_map.get_mut(&t).unwrap() = key;
                        sp.layer.rebinds.get_mut(index).unwrap().simkey = Some(key);
                    }

                    self.state.simkey = None;
                }
            }
            UiMessage::SimKey(trigger, index) => {
                self.state.simkey_trigger = trigger;
                self.state.simkey = Some(index);
            }
            UiMessage::About => {
                let _ = self.tx.unbounded_send(UiCommand::OpenGithub);
            }
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, UiMessage> {
        if self.state.simkey.is_some() {
            return text("SIMKEY").into();
        }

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
                responsive(|size| self.views.new_profile_view.view(size, &self.state.windows))
            }
            RightPaneView::EditProfile => responsive(|_size| {
                self.views
                    .edit_profile_view
                    .view(self.state.selected_ui_profile())
            }),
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
                row![button("Apply").on_press(UiMessage::Apply),]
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

    #[allow(unused)]
    pub fn subscription(&self) -> Subscription<UiMessage> {
        let keysub = iced::keyboard::listen().filter_map(|event| match event {
            iced::keyboard::Event::KeyPressed {
                key,
                modified_key,
                physical_key,
                location,
                modifiers,
                text,
                repeat,
            } => {
                println!("Iced Key: {key:?} - {physical_key:?}");
                Some(UiMessage::KeyPressed(Key::from(physical_key)))
            }
            iced::keyboard::Event::KeyReleased {
                key,
                modified_key,
                physical_key,
                location,
                modifiers,
            } => Some(UiMessage::DebugConsumeEvent),
            iced::keyboard::Event::ModifiersChanged(modifiers) => {
                Some(UiMessage::DebugConsumeEvent)
            }
        });
        let lb = Subscription::run_with(self.rx.clone(), listen_backend);
        Subscription::batch([lb, keysub])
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
