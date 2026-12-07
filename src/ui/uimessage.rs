/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::Theme;

use crate::{
    BackendEvent, Rebind,
    backend::{Key, Trigger, XmbclWindow},
};

#[derive(Debug, Clone)]
pub enum ProfilesViewMessage {
    CheckboxToggle(usize, bool),
    SelectProfile(usize),
    EditProfile(usize),
}

#[derive(Debug, Clone)]
pub enum LayersViewMessage {
    LayerNameChanged(String),
    LayerComboChanged(usize, Rebind),
    ClearCombo(usize),
    KeyPressed(Key),
}

#[derive(Debug, Clone)]
pub enum NewProfileViewMessage {
    SelectProcess(usize, XmbclWindow),
    ChangeProfileName(String),
}

#[derive(Debug, Clone)]
pub enum EditProfileViewMessage {}

#[derive(Debug, Clone)]
pub enum UiMessage {
    Loading,
    Loaded,
    About,
    SelectTheme(Theme),
    GetWindows(bool),
    WindowsLoaded(Vec<XmbclWindow>),
    BackendEvent(BackendEvent),
    DebugConsumeEvent,
    ProfileList(ProfilesViewMessage),
    LayersView(LayersViewMessage),
    NewProfileView(NewProfileViewMessage),
    EditProfileView(EditProfileViewMessage),
    ShowNewProfileDialog(bool),
    ShowEditProfileDialog(bool, usize),
    CreateProfile(String, Option<XmbclWindow>),
    RemoveSelectedProfile,
    Apply,
    Save,
    KeyPressed(Key),
    SimKey(Trigger, usize),
}
