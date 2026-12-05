/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::keyboard::key::{Code, Physical};
use serde::{Deserialize, Serialize};
use strum_macros::Display;

#[rustfmt::skip]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Display, Serialize, Deserialize)]
pub enum Trigger {
    Key(Key),
    WheelUp,
    WheelDown,
    WheelLeft,
    WheelRight,
    #[default]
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
    Unknown, Sim
}

impl Key {
    pub fn is_mouse_button(self) -> bool {
        matches!(self, Key::MouseLeft | Key::MouseRight | Key::MouseMiddle)
    }
}
impl From<Physical> for Key {
    fn from(physical: Physical) -> Self {
        match physical {
            Physical::Code(code) => Key::from(code),
            Physical::Unidentified(_) => Key::Unknown,
        }
    }
}

impl From<Code> for Key {
    fn from(code: Code) -> Self {
        match code {
            // Alphanumeric
            Code::KeyA => Key::A,
            Code::KeyB => Key::B,
            Code::KeyC => Key::C,
            Code::KeyD => Key::D,
            Code::KeyE => Key::E,
            Code::KeyF => Key::F,
            Code::KeyG => Key::G,
            Code::KeyH => Key::H,
            Code::KeyI => Key::I,
            Code::KeyJ => Key::J,
            Code::KeyK => Key::K,
            Code::KeyL => Key::L,
            Code::KeyM => Key::M,
            Code::KeyN => Key::N,
            Code::KeyO => Key::O,
            Code::KeyP => Key::P,
            Code::KeyQ => Key::Q,
            Code::KeyR => Key::R,
            Code::KeyS => Key::S,
            Code::KeyT => Key::T,
            Code::KeyU => Key::U,
            Code::KeyV => Key::V,
            Code::KeyW => Key::W,
            Code::KeyX => Key::X,
            Code::KeyY => Key::Y,
            Code::KeyZ => Key::Z,

            Code::Digit0 => Key::Digit0,
            Code::Digit1 => Key::Digit1,
            Code::Digit2 => Key::Digit2,
            Code::Digit3 => Key::Digit3,
            Code::Digit4 => Key::Digit4,
            Code::Digit5 => Key::Digit5,
            Code::Digit6 => Key::Digit6,
            Code::Digit7 => Key::Digit7,
            Code::Digit8 => Key::Digit8,
            Code::Digit9 => Key::Digit9,

            // Function keys
            Code::F1 => Key::F1,
            Code::F2 => Key::F2,
            Code::F3 => Key::F3,
            Code::F4 => Key::F4,
            Code::F5 => Key::F5,
            Code::F6 => Key::F6,
            Code::F7 => Key::F7,
            Code::F8 => Key::F8,
            Code::F9 => Key::F9,
            Code::F10 => Key::F10,
            Code::F11 => Key::F11,
            Code::F12 => Key::F12,
            Code::F13 => Key::F13,
            Code::F14 => Key::F14,
            Code::F15 => Key::F15,
            Code::F16 => Key::F16,
            Code::F17 => Key::F17,
            Code::F18 => Key::F18,
            Code::F19 => Key::F19,
            Code::F20 => Key::F20,
            Code::F21 => Key::F21,
            Code::F22 => Key::F22,
            Code::F23 => Key::F23,
            Code::F24 => Key::F24,

            // Modifiers (iced uses SuperLeft/SuperRight for Meta)
            Code::ShiftLeft => Key::LeftShift,
            Code::ShiftRight => Key::RightShift,
            Code::ControlLeft => Key::LeftCtrl,
            Code::ControlRight => Key::RightCtrl,
            Code::AltLeft => Key::LeftAlt,
            Code::AltRight => Key::RightAlt,
            Code::SuperLeft | Code::Meta => Key::LeftMeta,
            Code::SuperRight => Key::RightMeta,
            Code::Fn => Key::Fn,

            // Navigation
            Code::ArrowUp => Key::Up,
            Code::ArrowDown => Key::Down,
            Code::ArrowLeft => Key::Left,
            Code::ArrowRight => Key::Right,
            Code::Home => Key::Home,
            Code::End => Key::End,
            Code::PageUp => Key::PageUp,
            Code::PageDown => Key::PageDown,

            // Editing
            Code::Enter => Key::Enter,
            Code::Escape => Key::Escape,
            Code::Backspace => Key::Backspace,
            Code::Tab => Key::Tab,
            Code::Space => Key::Space,
            Code::Insert => Key::Insert,
            Code::Delete => Key::Delete,

            // Symbols (physical keys)
            Code::Minus => Key::Minus,
            Code::Equal => Key::Equal,
            Code::BracketLeft => Key::LeftBracket,
            Code::BracketRight => Key::RightBracket,
            Code::Backslash => Key::Backslash,
            Code::Semicolon => Key::Semicolon,
            Code::Quote => Key::Apostrophe,
            Code::Backquote => Key::Grave,
            Code::Comma => Key::Comma,
            Code::Period => Key::Period,
            Code::Slash => Key::Slash,

            // Numpad
            Code::NumLock => Key::NumLock,
            Code::NumpadDivide => Key::NumpadDivide,
            Code::NumpadMultiply => Key::NumpadMultiply,
            Code::NumpadSubtract => Key::NumpadSubtract,
            Code::NumpadAdd => Key::NumpadAdd,
            Code::NumpadEnter => Key::NumpadEnter,
            Code::NumpadDecimal => Key::NumpadDecimal,
            Code::Numpad0 => Key::Numpad0,
            Code::Numpad1 => Key::Numpad1,
            Code::Numpad2 => Key::Numpad2,
            Code::Numpad3 => Key::Numpad3,
            Code::Numpad4 => Key::Numpad4,
            Code::Numpad5 => Key::Numpad5,
            Code::Numpad6 => Key::Numpad6,
            Code::Numpad7 => Key::Numpad7,
            Code::Numpad8 => Key::Numpad8,
            Code::Numpad9 => Key::Numpad9,

            // System keys
            Code::PrintScreen => Key::PrintScreen,
            Code::ScrollLock => Key::ScrollLock,
            Code::Pause => Key::Pause,
            Code::CapsLock => Key::CapsLock,
            Code::ContextMenu => Key::ContextMenu,

            // Media keys
            Code::MediaPlayPause => Key::MediaPlayPause,
            Code::MediaStop => Key::MediaStop,
            Code::MediaTrackNext => Key::MediaNext,
            Code::MediaTrackPrevious => Key::MediaPrev,
            Code::AudioVolumeUp => Key::VolumeUp,
            Code::AudioVolumeDown => Key::VolumeDown,
            Code::AudioVolumeMute => Key::VolumeMute,

            // ISO / OEM variants
            Code::IntlBackslash => Key::IntlBackslash,
            Code::IntlRo => Key::IntlRo,
            Code::IntlYen => Key::IntlYen,
            Code::KanaMode => Key::KanaMode,
            //Code::KanjiMode => Key::KanjiMode,
            _ => Key::Unknown,
        }
    }
}
