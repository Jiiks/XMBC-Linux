/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use serde::{Deserialize, Serialize};

use crate::backend::Key;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Remap {
    pub from: Key,
    pub from_value: i32,
    pub to: Key,
    pub to_value: i32,
}
