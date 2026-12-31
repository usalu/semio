//! 🧊️ The read-only 3D layout.

use crate::scene::paint::{world_with_children, Marks, Orbit};
use crate::scene::ViewerChildMeshes;
use crate::Nest3dSnapshot;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest3d-view-layout";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest3d.view.layout";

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

/// 🖼️ Paints the document without marks, framing its containers.
pub fn render(document: &Nest3dSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    render_with_children(document, locale, None)
}

pub(crate) fn render_with_children(document: &Nest3dSnapshot, locale: Locale, children: Option<&ViewerChildMeshes>) -> UiAssemblyResult<BuiltNode> {
    let scene = world_with_children(document, &Orbit::default(), &Marks::default(), semio_plugin::world3d_selection_json("rectangle", &[], None), children);
    semio_plugin::scene_surface(WINDOW, semio_ui_contract::SurfaceKind::World3d, &scene, semio_plugin::surface_name(locale, "Packing layout", "Packanordnung"), None)
}
