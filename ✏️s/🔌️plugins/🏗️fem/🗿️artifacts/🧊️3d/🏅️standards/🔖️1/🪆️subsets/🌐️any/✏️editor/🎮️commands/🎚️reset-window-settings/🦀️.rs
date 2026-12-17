//! 🎚️ Reset one exact FEM 3D window's settings.

pub use semio_s_fem_app_surface::ResetWindowSettings;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, ViewModel};
use semio_s_artifact_fem_3d_editor_model_window::editor::fem3d::modes::edit::windows::model;
use semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;

pub fn handle(payload: &ResetWindowSettings, _: &ArtifactView<'_, Fem3dSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    handle_window(payload, None)
}

/// 🪟️ Resets only the addressed Model or Results window to its owner's defaults.
pub fn handle_window(payload: &ResetWindowSettings, view: Option<&ViewModel>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let (id, kind) = payload.target(view, model::FEM3D_WINDOW_MODEL, results::FEM3D_WINDOW_RESULTS)?;
    let is_model = kind == model::FEM3D_WINDOW_MODEL;
    let (mutation, body) = if is_model {
        (model::config::addressed_to(id, Default::default()), model::FEM3D_BODY_MODEL)
    } else {
        (results::config::addressed_to(id, Default::default()), results::FEM3D_BODY_RESULTS)
    };
    let panel_bodies = if is_model { Vec::new() } else {
        vec![semio_s_artifact_fem_3d_editor_panels::editor::fem3d::panels::results::BODY_KEY.to_owned()]
    };
    let ui_scope = semio_plugin::kernel::UiDirtyScope::Partial {
        window_bodies: vec![body.to_owned()], panel_bodies, utilities: is_model, tools: false, engagements: false, measures: false, labels: false,
    };
    Ok(Emit { window_config_mutations: vec![mutation], ui_scope, ..Default::default() })
}
