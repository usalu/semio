//! 🗺️ The layout canvas: stock sheets, holes, zones, placed copies, a run preview and the measuring tape.

use crate::editor::nest2d::config::Nest2dConfig;
use crate::scene::paint::{layers, Marks};
use crate::Nest2dSnapshot;
use semio_plugin::{scene_surface, BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest2d-layout";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest2d.layout";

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

/// 🖼️ Paints the document with this client's marks under its camera.
pub fn render(document: &Nest2dSnapshot, config: &Nest2dConfig, marks: &Marks, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let scene = semio_plugin::Canvas2dScene::base(config.camera_x, config.camera_y, config.camera_zoom, layers(document, marks, locale));
    scene_surface(WINDOW, semio_ui_contract::SurfaceKind::Canvas2d, &scene, semio_plugin::surface_name(locale, "Nesting layout", "Verschachtelung"), None)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
