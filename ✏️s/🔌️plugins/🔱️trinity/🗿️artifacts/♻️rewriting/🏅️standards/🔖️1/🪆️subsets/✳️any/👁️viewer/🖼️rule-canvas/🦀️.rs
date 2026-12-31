//! 🖼️ Trinity Rewriting viewer — one drawn side of the rule, read-only, with the same role marks as the editor.

use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::viewer::rewriting::rule_views::{rule_view, RuleSide};
use semio_plugin::plugin_app_close_prelude::SurfaceKind as SemanticSurfaceKind;
use semio_plugin::{BuiltNode, Locale, UiAssemblyResult};

#[path = "board.rs"]
mod board;
pub use board::{board_handle_id, board_handle_parts, board_scene, board_wildcard_handle_id};

pub const WINDOW_LEFT: &str = "trinity-rewriting-view-left";
pub const WINDOW_RIGHT: &str = "trinity-rewriting-view-right";
pub const BODY_LEFT: &str = "trinity.rewriting.view.left";
pub const BODY_RIGHT: &str = "trinity.rewriting.view.right";

/// 👁️ The scene of one side.
pub fn render(state: &RewritingSnapshot, side: RuleSide, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let view = rule_view(&state.rule, &state.rule_layout, side, locale);
    let (surface, name) = match side {
        RuleSide::Left => (BODY_LEFT, semio_plugin::surface_name(locale, "Rule left side", "Regel linke Seite")),
        RuleSide::Right => (BODY_RIGHT, semio_plugin::surface_name(locale, "Rule right side", "Regel rechte Seite")),
    };
    let scene = board_scene(view, r#"{"x":0,"y":0,"zoom":1}"#.into(), false);
    semio_plugin::scene_surface(surface, SemanticSurfaceKind::Board2d, &scene, name, None)
}
