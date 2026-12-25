//! 🧊️ The 3D layout: containers, copies, markers, the gizmo, the section and the loading step.

use crate::editor::nest3d::config::Nest3dConfig;
use crate::editor::nest3d::panels::artifact::DOMAIN;
use crate::scene::paint::{world, Marks};
use crate::Nest3dSnapshot;
use semio_framework_pack_json::json;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest3d-layout";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest3d.layout";

/// 🧱️ The window kind.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW.into(),
        label: LocalizedLabel::native("Layout", "Anordnung"),
        body_key: BODY.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "box".into(),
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

/// 🕹️ The selection lane: the picked copies and, while the transform tool is armed, a gizmo that moves and rotates them.
pub fn selection_json(config: &Nest3dConfig, selection: &[String]) -> String {
    let gumball = config.active_tool == crate::editor::nest3d::tools::transform::TOOL_ID && selection.iter().any(|id| id.contains('#'));
    semio_framework_pack_json::to_string(&json!({ "method": "rectangle", "mode": "replace", "ids": selection.to_vec(), "transformMode": "translate", "gumballActive": gumball, "gumballConfig": { "moveAxes": true, "movePlanes": true, "rotate": true, "scaleAxes": false, "scalePlanes": false, "scaleUniform": false } }))
}

/// 🖼️ The scene of the document, or of the running preview, under this pane's camera.
pub fn render(document: &Nest3dSnapshot, config: &Nest3dConfig, marks: &Marks, selection: &[String], locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut scene = world(document, &crate::editor::nest3d::orbit_of(document, config), marks, selection_json(config, selection));
    scene.domain_id = Some(DOMAIN.into());
    scene.domain_granularity_id = Some("instance".into());
    scene.interaction_json = Some(semio_framework_pack_json::to_string(&json!({ "activeUtility": "transform" })));
    semio_plugin::scene_surface(WINDOW, semio_ui_contract::SurfaceKind::World3d, &scene, semio_plugin::surface_name(locale, "Packing layout", "Packanordnung"), None)
}
