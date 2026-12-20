use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::reset_placeholder_mesh::*;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::clear_dense;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::clear_geo_products;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::clear_mesh_result;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::clear_result;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::clear_sparse;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::clear_tracks;
use crate::editor::remodeling::unit_tests::context::{app, dispatch};
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;
use semio_plugin::artifact_app_laws;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{MeshSource, RemodelingSnapshot};

/// 🧩️ Reads the composed mesh from the document's durable content, including after a cold reopen.
fn mesh_vertex_count(snapshot: &RemodelingSnapshot) -> usize {
    semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::resolve_bounded_remodeling_mesh(&snapshot.durable_artifacts, &snapshot.results.mesh.mesh).map_or(0, |mesh| mesh.vertex_count())
}

#[semio_framework_async_macros::async_test]
async fn clear_result_resets_all_seven_result_fields_and_reset_placeholder_restores_the_box() {
    let mut app = app().await;
    let result = dispatch(&mut app, RemodelingCommand::ClearResult(clear_result::ClearResult {})).await;
    assert!(result.edited_document(), "clearResult publishes one document edit: {:?}", result.lanes);
    let cleared = app.snapshot().expect("materialize projection").results;
    assert_eq!((cleared.sparse.is_none(), cleared.dense.is_none(), cleared.trajectory.is_none(), cleared.tracks.is_empty(), cleared.qc.is_none(), cleared.geo.is_none()), (true, true, true, true, true, true), "clearResult resets every ReconstructionResults field");
    assert_eq!(mesh_vertex_count(&app.snapshot().expect("materialize projection")), 0);
    dispatch(&mut app, RemodelingCommand::ResetPlaceholderMesh(ResetPlaceholderMesh {})).await;
    assert_eq!(app.snapshot().expect("materialize projection").results.mesh.source, MeshSource::Placeholder);
    assert!(mesh_vertex_count(&app.snapshot().expect("materialize projection")) > 0);
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trip_through_the_wrapper() {
    let mut app = app().await;
    let placeholder_vertex_count = mesh_vertex_count(&app.snapshot().expect("materialize projection"));
    assert!(placeholder_vertex_count > 0, "the seeded placeholder box must have vertices");
    artifact_app_laws::assert_undo_redo_round_trip(&mut app.0, RemodelingCommand::ClearResult(clear_result::ClearResult {}), |app| mesh_vertex_count(&app.snapshot().expect("materialize projection")), placeholder_vertex_count, 0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

#[semio_framework_async_macros::async_test]
async fn each_narrow_clear_touches_exactly_one_result_field() {
    let mut app = app().await;
    let before = app.snapshot().expect("snapshot before");
    let expectations = [before.results.sparse.is_some(), before.results.dense.is_some(), mesh_vertex_count(&before) != 0, !before.results.tracks.is_empty()];
    for (command, changed) in [
        RemodelingCommand::ClearSparse(clear_sparse::ClearSparse {}),
        RemodelingCommand::ClearDense(clear_dense::ClearDense {}),
        RemodelingCommand::ClearMeshResult(clear_mesh_result::ClearMeshResult {}),
        RemodelingCommand::ClearTracks(clear_tracks::ClearTracks {}),
    ].into_iter().zip(expectations) {
        let dispatched = dispatch(&mut app, command).await;
        assert_eq!(dispatched.edited_document(), changed, "{:?}", dispatched.lanes);
    }
}

#[semio_framework_async_macros::async_test]
async fn clearing_absent_geo_is_a_no_op() {
    let mut app = app().await;
    let before = app.snapshot().expect("snapshot before");
    assert!(before.results.geo.is_none());
    let result = dispatch(&mut app, RemodelingCommand::ClearGeoProducts(clear_geo_products::ClearGeoProducts {})).await;
    assert!(!result.edited_document());
    assert_eq!(app.snapshot().expect("snapshot after"), before);
}

#[test]
fn clearing_present_geo_emits_an_applicable_mutation() {
    use semio_plugin::{ArtifactView, ConfigView, HistoryView, NoConfig};
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::GeoProducts;
    let mut scene = RemodelingSnapshot::default();
    scene.results.geo = Some(GeoProducts::default());
    let history = HistoryView::empty();
    let document = ArtifactView::new(&scene, &history);
    let emit = clear_geo_products::handle(&clear_geo_products::ClearGeoProducts {}, &document, &ConfigView { snapshot: &NoConfig {}, window: None }).expect("clear present geo");
    assert_eq!(emit.artifact_mutations.len(), 1);
    let cleared = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&scene, &emit.artifact_mutations[0]).expect("present geo mutation applies");
    assert!(cleared.results.geo.is_none());
    assert_eq!(cleared.results.mesh, scene.results.mesh);
}

#[test]
fn narrow_clears_apply_to_present_results_only() {
    use semio_plugin::{ArtifactView, ConfigView, HistoryView, NoConfig};
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{DenseCloud, MotionTrackSummary, SparseCloud};
    let mut scene = RemodelingSnapshot::default();
    scene.results.sparse = Some(SparseCloud::default());
    scene.results.dense = Some(DenseCloud::default());
    scene.results.tracks = vec![MotionTrackSummary::default()];
    let history = HistoryView::empty();
    let document = ArtifactView::new(&scene, &history);
    let config = ConfigView { snapshot: &NoConfig {}, window: None };
    let emissions = [
        clear_sparse::handle(&clear_sparse::ClearSparse {}, &document, &config).unwrap(),
        clear_dense::handle(&clear_dense::ClearDense {}, &document, &config).unwrap(),
        clear_tracks::handle(&clear_tracks::ClearTracks {}, &document, &config).unwrap(),
    ];
    for (index, emit) in emissions.into_iter().enumerate() {
        assert_eq!(emit.artifact_mutations.len(), 1);
        let next = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&scene, &emit.artifact_mutations[0]).expect("present result clears");
        assert_eq!(next.results.sparse.is_none(), index == 0);
        assert_eq!(next.results.dense.is_none(), index == 1);
        assert_eq!(next.results.tracks.is_empty(), index == 2);
    }
}
