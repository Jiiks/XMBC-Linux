/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use std::path::PathBuf;

use anyhow::Context;
use iced::{Size, window};
use ron::ser::PrettyConfig;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
pub enum CfgPos {
    Default,
    Centered,
    Specific { x: f32, y: f32 },
}

impl From<window::Position> for CfgPos {
    fn from(p: window::Position) -> Self {
        match p {
            window::Position::Specific(point) => CfgPos::Specific {
                x: point.x,
                y: point.y,
            },
            window::Position::Default
            | window::Position::Centered
            | window::Position::SpecificWith(_) => CfgPos::Default,
        }
    }
}

impl From<CfgPos> for window::Position {
    fn from(p: CfgPos) -> Self {
        match p {
            CfgPos::Default => window::Position::Default,
            CfgPos::Centered => window::Position::Centered,
            CfgPos::Specific { x, y } => window::Position::Specific(iced::Point { x, y }),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
pub struct CfgSize {
    pub width: f32,
    pub height: f32,
}

impl From<Size> for CfgSize {
    fn from(s: Size) -> Self {
        Self {
            width: s.width,
            height: s.height,
        }
    }
}

impl From<CfgSize> for Size {
    fn from(s: CfgSize) -> Self {
        Self {
            width: s.width,
            height: s.height,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    pub window_size: CfgSize,
    pub window_pos: CfgPos,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            window_size: CfgSize {
                width: 800.0,
                height: 600.0,
            },
            window_pos: CfgPos::Centered,
        }
    }
}

impl UserConfig {
    fn path() -> PathBuf {
        // TODO: For now just xmbcl_cfg.ron next to app
        "xmbcl_cfg.ron".into()
    }

    pub fn load_or_default() -> anyhow::Result<Self> {
        let path = Self::path();
        if path.exists() {
            println!("Loading config from {}", path.display());
            let data = std::fs::read_to_string(&path)
                .with_context(|| format!("Failed to read config file at {}", path.display()))?;

            let cfg = ron::from_str::<Self>(&data)
                .with_context(|| format!("Failed to parse config file at {}", path.display()))?;

            println!("Loaded config from {}", path.display());
            return Ok(cfg);
        }

        println!("No config file found; creating default config");
        let cfg = Self::default();
        cfg.save()?;
        Ok(cfg)
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::path();

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).with_context(|| {
                format!("Failed to create config directory {}", parent.display())
            })?;
        }

        let ron_string = ron::ser::to_string_pretty(self, PrettyConfig::default())
            .context("Failed to serialize config")?;

        std::fs::write(&path, ron_string)
            .with_context(|| format!("Failed to write config to {}", path.display()))?;

        Ok(())
    }
}
