//! 🤚️ Layout `pan` utility (the Canvas2d hosts know its primary-drag pan under the `HOST_PAN_TOKEN` meta utility): a primary drag pans, and the wheel zooms, the camera of the one window it is active in; both commit into that window's config.

use semio_plugin::{UtilityCategory, UtilityDefinition};
use semio_ui_locale::LocalizedLabel;

pub const UTILITY_ID: &str = "pan";
pub const HOST_PAN_TOKEN: &str = "transformMove";

/// 🧱️ Stitched into the layout app manifest; Blueprint and Preview list it in their `utilities`.
pub fn definition() -> UtilityDefinition {
    UtilityDefinition {
        category: Some(UtilityCategory::Utilities),
        allows_actions_while_active: true,
        keys: Some("h".into()),
        cursor: Some("grab".into()),
        ..UtilityDefinition::new(UTILITY_ID, LocalizedLabel::native("Pan", "Verschieben"), "hand")
    }
}
