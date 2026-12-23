/// 🎬️ Opening the example shows a finished reconstruction: every stream has frames, and the cameras, both point
/// clouds, a textured mesh of moderate size and the quality report are all present.
#[semio_framework_async_macros::async_test]
async fn primary_asset_is_a_finished_reconstruction() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::io::text::snapshot::{parse_dsl, print_dsl};
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{resolve_bounded_remodeling_mesh, MeshSource};
    let snapshot = parse_dsl(super::PRIMARY_TEXT).expect("session snapshot");
    assert!(!snapshot.streams.is_empty() && snapshot.streams.iter().all(|stream| !stream.frames.is_empty()));
    assert!(!snapshot.calibration.cameras.is_empty());
    let trajectory = snapshot.results.trajectory.as_ref().expect("recovered cameras");
    assert!(trajectory.poses.len() >= 3);
    let sparse = snapshot.results.sparse.as_ref().expect("sparse cloud");
    assert!(!sparse.points.to_f32_vec_from(&snapshot.durable_artifacts).is_empty());
    let dense = snapshot.results.dense.as_ref().expect("dense cloud");
    assert!(!dense.points.to_f32_vec_from(&snapshot.durable_artifacts).is_empty());
    assert_eq!(snapshot.results.mesh.source, MeshSource::Reconstructed);
    let mesh = resolve_bounded_remodeling_mesh(&snapshot.durable_artifacts, &snapshot.results.mesh.mesh).expect("self-contained mesh");
    assert!((1..=20_000).contains(&(mesh.indices.len() / 3)));
    assert!(snapshot.results.qc.is_some());
    assert_eq!(parse_dsl(&print_dsl(&snapshot)).expect("canonical session"), snapshot);
}
