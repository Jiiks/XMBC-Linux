/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

mod app;
mod bootstrap;
pub use bootstrap::bootstrap;
mod theme;
mod uimessage;
mod uistate;
pub use uistate::UiState;
mod views;
mod widgets;
pub use theme::Theme;
pub use widgets::*;
