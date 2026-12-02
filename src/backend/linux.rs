/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use cfg_if::cfg_if;

cfg_if! {
    if #[cfg(feature = "wayland")] {
        compile_error!("Wayland is not supported yet!");
    } else {
        mod x11;
        pub use x11::*;
    }
}
