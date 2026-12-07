/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

#[allow(unused)]
pub const XMBCL_VERSION: &str = env!("CARGO_PKG_VERSION");
#[allow(unused)]
pub const OWN_WINDOW_CLASS: &str = "__XMBCL__";
#[allow(unused)]
pub const XMBCL_WINDOW_TITLE: &str = concat!("XMBCL - v", env!("CARGO_PKG_VERSION"));
#[allow(unused)]
pub const GIT: &str = "https://github.com/Jiiks/XMBC-Linux";

pub mod user_config;
