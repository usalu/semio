use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_ingest_params::*;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_dense_params;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_feature_params;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_geo_params;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_match_params;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_mesh_params;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_motion_params;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_sfm_params;
use crate::editor::remodeling::unit_tests::context::{app, dispatch};
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::DenseResolution;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FeatureDetector;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MatcherKind;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RobustLossKind;

#[semio_framework_async_macros::async_test]
async fn set_sfm_params_command_materializes_typed_fields_into_operations() {
    let mut app = app().await;
    let result =
        dispatch(&mut app, RemodelingCommand::SetSfmParams(set_sfm_params::SetSfmParams { ransac_iterations: Some(500), ransac_threshold_px: Some(1.5), min_track_length: Some(4), ba_max_iterations: Some(20), robust_loss: Some("cauchy".into()), huber_delta_px: Some(2.5) })).await;
    assert!(result.edited_document(), "typed command publishes one SetSfmParams document edit: {:?}", result.lanes);
    let params = app.snapshot().expect("materialize projection").params.sfm;
    assert_eq!(params.ransac_iterations, 500);
    assert_eq!(params.min_track_length, 4);
    assert_eq!(params.ba_max_iterations, 20);
    assert_eq!(params.robust_loss, RobustLossKind::Cauchy);
}

#[semio_framework_async_macros::async_test]
async fn set_geo_params_command_materializes_typed_fields_into_operations() {
    let mut app = app().await;
    dispatch(&mut app, RemodelingCommand::SetGeoParams(set_geo_params::SetGeoParams { enabled: Some(true), origin_lon: None, origin_lat: None, origin_alt: None, gsd_m: Some(0.02), dsm_cell_m: Some(0.2), dtm_filter_radius_m: Some(2.0), ortho_max_px: Some(2048) })).await;
    let params = app.snapshot().expect("materialize projection").params.geo;
    assert!(params.enabled);
    assert_eq!(params.gsd_m, 0.02);
    assert_eq!(params.dsm_cell_m, 0.2);
    assert_eq!(params.ortho_max_px, 2048);
}

#[semio_framework_async_macros::async_test]
async fn set_mesh_params_command_materializes_watertight_knobs() {
    let mut app = app().await;
    dispatch(
        &mut app,
        RemodelingCommand::SetMeshParams(set_mesh_params::SetMeshParams {
            tsdf_voxel_size_mm: Some(3.0),
            tsdf_truncation_mm: Some(20.0),
            decimate_target_triangles: Some(200_000),
            smoothing_iterations: Some(2),
            texture_enabled: Some(true),
            texture_size: Some(2048),
            guarantee_watertight: Some(false),
            hole_fill_max_boundary_verts: Some(256),
            self_intersection_check: Some(true),
        }),
    )
    .await;
    let params = app.snapshot().expect("materialize projection").params.mesh;
    assert_eq!(params.tsdf_voxel_size_mm, 3.0);
    assert!(!params.guarantee_watertight);
    assert_eq!(params.hole_fill_max_boundary_verts, 256);
    assert!(params.self_intersection_check);
}

#[semio_framework_async_macros::async_test]
async fn set_ingest_params_command_materializes_min_sharpness() {
    let mut app = app().await;
    dispatch(&mut app, RemodelingCommand::SetIngestParams(SetIngestParams { frame_sample_stride: Some(5), max_frames: Some(200), downscale_long_edge_px: Some(1600), min_sharpness: Some(0.42) })).await;
    assert_eq!(app.snapshot().expect("materialize projection").params.ingest.min_sharpness, 0.42);
}

/// 🔤️ The three string-keyed enum fields fall back to their documented defaults on an unknown value
/// rather than failing the dispatch.
#[semio_framework_async_macros::async_test]
async fn unknown_enum_keywords_fall_back_to_the_documented_defaults() {
    let mut app = app().await;
    dispatch(&mut app, RemodelingCommand::SetFeatureParams(set_feature_params::SetFeatureParams { detector: Some("nonsense".into()), target_count: Some(10), octaves: Some(1), edge_threshold: Some(1.0) })).await;
    dispatch(&mut app, RemodelingCommand::SetMatchParams(set_match_params::SetMatchParams { matcher: Some("nonsense".into()), ratio_test: Some(0.5), cross_check: Some(false), sequential_window: Some(1), max_pairs_per_frame: Some(1), loop_closure: Some(false) })).await;
    dispatch(&mut app, RemodelingCommand::SetDenseParams(set_dense_params::SetDenseParams { resolution: Some("nonsense".into()), window_radius_px: Some(1), min_view_consistency: Some(1), confidence_threshold: Some(0.1), max_points: Some(10) })).await;
    let params = app.snapshot().expect("materialize projection").params;
    assert_eq!(params.feature.detector, FeatureDetector::Orb);
    assert_eq!(params.matching.matcher, MatcherKind::BruteForce);
    assert_eq!(params.dense.resolution, DenseResolution::Medium);
}

#[semio_framework_async_macros::async_test]
async fn set_motion_params_command_materializes_typed_fields() {
    let mut app = app().await;
    dispatch(&mut app, RemodelingCommand::SetMotionParams(set_motion_params::SetMotionParams { enabled: Some(true), max_tracks: Some(32), track_window_px: Some(11), min_track_quality: Some(0.4), min_track_length_frames: Some(7) })).await;
    let params = app.snapshot().expect("materialize projection").params.motion;
    assert!(params.enabled);
    assert_eq!(params.max_tracks, 32);
    assert_eq!(params.min_track_length_frames, 7);
}

/// 🧩️ A form that fills one field, or a panel control that sends `{field, value}`, changes exactly that setting.
#[semio_framework_async_macros::async_test]
async fn one_field_or_one_panel_control_changes_only_its_setting() {
    let mut app = app().await;
    dispatch(&mut app, RemodelingCommand::SetIngestParams(SetIngestParams { frame_sample_stride: None, max_frames: Some(77), downscale_long_edge_px: None, min_sharpness: None })).await;
    let before = app.snapshot().expect("snapshot").params.clone();
    for (action, args) in [
        ("setIngestParams", vec![("minSharpness", semio_framework_value::DslValue::float(0.5))]),
        ("setMatchParams", vec![("field", semio_framework_value::DslValue::String("loopClosure".into())), ("value", semio_framework_value::DslValue::Bool(false))]),
    ] {
        let args = semio_framework_value::DslValue::object(args.into_iter().map(|(key, value)| (key.to_string(), value)));
        let command = <semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingPlayApp as semio_plugin::ArtifactEditor>::command_from_action(action, &mut Some(args), &mut None).expect("command");
        dispatch(&mut app, command).await;
    }
    let after = app.snapshot().expect("snapshot").params.clone();
    let mut expected = before;
    expected.ingest.min_sharpness = 0.5;
    expected.matching.loop_closure = false;
    assert_eq!(after, expected);
}
