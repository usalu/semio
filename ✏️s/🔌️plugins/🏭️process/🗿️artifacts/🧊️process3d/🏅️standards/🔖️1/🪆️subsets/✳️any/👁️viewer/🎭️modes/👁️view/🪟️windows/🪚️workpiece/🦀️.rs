//! 🪚️ Process 3D viewer — the workpiece window: a genuinely independent, read-only 3D world view
//! of the processed stock. Built directly on framework `world3d_*` helpers and the artifact-level
//! `process_working_scene_from_snapshot`/`processed_mesh` pure inference functions — never routes
//! through the sibling `editor` module (policy-checked, see `📋️contract-freeze.md` §7's
//! `policyViewerPurityBreaches`).
//!
//! 🌉️ Camera and sun use hardcoded defaults (this viewer's `Config` is the framework's
//! `NoConfig` — a read-only surface needs no persisted per-session view state for a first pass),
//! documented as an intentional simplification, not a bug — mirrors `📐️cad`'s own viewer window.

use semio_s_artifact_process_process3d_inferences::processed_mesh;
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;
use semio_framework_pack_json as json;
use semio_plugin::app::WindowKit;
use semio_plugin::PluginAssemblyError;
use semio_plugin::world3d_camera_json;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MeshView;
use semio_plugin::MeshWindowKit;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const PROCESS3D_VIEW_WINDOW_MAIN: &str = "process-workpiece-view";
pub const PROCESS3D_VIEW_BODY_MAIN: &str = "process.view.main";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::process3d::create_process3d_viewer`. A
/// read-only twin of the editor's `process-workpiece` window kind — same `SurfaceKind::World3d`
/// body shape, no chrome measures (no sun toggle: the sun is a hardcoded default here).
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: PROCESS3D_VIEW_WINDOW_MAIN.into(),
        label: LocalizedLabel::native("Workpiece", "Werkstück"),
        body_key: PROCESS3D_VIEW_BODY_MAIN.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "hammer".into(),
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
/// 🎥️ Hardcoded default camera/sun — the editor's own `Process3dConfig::default()` values, kept in
/// step manually (the viewer has no config lane these could be read from).
fn default_camera_json() -> String {
    world3d_camera_json([3.0, -3.0, 2.0], [0.0, 0.0, 0.0], 45.0)
}

/// 📦️ Measures imported vertices after their world-space rotation and translation.
fn imported_bounds(positions: &[f32], position: [f64; 3], rotation: [f64; 4]) -> Option<([f64; 3], [f64; 3])> {
    let [x, y, z, w] = rotation;
    let mut minimum = [f64::INFINITY; 3];
    let mut maximum = [f64::NEG_INFINITY; 3];
    for vertex in positions.chunks_exact(3) {
        let [a, b, c] = [vertex[0] as f64, vertex[1] as f64, vertex[2] as f64];
        let [tx, ty, tz] = [2.0 * (y * c - z * b), 2.0 * (z * a - x * c), 2.0 * (x * b - y * a)];
        let point = [a + w * tx + y * tz - z * ty + position[0], b + w * ty + z * tx - x * tz + position[1], c + w * tz + x * ty - y * tx + position[2]];
        if !point.iter().all(|v| v.is_finite()) { return None; }
        for axis in 0..3 { minimum[axis] = minimum[axis].min(point[axis]); maximum[axis] = maximum[axis].max(point[axis]); }
    }
    minimum.iter().all(|v| v.is_finite()).then_some((minimum, maximum))
}

/// 🖼️ Projects a replayed solid or an imported display mesh at the stock pose.
fn view_preview_payload(snapshot: &Process3dSnapshot) -> UiAssemblyResult<(String, String, Option<([f64; 3], [f64; 3])>)> {
    use semio_framework::mesh_io::{GlbImporter, MeshImporter};
    use semio_s_artifact_process_process3d_model::snapshot::{decode_process3d_model_data_url, WorkingSolid};
    let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
    let (mesh, position, rotation, imported) = match &scene.stock.solid {
        WorkingSolid::ImportedMesh { mesh_url } => {
            let bytes = decode_process3d_model_data_url(mesh_url).ok_or_else(|| PluginAssemblyError::new("process3d.preview.failed", "Invalid imported mesh data URL"))?;
            let mesh = GlbImporter.import(&bytes).map_err(|error| PluginAssemblyError::new("process3d.preview.failed", error.to_string()))?;
            let [x, y, z] = snapshot.stock_pose.axis;
            let length = x.hypot(y).hypot(z);
            let rotation = if length > 0.0 && length.is_finite() && snapshot.stock_pose.angle.is_finite() {
                let (sine, cosine) = (snapshot.stock_pose.angle * 0.5).sin_cos();
                [x * sine / length, y * sine / length, z * sine / length, cosine]
            } else { [0.0, 0.0, 0.0, 1.0] };
            (Some(mesh), snapshot.stock_pose.position, rotation, true)
        }
        _ => (processed_mesh(&scene, None).map_err(|error| PluginAssemblyError::new("process3d.preview.failed", error.to_string()))?, [0.0; 3], [0.0, 0.0, 0.0, 1.0], false),
    };
    let Some(mesh) = mesh else { return Ok(("[]".into(), "[]".into(), None)) };
    let bounds = imported.then(|| imported_bounds(&mesh.positions, position, rotation)).flatten();
    let meshes = json::Value::Array(vec![json::object([("id".to_string(), json::Value::String("processed".to_string())), ("data".to_string(), json::Value::from(mesh))])]);
    let floats = |values: &[f64]| json::Value::Array(values.iter().copied().map(json::Value::from).collect());
    let instances = json::Value::Array(vec![json::object([
        ("id".to_string(), json::Value::String("processed".to_string())),
        ("meshId".to_string(), json::Value::String("processed".to_string())),
        ("position".to_string(), floats(&position)),
        ("rotation".to_string(), floats(&rotation)),
        ("scale".to_string(), floats(&[1.0, 1.0, 1.0])),
        ("label".to_string(), json::Value::String(snapshot.stock_label.clone())),
        ("selected".to_string(), json::Value::Bool(false)),
        ("hovered".to_string(), json::Value::Bool(false)),
    ])]);
    Ok((json::to_string(&meshes), json::to_string(&instances), bounds))
}

/// 👁️ The viewer's own pure render function — never calls into the sibling `editor` module.
pub fn render(snapshot: &Process3dSnapshot, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let (meshes_json, instances_json, bounds) = view_preview_payload(snapshot)?;
    let selection_json = r#"{"interactive":false}"#.into();
    if let Some(bounds) = bounds {
        let mut scene = semio_plugin::world3d_scene(default_camera_json(), meshes_json, instances_json, selection_json, &semio_plugin::WorldSunConfig::default());
        scene.fit_json = Some(semio_plugin::world3d_fit_json(0, 1.2, Some(bounds)));
        semio_plugin::scene_surface(MeshWindowKit::KIND_ID, SurfaceKind::World3d, &scene, semio_plugin::surface_name(locale, "3D view", "3D-Ansicht"), None)
    } else {
        MeshWindowKit::render(&MeshView { camera_json: default_camera_json(), meshes_json, instances_json, selection_json }, locale)
    }
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
