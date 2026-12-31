//! 🗺️ The read-only layout canvas.

use crate::Nest2dSnapshot;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest2d-view-layout";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest2d.view.layout";

/// 🧱️ The window kind.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW.into(),
        label: LocalizedLabel::native("Layout", "Anordnung"),
        body_key: BODY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "layout-dashboard".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
        interactions: Vec::new(),
    }
}

/// 🖼️ Paints the document without marks.
pub fn render(document: &Nest2dSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let linear = super::super::super::linear_result(document);
    let marks = crate::scene::paint::Marks { labels: true, linear, ..Default::default() };
    let scene = semio_plugin::Canvas2dScene::base(0.0, 0.0, 1.0, crate::scene::paint::layers(document, &marks, locale));
    semio_plugin::scene_surface(WINDOW, semio_ui_contract::SurfaceKind::Canvas2d, &scene, semio_plugin::surface_name(locale, "Nesting layout", "Verschachtelung"), None)
}
