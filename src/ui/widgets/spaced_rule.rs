/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::{
    Element, Length, Pixels,
    widget::{column, row, rule, space},
};

#[derive(Debug, Clone)]
pub struct SpacedRule {
    size: Pixels,
    spacing: Length,
    vertical: bool,
}

impl SpacedRule {
    pub fn vertical(size: impl Into<Pixels>) -> Self {
        Self {
            size: size.into(),
            spacing: 0.into(),
            vertical: true,
        }
    }

    pub fn horizontal(size: impl Into<Pixels>) -> Self {
        Self {
            size: size.into(),
            spacing: 0.into(),
            vertical: false,
        }
    }

    pub fn spacing(mut self, px: impl Into<Length>) -> Self {
        self.spacing = px.into();
        self
    }

    pub fn into_element<'a, Message: 'a>(self) -> Element<'a, Message> {
        if self.vertical {
            row![
                space().width(self.spacing),
                rule::vertical(self.size),
                space().width(self.spacing)
            ]
            .into()
        } else {
            column![
                space().height(self.spacing),
                rule::horizontal(self.size),
                space().height(self.spacing)
            ]
            .into()
        }
    }
}

impl<'a, Message: 'a> From<SpacedRule> for Element<'a, Message> {
    fn from(rule: SpacedRule) -> Self {
        rule.into_element()
    }
}
