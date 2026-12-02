/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::Theme;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub fn serialize<S>(theme: &Option<Theme>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let name = theme.as_ref().map(|t| t.to_string());
    name.serialize(serializer)
}

pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Theme>, D::Error>
where
    D: Deserializer<'de>,
{
    let name: Option<String> = Option::deserialize(deserializer)?;
    Ok(name.and_then(|n| Theme::ALL.iter().find(|t| t.to_string() == n).cloned()))
}
