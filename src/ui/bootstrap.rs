/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::{Application, Program, Theme, futures::channel::mpsc};
use iced_futures::core::window;
use std::sync::Mutex;

use crate::{
    BackendEvent, UiCommand,
    ui::{UiState, app::App, uimessage::UiMessage},
};

pub fn bootstrap(
    tx: mpsc::UnboundedSender<UiCommand>,
    rx: mpsc::UnboundedReceiver<BackendEvent>,
    ui_state: Option<UiState>,
) -> Application<impl Program<Message = UiMessage, Theme = Theme>> {
    let settings = iced::Settings {
        id: Some("XMBCL::ID".into()),
        ..Default::default()
    };

    let win_settings = window::Settings {
        platform_specific: window::settings::PlatformSpecific {
            application_id: "XMBCL::SELF".into(),
            ..Default::default()
        },
        ..Default::default()
    };

    // TODO: Get title/class/etc from config
    let rx_s = Mutex::new(Some(rx));
    iced::application(
        move || {
            let rx = rx_s
                .lock()
                .expect("Failed to lock rx!")
                .take()
                .expect("Closure called more than once");
            App::new(tx.clone(), rx, ui_state.clone())
        },
        App::update,
        App::view,
    )
    .subscription(App::subscription)
    .title("XMBC-L")
    .theme(App::theme)
    .settings(settings)
    .window(win_settings)
}
