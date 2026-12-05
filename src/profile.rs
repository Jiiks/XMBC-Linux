/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use serde::{Deserialize, Serialize};

use crate::{Layer, backend::XmbclWindow};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub enabled: bool,
    pub window_class: String,
    pub layer: Layer,
}

impl Profile {
    pub fn new(name: String, win: XmbclWindow) -> Self {
        Self {
            name,
            enabled: false,
            window_class: win.class,
            layer: Layer::default(),
        }
    }

    pub fn post_load(&mut self) {}
}
