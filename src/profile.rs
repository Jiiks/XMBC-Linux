/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::widget::combo_box;
use serde::{Deserialize, Serialize};

use crate::{Layer, Rebind, backend::XmbclWindow};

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

    // Create the combo states post load
    pub fn post_load(&mut self) {
        for rebind in &mut self.layer.rebinds {
            rebind.state = combo_box::State::new(vec![
                Rebind::LeftClick,
                Rebind::RightClick,
                Rebind::MiddleClick,
                Rebind::ClickButton4,
                Rebind::ClickButton5,
                Rebind::MouseWheelTiltLeft,
                Rebind::MouseWheelTiltRight,
                Rebind::MouseWheelUp,
                Rebind::MouseWheelDown,
                Rebind::DoubleClick,
                Rebind::SimKey,
            ]);
        }
    }
}
