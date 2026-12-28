//! 📋️ Read-only Block 5D plan window.

use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

pub const WINDOW_KIND_ID: &str = "block5d-view-board";
pub const BODY_KEY: &str = "block5d.view.board";

/// 🧱️ Declares the read-only plan surface.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None, id: WINDOW_KIND_ID.into(), label: LocalizedLabel::native("Plan", "Grundriss"),
        body_key: BODY_KEY.into(), surface_kind: SurfaceKind::Canvas2d, icon_id: "layout-grid".into(),
        options: WindowOptions::default(), actions: Vec::new(), utilities: Vec::new(), interactions: Vec::new(),
        params_schema: None, artifact_snapshot_schema: None, input_event_schema: None, output_schema: None, capabilities: Vec::new(),
    }
}

/// 👁️ Renders the authored plan without an editing or picking domain.
pub fn render(document: &Block5dSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    semio_plugin::scene_surface(BODY_KEY, semio_plugin::app::SurfaceKind::Canvas2d, &semio_s_artifact_block_5d_model::canvas_scene(document, false), semio_plugin::surface_name(locale, "Plan", "Grundriss"), None)
}
