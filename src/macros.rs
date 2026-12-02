/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

#[macro_export]
macro_rules! vprintln {
    ($($arg:tt)*) => {
        #[cfg(feature = "ultra-verbose")]
        println!($($arg)*);
    };
}

#[macro_export]
macro_rules! tern {
    ($cond:tt ? $true_val:tt : $false_val:expr) => {
        if $cond { $true_val } else { $false_val }
    };
}
