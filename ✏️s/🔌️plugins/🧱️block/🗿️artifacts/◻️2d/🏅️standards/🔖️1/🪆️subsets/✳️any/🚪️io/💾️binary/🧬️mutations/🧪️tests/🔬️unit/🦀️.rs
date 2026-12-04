
use crate::binary_mutations::*;
use crate::Block2dMutation;
use semio_s_artifact_block_2d_model::{BLOCK_2D_SCHEMA, Block2dSnapshot};
use store::{os_store::store_schema::ArtifactCommand, os_store::document_materialize::create_document_envelope};
use semio_s_artifact_block_2d_mut_node_kind::rename_node_kind::rename_node_kind;

#[test]
fn persisted_receiving_uses_the_authored_tagged_operation_source() {
    let operation = semio_s_artifact_block_2d_mut_handles::delete_handle("h0".into());
    let bytes = encode_op(&operation).expect("authored operation wire");
    let wire = <Block2dMutation as store::ArtifactPersistedOperation>::install_persisted_receiving(store::ArtifactOperationWire::semantic::<Block2dSnapshot>().with_batch_digest());
    assert_eq!(bytes[0], 1);
    assert!(bytes[1] < 128);
    let store::ArtifactPreparedOperationSource::Pack { tag, .. } = wire.source(&operation).expect("installed operation source") else { panic!("persisted source must stream the authored tagged record") };
    assert_eq!(tag, u64::from(bytes[1]));
    assert_eq!(decode_op(&bytes).expect("authored round trip"), operation);
}

#[semio_framework_async_macros::async_test]
async fn block2d_document_vcs_replays_granular_operations() {
    use semio_s_artifact_block_2d_mutations::Block2dStore;

    let mut store = Block2dStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(create_document_envelope(BLOCK_2D_SCHEMA, "block2d", Block2dSnapshot::default(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid initial state");
    store.install_document_store_owners_exact(store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<Block2dSnapshot, Block2dMutation>().expect("funded bounded document owners")).map_err(|(error, _)| error).expect("document owners install");
    store.dispatch(ArtifactCommand::Apply { mutations: vec![rename_node_kind("n1".into())], transaction: None }, &mut semio_os_kernel::os_vcs::io::binary::entity_identity::testing::fixture_identity()).await.expect("apply");
    let projection = store.snapshot().expect("snapshot");
    assert_eq!(projection.node_kind.name, "n1");
    store.close_owned_unscheduled().expect("block2d document store closes through its exact bounded owners");
}

#[semio_framework_async_macros::async_test]
async fn block2d_operation_binary_round_trips() {
    let operation = semio_s_artifact_block_2d_mut_handles::delete_handle("h0".into());
    let bytes = encode_op(&operation).expect("encode");
    assert_eq!(decode_op(&bytes).expect("decode"), operation);
}
