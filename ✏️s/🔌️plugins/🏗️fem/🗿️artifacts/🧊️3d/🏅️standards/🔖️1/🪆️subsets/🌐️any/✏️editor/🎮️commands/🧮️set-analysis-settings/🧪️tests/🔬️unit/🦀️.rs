use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_analysis_settings::*;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_s_artifact_fem_3d_analysis::standards::v1::subsets::any::schema::mutations::update_analysis_settings;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemAnalysisSettings;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use crate::context::dispatch;
use crate::context::fem3d_empty_app;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;

#[semio_framework_async_macros::async_test]
async fn set_analysis_settings_partially_updates_and_keeps_the_rest() {
    let mut app = fem3d_empty_app().await;
    dispatch(&mut app, Fem3dCommand::SetAnalysisSettings(SetAnalysisSettings { modal_count: Some(5), buckling_count: None, deformation_scale: None, field: None, value: None, window_id: None })).await;
    let analysis = &app.snapshot().expect("snapshot").analysis;
    assert_eq!(analysis.modal_count, 5);
    assert_eq!(analysis.buckling_count, 3);
    assert_eq!(analysis.deformation_scale, 50.0);
}

/// 🔏️ LAW: through the real commit and replay path, a display-only edit (the deformation scale) leaves the physics fingerprint of the document unchanged, and a physics edit (the modal count) changes it — the equality the mounted results session relies on to re-bind a finished generation instead of solving again.
#[semio_framework_async_macros::async_test]
async fn a_committed_deformation_scale_edit_keeps_the_physics_fingerprint_3d() {
    let mut app = crate::context::fem3d_app();
    let before = app.snapshot().expect("snapshot").physics_fingerprint();
    let scale = app.snapshot().expect("snapshot").analysis.deformation_scale;
    dispatch(&mut app, Fem3dCommand::SetAnalysisSettings(SetAnalysisSettings { modal_count: None, buckling_count: None, deformation_scale: Some(scale * 8.0), field: None, value: None, window_id: None })).await;
    let after = app.snapshot().expect("snapshot");
    assert_eq!(after.analysis.deformation_scale, scale * 8.0, "the scale edit committed");
    assert_eq!(after.physics_fingerprint(), before, "a display-only edit keeps the physics fingerprint");
    let modal = after.analysis.modal_count;
    dispatch(&mut app, Fem3dCommand::SetAnalysisSettings(SetAnalysisSettings { modal_count: Some(u32::try_from(modal).expect("count") + 1), buckling_count: None, deformation_scale: None, field: None, value: None, window_id: None })).await;
    assert_ne!(app.snapshot().expect("snapshot").physics_fingerprint(), before, "a physics edit changes it");
}

/// 🔏️ LAW: on the bundled demo (meshed solids, supports, load cases) through the real commit and replay path, a display-only edit (the deformation scale) leaves the physics fingerprint of the document unchanged, and a physics edit (the modal count) changes it — the equality the mounted results session relies on to re-bind a finished generation instead of solving again.
#[semio_framework_async_macros::async_test]
async fn a_committed_deformation_scale_edit_keeps_the_physics_fingerprint_of_the_demo_3d() {
    let mut app = crate::context::fem3d_demo_app().await;
    let before = app.snapshot().expect("snapshot").physics_fingerprint();
    let scale = app.snapshot().expect("snapshot").analysis.deformation_scale;
    dispatch(&mut app, Fem3dCommand::SetAnalysisSettings(SetAnalysisSettings { modal_count: None, buckling_count: None, deformation_scale: Some(scale * 8.0), field: None, value: None, window_id: None })).await;
    let after = app.snapshot().expect("snapshot");
    assert_eq!(after.analysis.deformation_scale, scale * 8.0, "the scale edit committed");
    assert_eq!(after.physics_fingerprint(), before, "a display-only edit keeps the physics fingerprint");
    let modal = after.analysis.modal_count;
    dispatch(&mut app, Fem3dCommand::SetAnalysisSettings(SetAnalysisSettings { modal_count: Some(u32::try_from(modal).expect("count") + 1), buckling_count: None, deformation_scale: None, field: None, value: None, window_id: None })).await;
    assert_ne!(app.snapshot().expect("snapshot").physics_fingerprint(), before, "a physics edit changes it");
}
