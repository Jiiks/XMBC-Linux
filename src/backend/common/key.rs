/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use serde::{Deserialize, Serialize};
use strum_macros::Display;

#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, Serialize, Deserialize)]
pub enum Trigger {
    Key(Key),
    WheelUp,
    WheelDown,
    WheelLeft,
    WheelRight,
    None
}

#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, Serialize, Deserialize)]
pub enum Key {
    // -------------------------
    // Alphanumeric
    // -------------------------
    A, B, C, D, E, F, G,
    H, I, J, K, L, M, N,
    O, P, Q, R, S, T, U,
    V, W, X, Y, Z,

    Digit0, Digit1, Digit2,
    Digit3, Digit4, Digit5,
    Digit6, Digit7, Digit8,
    Digit9,

    // -------------------------
    // Function keys
    // -------------------------
    F1,  F2,  F3,  F4,  F5,  F6,
    F7,  F8,  F9,  F10, F11, F12,
    F13, F14, F15, F16, F17, F18,
    F19, F20, F21, F22, F23, F24,

    // -------------------------
    // Modifiers
    // -------------------------
    LeftShift, RightShift,
    LeftCtrl,  RightCtrl,
    LeftAlt,   RightAlt,
    LeftMeta,  RightMeta,
    Fn,

    // -------------------------
    // Navigation
    // -------------------------
    Up,   Down, Left,   Right,
    Home, End,  PageUp, PageDown,

    // -------------------------
    // Editing
    // -------------------------
    Enter, Escape, Backspace, Tab,
    Space, Insert, Delete,

    // -------------------------
    // Symbols (physical keys)
    // -------------------------
    Minus,       Equal,
    LeftBracket, RightBracket,
    Backslash,   Semicolon,
    Apostrophe,  Grave,       // `~ or § or ^ depending on layout
    Comma,       Period, 
    Slash,

    // -------------------------
    // Numpad
    // -------------------------
    NumLock,        NumpadDivide, NumpadMultiply,
    NumpadSubtract, NumpadAdd,    NumpadEnter,
    NumpadDecimal,

    Numpad0, Numpad1, Numpad2,
    Numpad3, Numpad4, Numpad5,
    Numpad6, Numpad7, Numpad8,
    Numpad9,

    // -------------------------
    // System keys
    // -------------------------
    PrintScreen, ScrollLock,
    Pause,       CapsLock,
    ContextMenu,

    // -------------------------
    // Mouse
    // -------------------------
    MouseLeft,      MouseRight, MouseMiddle,
    MouseSide1,     MouseSide2,
    MouseWheelUp,   MouseWheelDown,
    MouseWheelLeft, MouseWheelRight,
    RelX, RelY, RelZ,
    RelRX, RelRY, RelRZ,
    RelWheel, RelHWheel,
    RelDial, RelMisc,
    RelReserved,
    RelWheelHiRes, RelHWheelHiRes,

    // -------------------------
    // Media keys
    // -------------------------
    MediaPlayPause, MediaStop,
    MediaNext,      MediaPrev,
    VolumeUp,       VolumeDown, VolumeMute,

    // -------------------------
    // ISO / OEM variants
    // -------------------------
    IntlBackslash,   // ISO key next to left shift
    IntlRo,          // Japanese
    IntlYen,         // Japanese
    KanaMode,
    KanjiMode,

    // -------------------------
    // Unknown / unmapped
    // -------------------------
    Unknown,
}

impl Key {
    pub fn is_mouse_button(self) -> bool {
        matches!(self, Key::MouseLeft | Key::MouseRight | Key::MouseMiddle)
    }
}
