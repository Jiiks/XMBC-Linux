/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use crate::backend::{Key, Trigger, XmbclWindow};

pub trait TBackEnd {
    fn mouse_click(&mut self, key: Key);
    fn process_inputs<F>(
        &mut self,
        should_pass_through: bool,
        is_remapped: F,
    ) -> anyhow::Result<()>
    where
        F: Fn(Trigger, i32) -> Option<Key>;
    fn get_device_name(&self) -> String;
    fn list_windows(&mut self, refresh: bool) -> anyhow::Result<Vec<XmbclWindow>>;
    fn get_focused_window(&mut self) -> Option<XmbclWindow>;
    fn get_focused_window_cached(&mut self) -> Option<XmbclWindow>;
    fn open_url(&self, url: &str) -> anyhow::Result<()>;
}
