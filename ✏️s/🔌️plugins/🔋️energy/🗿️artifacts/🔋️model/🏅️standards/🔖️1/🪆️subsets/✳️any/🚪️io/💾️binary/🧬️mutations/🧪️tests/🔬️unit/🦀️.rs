use super::*;

#[semio_framework_async_macros::async_test]
async fn every_kind_round_trips_through_this_codec() {
    for operation in wire_probes() {
        let bytes = encode_op(&operation).expect("encode");
        assert_eq!(decode_op(&bytes).expect("decode"), operation);
        protocol::os_dsl::original_receiving::check_receiving_round_trip(std::slice::from_ref(&operation))
            .expect("native cursor receives the authored raw Pack record");
    }
}

/// 📮️ LAW: a bound store publishes the binary frame a reload decodes, never the canonical text.
#[test]
fn published_bytes_are_the_frame_a_reload_decodes() {
    use semio_os_kernel::os_store::{ArtifactOperationWire, ArtifactPersistedOperation, ArtifactPreparedOperationSource};
    let wire = <EnergyModelMutation as ArtifactPersistedOperation>::install_persisted_receiving(ArtifactOperationWire::canonical());
    for operation in wire_probes() {
        let Some(ArtifactPreparedOperationSource::Encoded { body }) = wire.source(&operation) else { panic!("the published source is not the binary frame") };
        assert_eq!(<EnergyModelMutation as protocol::OpBinary>::decode_op(&body.encode_once().expect("published frame")).expect("reload"), operation);
    }
}
