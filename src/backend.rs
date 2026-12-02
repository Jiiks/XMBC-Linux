/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use cfg_if::cfg_if;

mod common;
pub use common::*;

cfg_if! {
    if #[cfg(target_os = "linux")] {
        mod linux;
        pub use linux::*;
    } else if #[cfg(target_os = "windows")] {
        compile_error!("windows is not supported yet!");
    } else if #[cfg(target_os = "macos")] {
        compile_error!("macos is not supported yet!");
    }
}

#[allow(unused)]
/// Windowing trait
pub trait TWindowing {
    fn list_windows(&mut self, refresh: bool) -> Vec<XmbclWindow>;
    fn get_active_window(&mut self) -> Option<XmbclWindow>;
    fn get_window_class(&self, id: u32) -> Option<(String, String)>;
    fn get_active_window_id(&self) -> Option<u32>;
    //fn subscribe(&mut self) -> Receiver<XmbclWindow>;
    fn on_window_focus_changed<F>(&mut self, cb: F)
    where
        F: Fn(XmbclWindow) + Send + 'static;
}

// TODO: Reimplement this
//#[allow(dead_code)]
//const _: () = {
//    fn assert_impl<T: TWindowing>() {}
//    fn check() {
//        assert_impl::<Windowing>();
//    }
//};
