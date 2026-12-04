use super::*;
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_s_artifact_procedural_3d_model::GENERATION_3D_SCHEMA;
use semio_framework_artifact_flow_flow::{CameraJson, SynapseSpec, Widget, WidgetLayout};
use semio_os_store_test_support as test_support;
use store::{os_store::document_materialize::create_document_envelope, os_store::store_schema::ArtifactCommand};

#[test]
fn persisted_receiver_accepts_the_full_pack_value_operation() {
    let mutation = Generation3dMutation::ChangeSchema(ChangeSchema { new_schema: "flow.host_snapshot".into() });
    let wire = <Generation3dMutation as store::ArtifactPersistedOperation>::install_persisted_receiving(store::ArtifactOperationWire::canonical());
    assert!(wire.original_pack_value(&mutation).is_some());
    assert_eq!(decode_op(&encode_op(&mutation).unwrap()).unwrap(), mutation);
}

#[test]
fn op_text_round_trip_create_widget() {
    test_support::assert_op_line_round_trip(&Generation3dMutation::CreateWidget(CreateWidget { index: 2, widget: Widget::InputNote { id: "note-9".into(), text: "hello \"world\"".into() } }));
}

#[test]
fn op_text_round_trip_delete_widget() {
    test_support::assert_op_line_round_trip(&Generation3dMutation::DeleteWidget(DeleteWidget { id: "note-9".into() }));
}

#[test]
fn op_text_round_trip_connect_synapse() {
    test_support::assert_op_line_round_trip(&Generation3dMutation::ConnectSynapse(ConnectSynapse {
        index: 1,
        synapse: SynapseSpec { id: "e1".into(), from: "height".into(), to: "extrude".into(), from_port: "number".into(), to_port: String::new() },
    }));
}

#[test]
fn op_text_round_trip_disconnect_synapse() {
    test_support::assert_op_line_round_trip(&Generation3dMutation::DisconnectSynapse(DisconnectSynapse { id: "e1".into() }));
}

#[test]
fn op_text_round_trip_move_widget() {
    test_support::assert_op_line_round_trip(&Generation3dMutation::MoveWidget(MoveWidget { id: "extrude".into(), layout: WidgetLayout { x: 12.5, y: -8.25 } }));
}

#[test]
fn op_text_round_trip_delete_widget_position() {
    test_support::assert_op_line_round_trip(&Generation3dMutation::DeleteWidgetPosition(DeleteWidgetPosition { id: "extrude".into() }));
}

#[test]
fn op_text_round_trip_update_camera() {
    test_support::assert_op_line_round_trip(&Generation3dMutation::UpdateCamera(UpdateCamera { camera: CameraJson { x: 1.5, y: -2.5, zoom: 1.2 } }));
}

#[test]
fn op_text_round_trip_change_schema() {
    test_support::assert_op_line_round_trip(&Generation3dMutation::ChangeSchema(ChangeSchema { new_schema: "flow.host_snapshot".into() }));
}

#[test]
fn op_text_round_trip_create_generation() {
    let generation = semio_framework_artifact_playbook_playbook::FormGeneration { id: "generation-1".into(), name: "Generation 1".into(), values: semio_framework_artifact_playbook_playbook::PlaybookValues::new() };
    test_support::assert_op_line_round_trip(&Generation3dMutation::CreateGeneration(CreateGeneration { generation: generation.clone(), index: None }));
    test_support::assert_op_line_round_trip(&Generation3dMutation::CreateGeneration(CreateGeneration { generation, index: Some(2) }));
}

#[test]
fn op_binary_round_trip_create_generation_keeps_its_index() {
    let generation = semio_framework_artifact_playbook_playbook::FormGeneration { id: "generation-1".into(), name: "Generation 1".into(), values: semio_framework_artifact_playbook_playbook::PlaybookValues::new() };
    for index in [None, Some(0), Some(3)] {
        let mutation = Generation3dMutation::CreateGeneration(CreateGeneration { generation: generation.clone(), index });
        assert_eq!(decode_op(&encode_op(&mutation).expect("encode")).expect("decode"), mutation);
    }
}

#[test]
fn op_text_parse_rejects_unknown_operation() {
    let error = <Generation3dMutation as protocol::OpText>::parse_op("bogus-op id=\"w-1\"").expect_err("unknown operation must fail to parse");
    assert!(error.to_string().contains("unknown operation"), "unexpected error: {error}");
}

#[semio_framework_async_macros::async_test]
async fn document_text_round_trip_with_operation_applied() {
    let mut store = semio_s_artifact_procedural_3d_testkit::store_fixture::document_store(Generation3dSnapshot::default()).await;
    store.dispatch(ArtifactCommand::Apply { mutations: vec![Generation3dMutation::CreateWidget(CreateWidget { index: 3, widget: Widget::InputNote { id: "note-9".into(), text: String::new() } })], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    test_support::assert_document_text_round_trip(&store).await;
    test_support::assert_document_pack_round_trip(&store).await;
    semio_s_artifact_procedural_3d_testkit::store_fixture::close(store);
}
