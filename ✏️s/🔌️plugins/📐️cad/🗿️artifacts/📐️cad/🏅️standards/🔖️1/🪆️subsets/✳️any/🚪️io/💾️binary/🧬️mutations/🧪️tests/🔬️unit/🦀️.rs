extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
use semio_s_artifact_cad_cad_host::new_cad_store;
use semio_s_artifact_cad_cad_mutations::standards::v1::subsets::any::io::binary::mutations::*;
use semio_s_artifact_cad_cad_mutations::CadMutation;
use protocol::OpBinary;
use semio_s_artifact_cad_cad_mut_slots::create_shape_model::CreateShapeModel;
use semio_s_artifact_cad_cad_model::{snapshot::empty_cad_snapshot, snapshot::CAD_DOCUMENT_SCHEMA};
use semio_s_artifact_cad_cad_testing::sample_model_child;
use store::{os_store::document_materialize::create_document_envelope, os_store::store_schema::ArtifactCommand};

#[semio_framework_async_macros::async_test]
async fn encode_decode_op_round_trips_a_representative_operation() {
    let sample = sample_model_child("op-round-trip-1");
    let operation = CadMutation::CreateShapeModel(CreateShapeModel { child_id: sample.child_id.clone(), target: sample.target.clone() });
    let bytes = encode_op(&operation).expect("encode");
    assert_eq!(decode_op(&bytes).expect("decode"), operation);
}

#[semio_framework_async_macros::async_test]
async fn cad_projection_defaults() {
    let store = new_cad_store(create_document_envelope(CAD_DOCUMENT_SCHEMA, "cad", empty_cad_snapshot(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("store");
    assert_eq!(store.snapshot().expect("projection").id, "cad");
}

#[semio_framework_async_macros::async_test]
async fn create_shape_model_round_trips_through_store() {
    let mut store = new_cad_store(create_document_envelope(CAD_DOCUMENT_SCHEMA, "cad", empty_cad_snapshot(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("store");
    let sample = sample_model_child("store-round-trip-1");
    store.dispatch(ArtifactCommand::Apply { mutations: vec![CadMutation::CreateShapeModel(CreateShapeModel { child_id: sample.child_id.clone(), target: sample.target.clone() })], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    let scene = store.snapshot().expect("projection");
    assert_eq!(scene.shape_model.expect("shape_model set").child_id, sample.child_id);
}

/// 🔁️ LAW: the persisted wire of every parent leaf shape (a nested block with and without its optional index, a child handle, a node patch) is accepted by the original native receiver that history hydration runs.
#[test]
fn persisted_parent_operation_bytes_are_accepted_by_the_original_native_receiver() {
    use semio_s_artifact_cad_cad_model::snapshot::CadNode;
    use semio_s_artifact_cad_cad_mut_nodes::create_node::CreateNode;
    let node = || CadNode { id: "node-3".into(), label: "Column".into(), kind: "solid".into() };
    let sample = sample_model_child("receiving-1");
    let operations = vec![
        CadMutation::CreateNode(CreateNode { node: node(), index: None }),
        CadMutation::CreateNode(CreateNode { node: node(), index: Some(1) }),
        CadMutation::CreateShapeModel(CreateShapeModel { child_id: sample.child_id.clone(), target: sample.target.clone() }),
    ];
    ::semio_os_kernel::os_dsl::original_receiving::check_receiving_round_trip(&operations).expect("persisted operation bytes must be accepted by the original native operation receiver");
}

#[test]
fn installed_parent_operation_wire_uses_the_authored_binary_codec() {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_s_artifact_cad_cad_model::snapshot::{CadNode, CadSnapshot};
    use semio_s_artifact_cad_cad_mut_nodes::create_node::CreateNode;
    use store::{ArtifactPreparedOperationCursor, os_store::{ArtifactOperationWire, ArtifactPersistedOperation}};

    let law: serde_json::Value = serde_json::from_str(include_str!("wire-law.json")).expect("parent operation wire law");
    let wire = CadMutation::install_persisted_receiving(ArtifactOperationWire::semantic::<CadSnapshot>());
    let mut caller = OriginalWorkFixture::new();
    for row in law["cases"].as_array().expect("wire cases") {
        let operation = match row["kind"].as_str().expect("operation kind") {
            "create-node" => CadMutation::CreateNode(CreateNode { node: CadNode { id: "node-3".into(), label: "Column".into(), kind: "solid".into() }, index: row["index"].as_u64().map(|index| index as _) }),
            "create-shape-model" => {
                let sample = sample_model_child("wire-parity");
                CadMutation::CreateShapeModel(CreateShapeModel { child_id: sample.child_id, target: sample.target })
            }
            _ => panic!("unknown parent wire case"),
        };
        let expected = operation.encode_op().expect("authored operation bytes");
        assert_eq!(expected[..2], [law["format"].as_u64().unwrap() as u8, row["tag"].as_u64().unwrap() as u8]);
        let mut cursor = ArtifactPreparedOperationCursor::default();
        let mut actual = Vec::new();
        for _ in 0..expected.len() * 128 + 2048 {
            let mut chunk = [0; 64];
            let source = wire.source(&operation).expect("installed original wire source");
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: cursor.next_minimum_copy_bytes().max(chunk.len()), maximum_capacity_bytes: cursor.next_capacity_byte_demand().expect("wire capacity quote"), maximum_release_bytes: 0, maximum_depth: cursor.next_depth_demand(source).expect("wire depth quote") };
            let (step, _) = caller.turn(OriginalWorkFixture::stock(), |cx| Ok(cx.with_original_effect(grant, |_, effect| cursor.advance(source, &mut chunk, effect))?)).expect("original fixture turn").expect("funded wire step");
            let step = step.unwrap_or_else(|error| panic!("parent wire write: {}", error.reason));
            actual.extend_from_slice(&chunk[..step.written_bytes]);
            if step.complete { break; }
        }
        assert!(cursor.complete, "installed parent wire did not finish");
        for _ in 0..expected.len() * 128 + 2048 {
            let demand = cursor.retirement_demands().expect("wire retirement quote");
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let (step, _) = caller.turn(OriginalWorkFixture::stock(), |cx| Ok(cx.with_original_effect(grant, |_, effect| cursor.close(effect))?)).expect("original fixture turn").expect("funded wire close");
            if step.unwrap_or_else(|error| panic!("parent wire close: {}", error.reason)).complete { break; }
        }
        assert!(cursor.closed, "installed parent wire did not retire");
        assert_eq!(actual, expected);
    }
    caller.finish();
}
