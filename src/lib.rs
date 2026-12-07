/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

#[macro_use]
mod macros;

// TODO: MOVE THESE SHITS THEY DO NOT BELONG HERE
#[derive(Debug)]
pub enum UiCommand {
    UiReady(UiState),
    StartJob(String),
    BackendEvent(BackendEvent),
    GetWindows(bool),
    Save(UiState),
    Apply(UiState),
    OpenGithub,
}

#[derive(Debug, Clone)]
pub enum BackendEvent {
    StatusUpdated(String),
    WindowsLoaded(Vec<XmbclWindow>),
    DeviceUpdate(String),
    WindowFocusChanged(XmbclWindow),
}

pub mod backend;
pub mod profile;
pub mod ui;
pub use profile::Profile;
pub mod rebind;
pub use rebind::Rebind;
pub mod layer;
pub use layer::Layer;
pub mod remap;
pub use remap::Remap;
pub mod helpers;
pub use helpers::*;
pub mod config;

use crate::{backend::XmbclWindow, ui::UiState};
