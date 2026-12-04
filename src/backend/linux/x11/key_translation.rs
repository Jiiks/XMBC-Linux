/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use evdev::InputEvent;

use crate::backend::Key;
use crate::backend::Key::*;

#[rustfmt::skip]
#[allow(unused)]
pub fn to_linux_evdev(key: Key) -> u16 {
    match key {
        // Letters
        A => 30, B => 48, C => 46, D => 32, E => 18, F => 33, G => 34,
        H => 35, I => 23, J => 36, K => 37, L => 38, M => 50, N => 49,
        O => 24, P => 25, Q => 16, R => 19, S => 31, T => 20, U => 22,
        V => 47, W => 17, X => 45, Y => 21, Z => 44,

        // Digits
        Digit1 => 2, Digit2 => 3, Digit3 => 4, Digit4 => 5, Digit5 => 6,
        Digit6 => 7, Digit7 => 8, Digit8 => 9, Digit9 => 10, Digit0 => 11,

        // Function keys
        F1 => 59, F2 => 60, F3 => 61, F4 => 62, F5 => 63, F6 => 64,
        F7 => 65, F8 => 66, F9 => 67, F10 => 68, F11 => 87, F12 => 88,
        F13 => 183, F14 => 184, F15 => 185, F16 => 186, F17 => 187,
        F18 => 188, F19 => 189, F20 => 190, F21 => 191, F22 => 192,
        F23 => 193, F24 => 194,

        // Modifiers
        LeftShift => 42,
        RightShift => 54,
        LeftCtrl => 29,
        RightCtrl => 97,
        LeftAlt => 56,
        RightAlt => 100,
        LeftMeta => 125,
        RightMeta => 126,
        Fn => 0, // no standard evdev code

        // Navigation
        Up => 103,
        Down => 108,
        Left => 105,
        Right => 106,
        Home => 102,
        End => 107,
        PageUp => 104,
        PageDown => 109,

        // Editing
        Enter => 28,
        Escape => 1,
        Backspace => 14,
        Tab => 15,
        Space => 57,
        Insert => 110,
        Delete => 111,

        // Symbols
        Minus => 12,
        Equal => 13,
        LeftBracket => 26,
        RightBracket => 27,
        Backslash => 43,
        Semicolon => 39,
        Apostrophe => 40,
        Grave => 41,
        Comma => 51,
        Period => 52,
        Slash => 53,

        // Numpad
        NumLock => 69,
        NumpadDivide => 98,
        NumpadMultiply => 55,
        NumpadSubtract => 74,
        NumpadAdd => 78,
        NumpadEnter => 96,
        NumpadDecimal => 83,
        Numpad0 => 82,
        Numpad1 => 79,
        Numpad2 => 80,
        Numpad3 => 81,
        Numpad4 => 75,
        Numpad5 => 76,
        Numpad6 => 77,
        Numpad7 => 71,
        Numpad8 => 72,
        Numpad9 => 73,

        // System
        PrintScreen => 99,
        ScrollLock => 70,
        Pause => 119,
        CapsLock => 58,
        ContextMenu => 127,

        // Mouse
        MouseLeft => 272,
        MouseRight => 273,
        MouseMiddle => 274,
        MouseSide1 => 275,
        MouseSide2 => 276,
        MouseWheelUp => 0,   // handled via REL_WHEEL
        MouseWheelDown => 0,
        MouseWheelLeft => 0,
        MouseWheelRight => 0,

        // Media
        MediaPlayPause => 164,
        MediaStop => 166,
        MediaNext => 163,
        MediaPrev => 165,
        VolumeUp => 115,
        VolumeDown => 114,
        VolumeMute => 113,

        // ISO / OEM
        IntlBackslash => 86,
        IntlRo => 89,
        IntlYen => 124,
        KanaMode => 88,
        KanjiMode => 148,

        Unknown => 0,
        _ => 0, // TODO Missing ones
    }
}

#[rustfmt::skip]
#[allow(unused)]
pub fn from_linux_evdev_key(key: evdev::KeyCode) -> Key {
    from_linux_evdev_keycode(key.code())
}

