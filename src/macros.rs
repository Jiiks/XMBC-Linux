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
    (@cond [$($cond:tt)*] ? $($rest:tt)*) => {
        $crate::tern!(@true [$($cond)*] [] $($rest)*)
    };
    (@cond [$($cond:tt)*] $next:tt $($rest:tt)*) => {
        $crate::tern!(@cond [$($cond)* $next] $($rest)*)
    };
    (@true [$($cond:tt)*] [$($true_val:tt)*] : $false_val:expr) => {
        if $($cond)* { $($true_val)* } else { $false_val }
    };
    (@true [$($cond:tt)*] [$($true_val:tt)*] $next:tt $($rest:tt)*) => {
        $crate::tern!(@true [$($cond)*] [$($true_val)* $next] $($rest)*)
    };

    ($($tokens:tt)*) => {
        $crate::tern!(@cond [] $($tokens)*)
    };
}
