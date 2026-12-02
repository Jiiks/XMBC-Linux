/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Rebind {
    #[default]
    NoChange,
    LeftClick,
    RightClick,
    MiddleClick,
    ClickButton4,
    ClickButton5,
    MouseWheelTiltLeft,
    MouseWheelTiltRight,
    MouseWheelUp,
    MouseWheelDown,
    DoubleClick,
}

impl std::fmt::Display for Rebind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Rebind::NoChange => "** NO CHANGE **",
            Rebind::LeftClick => "Left Click",
            Rebind::RightClick => "Right Click",
            Rebind::MiddleClick => "Middle Click",
            Rebind::ClickButton4 => "Click Button 4",
            Rebind::ClickButton5 => "Click Button 5",
            Rebind::MouseWheelTiltLeft => "Mouse Wheel Tilt Left",
            Rebind::MouseWheelTiltRight => "Mouse Wheel Tilt Right",
            Rebind::MouseWheelUp => "Mouse Wheel Up",
            Rebind::MouseWheelDown => "Mouse Wheel Down",
            Rebind::DoubleClick => "Double Click",
        })
    }
}
