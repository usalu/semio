//! 🎯️ Fem3d play app command — `focus-entity`: aims the addressed window's orbit at one entity.


use crate::editor::fem3d::commands::set_camera::SetCamera;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_point;
use semio_s_artifact_fem_3d_editor_model_window::editor::fem3d::modes::edit::windows::model;
use semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_os_kernel::Viewport3dOrbit;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use crate::editor::fem3d::commands::set_camera;

type Fem3dSnapshot = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

//#region 🔖️FocusEntity
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "focus-entity")]
pub struct FocusEntity {
    pub id: String,
}

pub fn handle(_payload: &FocusEntity, _doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    Err(Fault::from("fem3d.focus-entity.window-context-required"))
}

/// 🎥️ The orbit the addressed World3d window is currently drawn with — both window kinds keep it
/// in their own persisted window config.
pub fn addressed_camera(cfg: &ConfigView<'_, NoConfig>, view: &semio_plugin::ViewModel) -> Result<Viewport3dOrbit, Fault> {
    let (_, kind) = addressed_window(view)?;
    match kind {
        model::FEM3D_WINDOW_MODEL => Ok(model::config::current(cfg).camera),
        results::FEM3D_WINDOW_RESULTS => Ok(results::config::current(cfg).camera),
        _ => Err(Fault::from("fem3d.focus-entity.window-kind")),
    }
}

/// 🪟️ The window a focus addresses and its kind: the command's own window, else the pane the user last
/// touched, else the first Model window, because a panel button carries no window of its own and a
/// session nobody has touched yet has no focused pane.
fn addressed_window(view: &semio_plugin::ViewModel) -> Result<(&str, &str), Fault> {
    let instance = |id: &str| view.window_instances.iter().find(|window| window.id == id);
    let window = match view.window_id.as_deref() {
        Some(id) => instance(id).ok_or_else(|| Fault::from("fem3d.focus-entity.window-stale"))?,
        None => view.focused_window_id.as_deref().and_then(instance)
            .or_else(|| view.window_instances.iter().find(|window| window.window_kind_id == model::FEM3D_WINDOW_MODEL))
            .ok_or_else(|| Fault::from("fem3d.focus-entity.window-required"))?,
    };
    Ok((window.id.as_str(), window.window_kind_id.as_str()))
}

/// 🎯️ Re-aims the orbit at the entity — its own point for a node, the midpoint for a member, the
/// centroid for a solid, the carrying node for a support or a nodal load — carrying the current
/// eye offset along, so the view slides over rather than jumps, written through the one `setCamera`
/// window-config path.
pub fn handle_window(payload: &FocusEntity, doc: &ArtifactView<'_, Fem3dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view: &semio_plugin::ViewModel) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let camera = addressed_camera(cfg, view)?;
    let (id, _) = addressed_window(view)?;
    let target = fem3d_entity_point(doc.snapshot, &payload.id).ok_or_else(|| Fault::from("fem3d.focus-entity.unknown-entity"))?;
    set_camera::camera_in_window(&SetCamera { camera: focused_orbit(&camera, target) }, cfg, view, id)
}

/// 🎯️ The orbit `camera` becomes when it is re-aimed at `target`: the eye keeps its offset from the
/// old target, zoom and up are untouched.
pub fn focused_orbit(camera: &Viewport3dOrbit, target: [f64; 3]) -> Viewport3dOrbit {
    let offset = [camera.position[0] - camera.target[0], camera.position[1] - camera.target[1], camera.position[2] - camera.target[2]];
    Viewport3dOrbit { position: [target[0] + offset[0], target[1] + offset[1], target[2] + offset[2]], target, zoom: camera.zoom, up: camera.up }
}
//#endregion 🔖️FocusEntity

//#region 🧪️Tests
//#endregion 🧪️Tests
