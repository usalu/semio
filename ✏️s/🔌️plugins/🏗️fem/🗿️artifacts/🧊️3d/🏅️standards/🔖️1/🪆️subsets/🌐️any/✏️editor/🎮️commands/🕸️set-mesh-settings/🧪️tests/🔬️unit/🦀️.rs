use crate::context::{dispatch, fem3d_demo_app};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_mesh_settings::{handle, SetMeshSettings};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemMeshSettings, FemSingularityMode};
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;

fn emit(snapshot: &Fem3dSnapshot, payload: SetMeshSettings) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(snapshot, &history);
    let config = NoConfig::default();
    handle(&payload, &doc, &ConfigView { snapshot: &config, window: None })
}

fn code(result: Result<Emit<Fem3dMutation, NoConfigMutation>, Fault>) -> String {
    result.err().expect("the command refuses").code.as_str().to_string()
}

#[semio_framework_async_macros::async_test]
async fn set_mesh_settings_patches_any_subset_and_keeps_the_rest_3d() {
    let mut app = fem3d_demo_app().await;
    dispatch(&mut app, Fem3dCommand::SetMeshSettings(SetMeshSettings { order: Some("linear".into()), size: Some(0.25), growth_rate: Some(1.2), ..Default::default() })).await;
    dispatch(&mut app, Fem3dCommand::SetMeshSettings(SetMeshSettings { singularity_mode: Some("detect".into()), adaptive_enabled: Some(true), target_error: Some(2.5), ..Default::default() })).await;
    let mesh = app.snapshot().expect("snapshot").mesh.clone().expect("mesh settings are present");
    assert_eq!((mesh.size, mesh.growth_rate), (Some(0.25), 1.2));
    assert_eq!((mesh.singularities.mode, mesh.adaptive.enabled, mesh.adaptive.target_error), (FemSingularityMode::Detect, true, 2.5));
    assert_eq!((mesh.min_size, mesh.max_size, mesh.max_elements, mesh.smoothing_iterations), (0.001, 10.0, 50000, 3));
}

#[semio_framework_async_macros::async_test]
async fn set_mesh_settings_emits_one_whole_replacement_and_leaves_the_analysis_settings_alone_3d() {
    let app = fem3d_demo_app().await;
    let snapshot = app.snapshot().expect("snapshot");
    let emitted = emit(snapshot, SetMeshSettings { max_elements: Some(2000), smoothing_iterations: Some(5), ..Default::default() }).expect("handle");
    let [Fem3dMutation::UpdateAnalysisSettings(update)] = emitted.artifact_mutations.as_slice() else { panic!("one update") };
    let mesh = update.mesh.as_ref().expect("the replacement carries the meshing controls");
    assert_eq!((mesh.max_elements, mesh.smoothing_iterations), (2000, 5));
    assert_eq!(update.settings, snapshot.analysis);
}

#[semio_framework_async_macros::async_test]
async fn set_mesh_settings_takes_the_panel_field_value_pair_and_clears_optional_sizes_3d() {
    let app = fem3d_demo_app().await;
    let snapshot = app.snapshot().expect("snapshot");
    let set = |field: &str, value: &str| emit(snapshot, SetMeshSettings { field: Some(field.into()), value: Some(value.into()), ..Default::default() });
    let mesh = |emitted: Emit<Fem3dMutation, NoConfigMutation>| match emitted.artifact_mutations.as_slice() { [Fem3dMutation::UpdateAnalysisSettings(update)] => update.mesh.clone().unwrap(), other => panic!("{other:?}") };
    assert_eq!(mesh(set("minAngle", "30").unwrap()).min_angle, 30.0);
    assert_eq!(mesh(set("singularities.cornerAngle", "225").unwrap()).singularities.corner_angle, 225.0);
    assert_eq!(mesh(set("singularities.pointLoads", "false").unwrap()).singularities.point_loads, false);
    assert_eq!(mesh(set("size", "0.4").unwrap()).size, Some(0.4));
    assert_eq!(mesh(set("singularities.radius", "0.6").unwrap()).singularities.radius, Some(0.6));
    assert!(set("size", "").unwrap().artifact_mutations.is_empty(), "clearing an absent global size changes nothing");
}

#[semio_framework_async_macros::async_test]
async fn set_mesh_settings_clears_the_global_size_through_the_typed_flag_3d() {
    let mut app = fem3d_demo_app().await;
    dispatch(&mut app, Fem3dCommand::SetMeshSettings(SetMeshSettings { size: Some(0.3), ..Default::default() })).await;
    assert_eq!(app.snapshot().expect("snapshot").mesh.as_ref().and_then(|mesh| mesh.size), Some(0.3));
    dispatch(&mut app, Fem3dCommand::SetMeshSettings(SetMeshSettings { clear_size: Some(true), ..Default::default() })).await;
    assert_eq!(app.snapshot().expect("snapshot").mesh.as_ref().and_then(|mesh| mesh.size), None);
}

#[semio_framework_async_macros::async_test]
async fn set_mesh_settings_refuses_every_range_the_schema_states_and_quadratic_order_3d() {
    let app = fem3d_demo_app().await;
    let snapshot = app.snapshot().expect("snapshot");
    let refused = |payload: SetMeshSettings| assert_eq!(code(emit(snapshot, payload)), "fem3d.mesh.invalid");
    refused(SetMeshSettings { order: Some("quadratic".into()), ..Default::default() });
    refused(SetMeshSettings { growth_rate: Some(0.9), ..Default::default() });
    refused(SetMeshSettings { min_angle: Some(34.0), ..Default::default() });
    refused(SetMeshSettings { min_size: Some(0.0), ..Default::default() });
    refused(SetMeshSettings { min_size: Some(20.0), ..Default::default() });
    refused(SetMeshSettings { max_elements: Some(0), ..Default::default() });
    refused(SetMeshSettings { smoothing_iterations: Some(21), ..Default::default() });
    refused(SetMeshSettings { corner_angle: Some(180.0), ..Default::default() });
    refused(SetMeshSettings { size_ratio: Some(1.5), ..Default::default() });
    refused(SetMeshSettings { target_error: Some(100.0), ..Default::default() });
    refused(SetMeshSettings { adaptive_iterations: Some(11), ..Default::default() });
    refused(SetMeshSettings { size: Some(-1.0), ..Default::default() });
}

#[semio_framework_async_macros::async_test]
async fn set_mesh_settings_refuses_unknown_fields_values_and_empty_requests_and_ignores_the_unchanged_3d() {
    let app = fem3d_demo_app().await;
    let snapshot = app.snapshot().expect("snapshot");
    assert_eq!(code(emit(snapshot, SetMeshSettings::default())), "fem3d.mesh.nothing");
    assert_eq!(code(emit(snapshot, SetMeshSettings { order: Some("cubic".into()), ..Default::default() })), "fem3d.mesh.value");
    assert_eq!(code(emit(snapshot, SetMeshSettings { field: Some("colour".into()), value: Some("1".into()), ..Default::default() })), "fem3d.mesh.field");
    assert_eq!(code(emit(snapshot, SetMeshSettings { field: Some("growthRate".into()), value: Some("fast".into()), ..Default::default() })), "fem3d.mesh.value");
    assert_eq!(code(emit(snapshot, SetMeshSettings { field: Some("maxElements".into()), value: Some("-3".into()), ..Default::default() })), "fem3d.mesh.value");
    assert!(emit(snapshot, SetMeshSettings { growth_rate: Some(FemMeshSettings::default().growth_rate), ..Default::default() }).unwrap().artifact_mutations.is_empty());
}
