/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use std::collections::HashMap;

use iced::widget::combo_box;
use serde::{Deserialize, Serialize};

use crate::{
    Rebind, Remap,
    backend::{Key, Trigger},
    ui::RebindCombo,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layer {
    pub name: String,
    #[serde(skip)]
    pub rebind_combo_box: combo_box::State<Rebind>, // This is not even used but I think it's needed for the future
    pub rebinds: Vec<RebindCombo>,
    pub remaps: Vec<Remap>,
    pub rb_map: HashMap<Trigger, Key>,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            name: "Default Layer".into(),
            rebind_combo_box: combo_box::State::new(vec![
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
            ]),
            rebinds: vec![
                RebindCombo::new(Trigger::Key(Key::MouseLeft)),
                RebindCombo::new(Trigger::Key(Key::MouseRight)),
                RebindCombo::new(Trigger::Key(Key::MouseMiddle)),
                RebindCombo::new(Trigger::Key(Key::MouseSide1)),
                RebindCombo::new(Trigger::Key(Key::MouseSide2)),
                RebindCombo::new(Trigger::WheelLeft),
                RebindCombo::new(Trigger::WheelRight),
                RebindCombo::new(Trigger::WheelUp),
                RebindCombo::new(Trigger::WheelDown),
            ],
            remaps: vec![],
            rb_map: HashMap::new(),
        }
    }
}