#[rustfmt::skip]
#[allow(unused)]
pub fn from_linux_evdev_keycode(key_code: u16) -> Key {
    match key_code {
        // -------------------------
        // Letters
        // -------------------------
        30 => A, 48 => B, 46 => C, 32 => D, 18 => E, 33 => F, 34 => G,
        35 => H, 23 => I, 36 => J, 37 => K, 38 => L, 50 => M, 49 => N,
        24 => O, 25 => P, 16 => Q, 19 => R, 31 => S, 20 => T, 22 => U,
        47 => V, 17 => W, 45 => X, 21 => Y, 44 => Z,

        // -------------------------
        // Digits
        // -------------------------
        2 => Digit1, 3 => Digit2, 4 => Digit3, 5 => Digit4, 6 => Digit5,
        7 => Digit6, 8 => Digit7, 9 => Digit8, 10 => Digit9, 11 => Digit0,

        // -------------------------
        // Function keys
        // -------------------------
        59 => F1, 60 => F2, 61 => F3, 62 => F4, 63 => F5, 64 => F6,
        65 => F7, 66 => F8, 67 => F9, 68 => F10, 87 => F11, 88 => F12,
        183 => F13, 184 => F14, 185 => F15, 186 => F16, 187 => F17,
        188 => F18, 189 => F19, 190 => F20, 191 => F21, 192 => F22,
        193 => F23, 194 => F24,

        // -------------------------
        // Modifiers
        // -------------------------
        42 => LeftShift,
        54 => RightShift,
        29 => LeftCtrl,
        97 => RightCtrl,
        56 => LeftAlt,
        100 => RightAlt,
        125 => LeftMeta,
        126 => RightMeta,

        // -------------------------
        // Navigation
        // -------------------------
        103 => Up,
        108 => Down,
        105 => Left,
        106 => Right,
        102 => Home,
        107 => End,
        104 => PageUp,
        109 => PageDown,

        // -------------------------
        // Editing
        // -------------------------
        28 => Enter,
        1 => Escape,
        14 => Backspace,
        15 => Tab,
        57 => Space,
        110 => Insert,
        111 => Delete,

        // -------------------------
        // Symbols
        // -------------------------
        12 => Minus,
        13 => Equal,
        26 => LeftBracket,
        27 => RightBracket,
        43 => Backslash,
        39 => Semicolon,
        40 => Apostrophe,
        41 => Grave,
        51 => Comma,
        52 => Period,
        53 => Slash,

        // -------------------------
        // Numpad
        // -------------------------
        69 => NumLock,
        98 => NumpadDivide,
        55 => NumpadMultiply,
        74 => NumpadSubtract,
        78 => NumpadAdd,
        96 => NumpadEnter,
        83 => NumpadDecimal,
        82 => Numpad0,
        79 => Numpad1,
        80 => Numpad2,
        81 => Numpad3,
        75 => Numpad4,
        76 => Numpad5,
        77 => Numpad6,
        71 => Numpad7,
        72 => Numpad8,
        73 => Numpad9,

        // -------------------------
        // System
        // -------------------------
        99 => PrintScreen,
        70 => ScrollLock,
        119 => Pause,
        58 => CapsLock,
        127 => ContextMenu,

        // -------------------------
        // Mouse buttons
        // -------------------------
        272 => MouseLeft,
        273 => MouseRight,
        274 => MouseMiddle,
        275 => MouseSide1,
        276 => MouseSide2,

        // -------------------------
        // Media keys
        // -------------------------
        164 => MediaPlayPause,
        166 => MediaStop,
        163 => MediaNext,
        165 => MediaPrev,
        115 => VolumeUp,
        114 => VolumeDown,
        113 => VolumeMute,

        // -------------------------
        // ISO / OEM
        // -------------------------
        86 => IntlBackslash,
        89 => IntlRo,
        124 => IntlYen,
        88 => KanaMode,
        148 => KanjiMode,

        // -------------------------
        // Fallback
        // -------------------------
        _ => Unknown,
    }
}

#[rustfmt::skip]
#[allow(unused)]
pub fn from_linux_evdev_rel(code: u16) -> Key {
    match code {
        0x00 => Key::RelX,
        0x01 => Key::RelY,
        0x02 => Key::RelZ,
        0x03 => Key::RelRX,
        0x04 => Key::RelRZ,
        0x05 => Key::RelRZ,
        0x06 => Key::RelHWheel,
        0x07 => Key::RelDial,
        0x08 => Key::RelWheel,
        0x09 => Key::RelMisc,
        0x0a => Key::RelReserved,
        0x0b => Key::RelWheelHiRes,
        0x0c => Key::RelHWheelHiRes,
        _ => Key::Unknown
    }
}

#[rustfmt::skip]
#[allow(unused)]
pub fn from_linux_evdev_abs(code: u16) -> Key {
    match code {
        0x00 => Key::RelX,
        0x01 => Key::RelY,
        0x02 => Key::RelZ,
        0x03 => Key::RelRX,
        0x04 => Key::RelRZ,
        0x05 => Key::RelRZ,
        0x06 => Key::RelHWheel,
        0x07 => Key::RelDial,
        0x08 => Key::RelWheel,
        0x09 => Key::RelMisc,
        0x0a => Key::RelReserved,
        0x0b => Key::RelWheelHiRes,
        0x0c => Key::RelHWheelHiRes,
        _ => Key::Unknown
    }
}

#[allow(unused)]
pub enum Input {
    Key(Key),
    Rel(Key),
    Abs(Key),
    Other,
}

impl From<InputEvent> for Input {
    fn from(e: InputEvent) -> Self {
        match e.event_type() {
            evdev::EventType::KEY => Input::Key(from_linux_evdev_keycode(e.code())),
            evdev::EventType::RELATIVE => Input::Rel(from_linux_evdev_rel(e.code())),
            evdev::EventType::ABSOLUTE => Input::Abs(from_linux_evdev_abs(e.code())),
            _ => Input::Other,
        }
    }
}
