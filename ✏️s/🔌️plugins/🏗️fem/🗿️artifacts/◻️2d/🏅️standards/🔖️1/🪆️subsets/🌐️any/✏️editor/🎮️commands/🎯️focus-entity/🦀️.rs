//! 🎯️ Fem2d play app command — `focus-entity`: frames the addressed window's camera on one entity.


use crate::editor::fem2d::commands::set_camera::SetCamera;
use semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::fem2d_entity_model_point;
use semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::screen_2d;
use semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::modes::edit::windows::model as model_window;
use semio_s_artifact_fem_2d_editor_results_window::editor::fem2d::modes::edit::windows::results as results_window;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use crate::editor::fem2d::commands::set_camera;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

//#region 🔖️FocusEntity
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "focus-entity")]
pub struct FocusEntity {
    pub id: String,
}

pub fn handle(_payload: &FocusEntity, _doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    Err(Fault::from("fem2d.focus-entity.window-context-required"))
}

/// 🪟️ The window a focus addresses and its kind: the command's own window, else the pane the user last
/// touched, else the first Model window, because a panel button carries no window of its own and a
/// session nobody has touched yet has no focused pane.
fn addressed_window(view: &semio_plugin::ViewModel) -> Result<(&str, &str), Fault> {
    let instance = |id: &str| view.window_instances.iter().find(|window| window.id == id);
    let window = match view.window_id.as_deref() {
        Some(id) => instance(id).ok_or_else(|| Fault::from("fem2d.focus-entity.window-stale"))?,
        None => view.focused_window_id.as_deref().and_then(instance)
            .or_else(|| view.window_instances.iter().find(|window| window.window_kind_id == model_window::WINDOW_KIND_ID))
            .ok_or_else(|| Fault::from("fem2d.focus-entity.window-required"))?,
    };
    Ok((window.id.as_str(), window.window_kind_id.as_str()))
}

/// 🎯️ Centres the addressed window's camera on the entity — its own point for a node, the midpoint for
/// a member, the outline centroid for a region, the carrying node for a support or a nodal load — at
/// the zoom the window already has, written through the one `setCamera` window-config path.
pub fn handle_window(payload: &FocusEntity, doc: &ArtifactView<'_, Fem2dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view: &semio_plugin::ViewModel) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let (id, kind) = addressed_window(view)?;
    let camera = match kind {
        model_window::WINDOW_KIND_ID => model_window::config::current(cfg).camera,
        results_window::WINDOW_KIND_ID => results_window::config::current(cfg).camera,
        _ => return Err(Fault::from("fem2d.focus-entity.window-kind")),
    };
    let point = fem2d_entity_model_point(doc.snapshot, &payload.id).ok_or_else(|| Fault::from("fem2d.focus-entity.unknown-entity"))?;
    let (x, y) = screen_2d(point.0, point.1);
    set_camera::camera_in_window(&SetCamera { x, y, zoom: camera.zoom }, cfg, view, id)
}
//#endregion 🔖️FocusEntity

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
