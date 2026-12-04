/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use enclose::enclose;
use iced::widget::combo_box;
use ron::ser::PrettyConfig;
use ron::ser::to_string_pretty;
use std::fs;
use std::sync::Arc;
use std::sync::Mutex;
use std::{collections::HashMap, thread, time::Duration};
use xmbcl::Profile;
use xmbcl::ui::UiState;

use iced::futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use iced::futures::prelude::stream::StreamExt;
use xmbcl::{
    BackendEvent, UiCommand,
    backend::{self, Key, TBackEnd, Trigger},
    ui::bootstrap,
};

fn main() -> iced::Result {
    let rt = tokio::runtime::Runtime::new().expect("Failed to create Tokio runtime"); // Why would this fail?
    // Might need broadcast in the future. Fun!. Hopefully not.
    let (tx_ui, rx_ui): (UnboundedSender<UiCommand>, UnboundedReceiver<UiCommand>) =
        mpsc::unbounded();
    let (tx_be, rx_be): (
        UnboundedSender<BackendEvent>,
        UnboundedReceiver<BackendEvent>,
    ) = mpsc::unbounded();

    // TODO: Backend failure should display an error message for the user probably.
    let backend = Arc::new(Mutex::new(
        backend::BackEnd::new(tx_be.clone()).expect("Failed to initialize backend!"),
    ));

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

    let test_profiles = vec![test_profile];

    // Main thread used for input hijacking and rebinding.
    thread::spawn(enclose! {(backend) move || {
        loop {
            std::thread::sleep(Duration::from_millis(10));
            // TODO: impl guards for backend
            let mut guard = backend.lock().unwrap();
            if let Err(e) = guard.process_inputs(|trigger, value, win| {
                println!("Check if rebound {trigger} - {value} For: {:?}", win);
                if let Some(win) = win {
                    // TODO: We should set the profile on window focus change instead
                    if let Some(profile) = test_profiles.iter().find(|p| p.window_class == win.class) {
                        return profile.layer.rb_map.get(&trigger).copied();
                    }
                }

                None
            }){
                eprintln!("Backend Error! {e}");
            }
        }
    }});

    // Thread used for comms.
    rt.spawn(enclose! {(mut backend) async move {
        let mut rx_ui = rx_ui;
        while let Some(cmd) = rx_ui.next().await {
            println!("Got some cmd {:?}", cmd);
            match cmd {
                UiCommand::UiReady => {
                    let _ = tx_be.unbounded_send(BackendEvent::DeviceUpdate(backend.get_device_name()));
                    if let Some(fw) = backend.get_focused_window() {
                        let _ = tx_be.unbounded_send(BackendEvent::WindowFocusChanged(fw));
                    }

                    {
                        let mut guard = backend.lock().unwrap();
                        guard.grab_mouse();
                    }
                }
                UiCommand::StartJob(_) => println!("StartJob"),
                UiCommand::BackendEvent(_backend_event) => println!("BackendEvent"),
                UiCommand::GetWindows(refresh) => {
                    let windows = backend.list_windows(refresh);
                    let _ = tx_be.unbounded_send(BackendEvent::WindowsLoaded(windows.unwrap()));
                }
                //TODO: Save an actual config file instead of just the ui state.
                UiCommand::Save(uistate) => {
                    let config = PrettyConfig::default();

                    match to_string_pretty(&uistate, config) {
                        Ok(ron_string) => {
                            //println!("Saving config:\n{}", ron_string);

                            if let Err(e) = fs::write("state.ron", ron_string) {
                                eprintln!("Failed to write config: {}", e);
                            }
                        }
                        Err(e) => eprintln!("Failed to serialize state: {}", e),
                    }
                    // TODO: Send error or ok message to ui.
                },
            }
        }
    }});

    // For testing just load a relative state file.
    let loaded_state: Option<UiState> = match fs::read_to_string("state.ron") {
        Ok(contents) => match ron::from_str::<UiState>(&contents) {
            Ok(state) => {
                println!("Successfully loaded state!");
                Some(state)
            }
            Err(e) => {
                eprintln!("RON parse error: {e}");
                None
            }
        },
        Err(e) => {
            eprintln!("File read error: {e}");
            None
        }
    };

    // If all goes well we should get an ui.
    bootstrap(tx_ui, rx_be, loaded_state).run()
}
