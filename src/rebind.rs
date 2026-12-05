/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use serde::{Deserialize, Serialize};

use crate::backend::Key;

#[derive(Default, Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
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
    SimKey,
}

impl Rebind {
    pub fn to_key(&self) -> Key {
        match self {
            Rebind::NoChange => Key::Unknown,
            Rebind::LeftClick => Key::MouseLeft,
            Rebind::RightClick => Key::MouseRight,
            Rebind::MiddleClick => Key::MouseMiddle,
            Rebind::ClickButton4 => Key::MouseSide1,
            Rebind::ClickButton5 => Key::MouseSide2,
            Rebind::MouseWheelTiltLeft => Key::MouseWheelLeft,
            Rebind::MouseWheelTiltRight => Key::MouseWheelRight,
            Rebind::MouseWheelUp => Key::MouseWheelUp,
            Rebind::MouseWheelDown => Key::MouseWheelDown,
            Rebind::DoubleClick => Key::MouseLeft, // TODO: Double click
            Rebind::SimKey => Key::Sim,
        }
    }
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
            Rebind::SimKey => "Simulated Key",
        })
    }
}
