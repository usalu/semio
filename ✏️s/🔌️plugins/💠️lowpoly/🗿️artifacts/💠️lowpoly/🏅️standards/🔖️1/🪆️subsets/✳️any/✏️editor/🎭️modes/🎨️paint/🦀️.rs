//! 🎨️ Lowpoly play app — the `paint` mode: a two-window layout (Model + UV) for paint-focused editing.
//! Reuses the edit mode's `model` window kind alongside its own `uv` window (sibling `🪟️windows/🖼️uv/`).

use crate::windows::model;
use crate::editor::lowpoly::modes::paint::windows::uv;
use semio_plugin::create_named_layout;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::NamedLayout;

pub const LOWPOLY_PLAY_MODE_PAINT: &str = "paint";
pub const LOWPOLY_PLAY_LAYOUT_PAINT: &str = "lowpoly-paint";

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::lowpoly::create_lowpoly_app`. `layout_id` binds
/// this mode directly to its named layout (equivalent to the pre-taxonomy builder's
/// `.mode_layout("paint", "lowpoly-paint")` post-hoc call — `ModeDefinition::layout_id` already carries
/// the same information through `mode_definition_to_spec`, so setting it here needs no separate
/// passthrough).
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: LOWPOLY_PLAY_MODE_PAINT.into(), label: LocalizedLabel::native("Paint", "Malen"), icon_id: "paintbrush".into(), tools: ["brush", "eraser", "fill", "eyedropper"].iter().map(|id| (*id).into()).collect(), layout_id: Some(LOWPOLY_PLAY_LAYOUT_PAINT.into()), commands: Vec::new() }
}

/// 🪟️ The two-window paint layout (Model 60% / UV 40%), registered as an app-level named layout.
pub fn layout() -> NamedLayout {
    create_named_layout(
        LOWPOLY_PLAY_LAYOUT_PAINT,
        LocalizedLabel::native("Paint", "Malen"),
        crate::lowpoly_layout(&[model::LOWPOLY_PLAY_WINDOW_MAIN, uv::LOWPOLY_PLAY_WINDOW_UV], &[0.6, 0.4]),
        "builtin",
        Some("paintbrush".into()),
        None,
    )
}
//#endregion 🔖️Definition

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
