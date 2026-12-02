/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::Theme;

use crate::{BackendEvent, Rebind, backend::XmbclWindow};

#[derive(Debug, Clone)]
pub enum ProfilesViewMessage {
    CheckboxToggle(usize, bool),
    SelectProfile(usize),
}

#[derive(Debug, Clone)]
pub enum LayersViewMessage {
    LayerNameChanged(String),
    LayerComboChanged(usize, Rebind),
    ClearCombo(usize),
}

#[derive(Debug, Clone)]
pub enum NewProfileViewMessage {
    SelectProcess(usize, XmbclWindow),
    ChangeProfileName(String),
    CreateProfile(String, Option<XmbclWindow>),
}

#[derive(Debug, Clone)]
pub enum UiMessage {
    Loading,
    Loaded,
    SelectTheme(Theme),
    GetWindows(bool),
    WindowsLoaded(Vec<String>),
    BackendEvent(BackendEvent),
    DebugConsumeEvent,
    ProfileList(ProfilesViewMessage),
    LayersView(LayersViewMessage),
    NewProfileView(NewProfileViewMessage),
    ShowNewProfileDialog(bool),
    CreateProfile(String, Option<XmbclWindow>),
    RemoveSelectedProfile,
    Save,
}
