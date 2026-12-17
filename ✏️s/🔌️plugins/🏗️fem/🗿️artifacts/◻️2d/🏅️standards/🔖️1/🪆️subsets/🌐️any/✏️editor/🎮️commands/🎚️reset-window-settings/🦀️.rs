//! 🎚️ Reset one exact FEM 2D window's settings.

pub use semio_s_fem_app_surface::ResetWindowSettings;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, ViewModel};
use semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::modes::edit::windows::model;
use semio_s_artifact_fem_2d_editor_results_window::editor::fem2d::modes::edit::windows::results;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

pub fn handle(payload: &ResetWindowSettings, _: &ArtifactView<'_, Fem2dSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    handle_window(payload, None)
}

/// 🪟️ Resets only the addressed Model or Results window to its owner's defaults.
pub fn handle_window(payload: &ResetWindowSettings, view: Option<&ViewModel>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let (id, kind) = payload.target(view, model::WINDOW_KIND_ID, results::WINDOW_KIND_ID)?;
    let is_model = kind == model::WINDOW_KIND_ID;
    let (mutation, body) = if is_model {
        (model::config::addressed_to(id, Default::default()), model::BODY_KEY)
    } else {
        (results::config::addressed_to(id, Default::default()), results::BODY_KEY)
    };
    let panel_bodies = if is_model { Vec::new() } else {
        vec![semio_s_artifact_fem_2d_editor_panels::editor::fem2d::panels::results::BODY_KEY.to_owned()]
    };
    let ui_scope = semio_plugin::kernel::UiDirtyScope::Partial {
        window_bodies: vec![body.to_owned()], panel_bodies, utilities: is_model, tools: false, engagements: false, measures: false, labels: false,
    };
    Ok(Emit { window_config_mutations: vec![mutation], ui_scope, ..Default::default() })
}
