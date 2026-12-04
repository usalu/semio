//! ⚖️ The prepared Flow wire and original decoder share the authored binary frame.
use crate::schema::mutations::SemioFlowMutation;
use crate::schema::snapshot::SemioFlowSnapshot;
use protocol::{OpBinary, OpText};
use semio_os_kernel::os_store::{ArtifactOperationWire, ArtifactPersistedOperation, ArtifactPreparedOperationSource};

#[test]
fn prepared_flow_drag_binary_round_trips_through_original_receiver() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mutation = SemioFlowMutation::parse_op(fixture["text"].as_str().unwrap()).unwrap();
    let expected: Vec<u8> = serde_json::from_value(fixture["bytes"].clone()).unwrap();
    let encoded = mutation.encode_op().unwrap();
    assert_eq!(encoded, expected);
    let wire = <SemioFlowMutation as ArtifactPersistedOperation>::install_persisted_receiving(ArtifactOperationWire::semantic::<SemioFlowSnapshot>());
    let source = match wire.source(&mutation).unwrap() {
        ArtifactPreparedOperationSource::Encoded { body } => body.encode_once().unwrap(),
        _ => panic!("prepared Flow must use its authored binary source"),
    };
    assert_eq!(source, expected);
    assert_eq!(SemioFlowMutation::decode_op(&source).unwrap(), mutation);
    semio_os_kernel::os_dsl::original_receiving::check_receiving_round_trip(&[mutation]).unwrap();
}
