//! 📐️ CAD viewer — the Shape window: a read-only world-3d render of the `spatial.shape` pane, and the render the other
//! pane windows share, built from the same subset `🧬️schema/💡️inferences` pure snapshot→view-model helpers the editor's own
//! Shape window (`✏️editor/🎭️modes/✏️edit/🪟️windows/📐️shape`) uses — this file itself imports
//! nothing from the sibling editor surface (`policyViewerPurityBreaches` forbids it outright). No
//! selection, no engagement, no gumball/dislocate: a viewer has no utilities that edit and emits no
//! mutations by construction (`ViewEmit`).

use semio_s_artifact_cad_cad_inferences::cad_camera_projection_config;
use std::hash::{Hash, Hasher};
use semio_plugin::{world3d_fit_json, World3dAnnotationLayer};
use semio_s_artifact_cad_cad_play::world_scene::CadPeer;
use semio_s_artifact_cad_cad_typology::resolve_typology_style;
use semio_s_artifact_cad_cad_model::{geometry::cad_presented_objects, geometry::CadObject, geometry::CadObjectName, snapshot::CadCamera, snapshot::CadPaneId, snapshot::CadSnapshot};
use semio_plugin::world3d_camera_projection_json;
use semio_plugin::world3d_selection_json;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::{scene_surface, surface_name, World3dScene, WorldSunConfig, world3d_scene};
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_declaration::ui::SurfaceKind;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "cad-view-shape";
pub const BODY_KEY: &str = "cad.view.shape";
pub const SURFACE_ID: &str = "cad.view.scene3d/shape";
pub const PANE: CadPaneId = CadPaneId::Shape;
/// 👁️ Matches the editor's `CAD_FALLBACK_MESH_KIND` literal ("box") — duplicated on purpose rather
/// than imported through the sibling `✏️editor` module, which `policyViewerPurityBreaches` forbids outright.
const CAD_VIEW_FALLBACK_MESH_KIND: &str = "box";
/// 🕹️ The interaction domain objects are hovered and selected in, the same name the editor uses.
pub const INTERACTION_DOMAIN: &str = "cad";
/// 🎯️ Framing margin around the content when a document is opened.
const FIT_PADDING: f64 = 1.25;
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::cad::create_cad_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Shape", "Form"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "cad-shape".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 👁️ Renders the live composed Shape child with the shared CAD world representation, marking what is selected and hovered.
pub fn render(document: &CadSnapshot, children: &semio_plugin::ChildContentView, locale: semio_plugin::Locale, marks: &Marks) -> UiAssemblyResult<BuiltNode> {
    render_pane(PANE, SURFACE_ID, document, children, locale, marks)
}

/// 👁️ One pane's window body: its composed child as a read-only world surface.
pub fn render_pane(pane: CadPaneId, surface_id: &str, document: &CadSnapshot, children: &semio_plugin::ChildContentView, locale: semio_plugin::Locale, marks: &Marks) -> UiAssemblyResult<BuiltNode> {
    scene_surface(surface_id, semio_plugin::app::SurfaceKind::World3d, &pane_scene(pane, document, children, locale, marks), surface_name(locale, "3D view", "3D-Ansicht"), None)
}

/// 🎨️ The colour an object is drawn in: its authored or inherited one, else its typology's, as the editor draws it.
pub fn object_color(object: &CadObject) -> String {
    object.styling.color.clone().unwrap_or_else(|| resolve_typology_style(&object.typology).color)
}

/// 🖱️ What the viewer's own `"cad"` domain holds: the selected and the hovered object ids.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Marks {
    pub selected: Vec<String>,
    pub hovered: Vec<String>,
    pub peers: Vec<CadPeer>,
}

/// 🏷️ An object's name: typed text as is, a generated name as the viewer's word for an object and its number.
pub fn object_label(object: &CadObject, locale: semio_plugin::Locale) -> String {
    let word = if locale == semio_plugin::Locale::De { "Objekt" } else { "Object" };
    match &object.label {
        CadObjectName::Literal { text } => text.clone(),
        CadObjectName::Interaction { ordinal, part, .. } => part.map_or_else(|| format!("{word} {ordinal}"), |part| format!("{word} {ordinal}.{part}")),
        CadObjectName::Typology { ordinal } => ordinal.map_or_else(|| word.to_string(), |ordinal| format!("{word} {ordinal}")),
    }
}

/// 🎯️ Frames the content once per document and object set, never after an object merely moved.
fn fit_revision(document: &CadSnapshot, objects: &[CadObject]) -> u32 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    document.id.hash(&mut hasher);
    for object in objects {
        object.id.hash(&mut hasher);
    }
    (hasher.finish() >> 32) as u32
}

fn world_scene(document: &CadSnapshot, children: &semio_plugin::ChildContentView, locale: semio_plugin::Locale, marks: &Marks) -> World3dScene {
    pane_scene(PANE, document, children, locale, marks)
}

fn pane_scene(window: CadPaneId, document: &CadSnapshot, children: &semio_plugin::ChildContentView, locale: semio_plugin::Locale, marks: &Marks) -> World3dScene {
    let camera = CadCamera::default();
    let camera_json = world3d_camera_projection_json(camera.position, camera.target, None, camera.zoom, &cad_camera_projection_config(&camera));
    let pane = semio_s_artifact_cad_cad_play::CadComposedPane::compose_cached(document, children, window);
    let shown = cad_presented_objects(&pane.objects, &document.layers);
    let meshes_json = semio_s_artifact_cad_cad_play::world_scene::meshes(&shown, pane.geometry(window), CAD_VIEW_FALLBACK_MESH_KIND);
    let instances_json = semio_s_artifact_cad_cad_play::world_scene::instances(&shown, pane.geometry(window), |object| object_label(object, locale), object_color, |object| marks.selected.contains(&object.id), |object| marks.hovered.contains(&object.id), |_| false, 0.35);
    let selection_json = world3d_selection_json("rectangle", &marks.selected, marks.hovered.first().map(String::as_str));
    let mut scene = world3d_scene(camera_json, meshes_json, instances_json, selection_json, &WorldSunConfig::default());
    scene.references_json = semio_s_artifact_cad_cad_play::world_scene::references(document, window);
    scene.fit_json = Some(world3d_fit_json(fit_revision(document, &shown), FIT_PADDING, None));
    let peers = semio_s_artifact_cad_cad_play::world_scene::peer_annotations(&shown, &marks.peers);
    scene.annotations = (!peers.is_empty()).then(|| World3dAnnotationLayer::new(peers));
    scene.domain_id = Some(INTERACTION_DOMAIN.into());
    scene.domain_granularity_id = Some("object".into());
    scene
}

//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
