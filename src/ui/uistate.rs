/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::Theme;
use serde::{Deserialize, Serialize};

use crate::{
    Profile,
    backend::{Trigger, XmbclWindow},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiState {
    #[serde(with = "crate::serde_theme")]
    pub current_theme: Option<Theme>,
    pub selected_profile_index: usize,
    pub profiles: Vec<Profile>,
    #[serde(skip)]
    pub device_name: Option<String>,
    #[serde(skip)]
    pub windows: Vec<XmbclWindow>,
    #[serde(skip)]
    pub simkey: Option<usize>,
    #[serde(skip)]
    pub simkey_trigger: Trigger,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            current_theme: Some(Theme::Dark),
            selected_profile_index: 0,
            profiles: vec![],
            device_name: None,
            windows: vec![],
            simkey: None,
            simkey_trigger: Trigger::None,
        }
    }
}

impl UiState {
    pub fn select_profile(&mut self, index: usize) {
        self.selected_profile_index = index;
    }

    pub fn profile_by_index_mut(&mut self, index: usize) -> Option<&mut Profile> {
        self.profiles.get_mut(index)
    }
    pub fn selected_ui_profile(&self) -> Option<&Profile> {
        self.profiles.get(self.selected_profile_index)
    }
    pub fn selected_ui_profile_mut(&mut self) -> Option<&mut Profile> {
        self.profiles.get_mut(self.selected_profile_index)
    }
    #[allow(unused)]
    pub fn ui_profile_by_index_mut(&mut self, index: usize) -> Option<&mut Profile> {
        self.profiles.get_mut(index)
    }

    pub fn add_profile(&mut self, profile: Profile) {
        self.profiles.push(profile);
    }

    pub fn add_profile_for(&mut self, name: String, window: XmbclWindow) {
        let profile = Profile::new(name, window);
        self.profiles.push(profile);
    }

    pub fn remove_profile(&mut self, index: usize) {
        if index < self.profiles.len() {
            self.profiles.remove(index);
            if self.selected_profile_index >= self.profiles.len() && !self.profiles.is_empty() {
                self.selected_profile_index = self.profiles.len() - 1;
            }
        }
    }

    pub fn update_mappings(&mut self) {
        for profile in &mut self.profiles {
            profile.layer.rb_map = profile
                .layer
                .rebinds
                .iter()
                .map(|kb| kb.to_trigger_rebind())
                .collect();
        }
    }
}
