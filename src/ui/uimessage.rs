/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::Theme;

use crate::{BackendEvent, Rebind};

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
    SelectProcess(usize),
    ChangeProfileName(String),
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
    ShowNewProfileDialog,
    Save,
}
