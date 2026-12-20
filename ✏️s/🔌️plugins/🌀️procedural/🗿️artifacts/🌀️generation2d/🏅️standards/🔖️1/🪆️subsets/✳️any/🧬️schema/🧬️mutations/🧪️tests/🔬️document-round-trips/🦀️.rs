use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_procedural_2d_mutations::{create_widget, Generation2dMutation};
use semio_framework_artifact_flow_flow::Widget;
use semio_os_store_test_support as test_support;
use store::os_store::store_schema::ArtifactCommand;

#[semio_framework_async_macros::async_test]
async fn document_text_round_trip_with_operation_applied() {
    let mut store = semio_s_artifact_procedural_2d_testkit::store_fixture::document_store(Generation2dSnapshot::default()).await;
    store.dispatch(ArtifactCommand::Apply { mutations: vec![create_widget::<Generation2dMutation>(3, Widget::InputNote { id: "note-9".into(), text: String::new() })], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    test_support::assert_document_text_round_trip(&store).await;
    test_support::assert_document_pack_round_trip(&store).await;
    semio_s_artifact_procedural_2d_testkit::store_fixture::close(store);
}
