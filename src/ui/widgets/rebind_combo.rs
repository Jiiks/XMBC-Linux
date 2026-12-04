/*
 * ====================================================================
 * XMBCL - https://github.com/Jiiks/XMBC-Linux
 * Copyright (c) 2026-present Alexei Stukov - https://github.com/Jiiks
 * MIT License
 * ====================================================================
 */

use iced::{Element, widget::combo_box};
use serde::{Deserialize, Serialize};

use crate::{
    Rebind,
    backend::{Key, Trigger},
    ui::uimessage::UiMessage,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebindCombo {
    #[serde(skip)] // FIXME: FIX IT
    pub state: combo_box::State<Rebind>, // How is this loaded?
    pub selected: Option<Rebind>,
    pub trigger: Trigger,
}

//impl Default for RebindCombo {
//    fn default() -> Self {
//        Self::new()
//    }
//}

impl RebindCombo {
    pub fn new(trigger: Trigger) -> Self {
        Self {
            state: combo_box::State::new(vec![
                Rebind::LeftClick,
                Rebind::RightClick,
                Rebind::MiddleClick,
                Rebind::ClickButton4,
                Rebind::ClickButton5,
                Rebind::MouseWheelTiltLeft,
                Rebind::MouseWheelTiltRight,
                Rebind::MouseWheelUp,
                Rebind::MouseWheelDown,
                Rebind::DoubleClick,
            ]),
            selected: None,
            trigger,
        }
    }

    pub fn view<'a>(
        &'a self,
        on_change: impl Fn(Rebind) -> UiMessage + 'a + 'static,
    ) -> Element<'a, UiMessage> {
        combo_box(
            &self.state,
            "** No Change **",
            self.selected.as_ref(),
            on_change,
        )
        .into()
    }

    pub fn to_trigger_rebind(&self) -> (Trigger, Key) {
        if let Some(rb) = self.selected {
            (self.trigger, rb.to_key())
        } else {
            (self.trigger, Key::Unknown)
        }
    }
}
