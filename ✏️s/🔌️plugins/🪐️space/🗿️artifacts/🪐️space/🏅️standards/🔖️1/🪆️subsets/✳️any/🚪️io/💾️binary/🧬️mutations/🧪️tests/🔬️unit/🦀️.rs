
use crate::standards::v1::subsets::any::io::binary::mutations::*;
use crate::standards::v1::subsets::any::schema::mutations::{rename_artifact, touch_artifact, SSpaceMutation};
use crate::standards::v1::subsets::any::schema::snapshot::SSpaceSnapshot;

#[test]
fn persisted_receiving_uses_the_authored_tagged_operation_source() {
    let wire = <SSpaceMutation as store::ArtifactPersistedOperation>::install_persisted_receiving(
        store::ArtifactOperationWire::semantic::<SSpaceSnapshot>().with_batch_digest(),
    );
    for operation in [rename_artifact("artifact-1".into(), "Renamed".into()), touch_artifact("artifact-1".into(), 7, "user:1".into())] {
        let bytes = encode_op(&operation).expect("authored operation wire");
        assert_eq!(bytes[0], 1);
        assert!(bytes[1] < 128);
        let store::ArtifactPreparedOperationSource::Pack { tag, .. } = wire.source(&operation).expect("installed operation source") else {
            panic!("persisted source must stream the authored tagged record");
        };
        assert_eq!(tag, u64::from(bytes[1]));
        assert_eq!(decode_op(&bytes).expect("authored round trip"), operation);
    }
}

#[semio_framework_async_macros::async_test]
async fn op_binary_round_trips_and_agrees_with_text() {
    let operation = touch_artifact("artifact-1".into(), 7, "user:1".into());
    semio_os_store_test_support::assert_op_text_binary_equivalence(&operation);
    let bytes = encode_op(&operation).expect("encode");
    assert_eq!(decode_op(&bytes).expect("decode"), operation);
}
