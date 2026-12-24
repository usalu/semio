//! 🪛️ The tools the 3D model window arms. A utility is host-owned window state, never a document operation.

use crate::windows::model::gestures::session::{DRAW_WINDOW_UTILITY, DRAW_ZONE_UTILITY, SELECT_UTILITY};
use semio_plugin::UtilityDefinition;
use semio_ui_locale::LocalizedLabel;

/// 🧰️ Select and move, draw a zone, draw a window.
pub fn definitions() -> Vec<UtilityDefinition> {
    [
        (SELECT_UTILITY, "Select and move", "Auswählen und verschieben", "mouse-pointer", "v"),
        (DRAW_ZONE_UTILITY, "Draw zone", "Zone zeichnen", "box", "z"),
        (DRAW_WINDOW_UTILITY, "Draw window", "Fenster zeichnen", "app-window", "w"),
    ]
    .into_iter()
    .map(|(id, en, de, icon, keys)| UtilityDefinition { keys: Some(keys.into()), allows_actions_while_active: true, ..UtilityDefinition::new(id, LocalizedLabel::native(en, de), icon) })
    .collect()
}
