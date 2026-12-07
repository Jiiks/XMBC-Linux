/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use enclose::enclose;
use iced::{
    Element, Length, Size, Theme,
    futures::{
        channel::mpsc::{self, UnboundedReceiver, UnboundedSender},
        prelude::stream::StreamExt,
    },
    widget::{column as col, container, rule, scrollable, space, text},
};
use ron::ser::{PrettyConfig, to_string_pretty};
use std::{
    collections::HashMap,
    fs,
    io::ErrorKind,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};
use tokio::select;
use xmbcl::{
    Profile,
    config::{self, user_config},
    ui::UiState,
};

use xmbcl::{
    BackendEvent, UiCommand,
    backend::{self, Key, TBackEnd, Trigger},
    ui::bootstrap,
};

fn init_error(msg: &str, err: &str) -> iced::Result {
    let state = (msg.to_owned(), err.to_owned());

    fn update(_state: &mut (String, String), _msg: ()) {}

    fn view(state: &(String, String)) -> Element<'_, ()> {
        col![
            text("Error: ").width(Length::Fill).center(),
            space().height(2),
            rule::horizontal(2),
            space().height(2),
            scrollable(container(iced_selection::text(&state.1).size(12)).padding(4))
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(2)
        .into()
    }

    iced::application(move || state.clone(), update, view)
        .title(|state: &(String, String)| format!("XMBC-L - {}", state.0))
        .theme(Theme::Dark)
        .window_size(Size::new(400.0, 200.0))
        .resizable(false)
        .centered()
        .run()
}
fn main() -> iced::Result {
    let cfg = match user_config::UserConfig::load_or_default() {
        Ok(cfg) => cfg,
        Err(e) => return init_error("Failed to load config", &format!("{e:#}")),
    };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => return init_error("Failed to create tokio runtime", &format!("{e:#}")),
    };
    // Might need broadcast in the future. Fun!. Hopefully not.
    let (tx_ui, rx_ui): (UnboundedSender<UiCommand>, UnboundedReceiver<UiCommand>) =
        mpsc::unbounded();
    let (tx_be, rx_be): (
        UnboundedSender<BackendEvent>,
        UnboundedReceiver<BackendEvent>,
    ) = mpsc::unbounded();
    let (tx_be_iced, rx_be_iced): (
        UnboundedSender<BackendEvent>,
        UnboundedReceiver<BackendEvent>,
    ) = mpsc::unbounded();

    let backend = Arc::new(Mutex::new(match backend::BackEnd::new(tx_be.clone()) {
        Ok(be) => be,
        Err(e) => return init_error("Failed to create backend", &format!("{e:#}")),
    }));

    let mut rebinds = HashMap::new();
    rebinds.insert(Trigger::WheelUp, Key::A); // Test rebound wheel up -> A

    let mut test_profile = Profile::new(
        "kate".into(),
        backend::XmbclWindow {
            proc_name: "proc_name".into(),
            pid: 0,
            window: 0,
            title: "kate".into(),
            instance: "kate".into(),
            class: "kate".into(),
        },
    );

    test_profile.layer = xmbcl::Layer {
        name: "test".into(),
        rb_map: rebinds,
        ..Default::default()
    };

    //let test_profiles = [test_profile];
    let test_profiles: Arc<Mutex<Vec<Profile>>> = Arc::new(Mutex::new(vec![test_profile]));
    let current_profile: Arc<Mutex<Option<Profile>>> = Arc::new(Mutex::new(None));

    // Main thread used for input hijacking and rebinding.
    thread::spawn(enclose! {(backend, current_profile) move || {
        loop {
            std::thread::sleep(Duration::from_millis(10));
            // TODO: impl guards for backend
            let mut backend_guard = backend.lock().unwrap();
            let profile_guard = current_profile.lock().unwrap();
            let should_pass_through = profile_guard.is_none();
            if let Err(e) = backend_guard.process_inputs(should_pass_through, |trigger, _value| {
                profile_guard.as_ref().and_then(|p| p.layer.rb_map.get(&trigger).copied()).filter(|&val| val != Key::Unknown)
            }) {
                eprintln!("Backend Error! {e}");
            }
        }
    }});

    // Thread used for comms.
    rt.spawn(enclose! {(mut backend, current_profile, test_profiles) async move {
            let mut rx_ui = rx_ui.fuse();
            let mut rx_be = rx_be.fuse();

            loop {
                select! {
                    cmd = rx_ui.next() => match cmd {
                        Some(cmd) => {
                            match cmd {
                                UiCommand::UiReady(ui_state) => {
                                    let _ = tx_be_iced.unbounded_send(BackendEvent::DeviceUpdate(backend.get_device_name()));
                                    if let Some(fw) = backend.get_focused_window() {
                                        let _ = tx_be_iced.unbounded_send(BackendEvent::WindowFocusChanged(fw));
                                    }
                                    *test_profiles.lock().unwrap() = ui_state.profiles.clone();
                                    {
                                        let mut guard = backend.lock().unwrap();
                                        guard.grab_mouse();
                                    }
                                },
                                UiCommand::StartJob(_) => println!("StartJob"),
                                UiCommand::BackendEvent(_) => println!("BackendEvent"),
                                UiCommand::GetWindows(refresh) => {
                                    let windows = backend.list_windows(refresh);
                                    let _ = tx_be_iced.unbounded_send(BackendEvent::WindowsLoaded(windows.unwrap()));
                                },
                                //TODO: Save an actual config file instead of just the ui state.
                                UiCommand::Save(uistate) => {
                                    let config = PrettyConfig::default();

                                    match to_string_pretty(&uistate, config) {
                                        Ok(ron_string) => {
                                            if let Err(e) = fs::write("xmbcl_state.ron", ron_string) {
                                                eprintln!("Failed to write config: {}", e);
                                            }
                                        }
                                        Err(e) => eprintln!("Failed to serialize state: {}", e),
                                    }
                                    // TODO: Send error or ok message to ui.
                                },
                                UiCommand::Apply(ui_state) => {
                                    *test_profiles.lock().unwrap() = ui_state.profiles.clone();
                                },
                                UiCommand::OpenGithub => {
                                    let guard = backend.lock().unwrap();
                                    match guard.open_url(config::GIT) {
                                        Ok(_) => {},
                                        Err(e) => eprintln!("{e:#}")
                                    }
                                },
                            }
                        },
                        None => break,
                    },
                    event = rx_be.next() => match event {
                        Some(event) => {
                            match event {
                                BackendEvent::StatusUpdated(status) => println!("Status {status}"),
                                BackendEvent::WindowsLoaded(windows) => {
                                    let _ = tx_be_iced.unbounded_send(BackendEvent::WindowsLoaded(windows));
                                },
                                BackendEvent::DeviceUpdate(device) => {
                                    let _ = tx_be_iced.unbounded_send(BackendEvent::DeviceUpdate(device));
                                },
                                BackendEvent::WindowFocusChanged(window) => {
                                    *current_profile.lock().unwrap() = test_profiles.lock().unwrap().iter().find(|p| p.enabled && p.window_class == window.class).cloned();
                                    let _ = tx_be_iced.unbounded_send(BackendEvent::WindowFocusChanged(window));
                                },
                            }
                        },
                        None => break,
                    }
                }
            }

        }});

    // For testing just load a relative state file.
    let loaded_state: Option<UiState> = match fs::read_to_string("xmbcl_state.ron") {
        Ok(contents) => match ron::from_str::<UiState>(&contents) {
            Ok(mut state) => {
                for profile in &mut state.profiles {
                    profile.post_load();
                }
                println!("Successfully loaded state!");
                Some(state)
            }
            Err(e) => {
                return init_error("Failed to parse state", &format!("{e}"));
            }
        },
        Err(e) => {
            if e.kind() == ErrorKind::NotFound {
                None
            } else {
                return init_error("IO Error", &format!("{e}"));
            }
        }
    };

    // If all goes well we should get an ui.
    bootstrap(tx_ui, rx_be_iced, loaded_state, cfg.clone()).run()
}
