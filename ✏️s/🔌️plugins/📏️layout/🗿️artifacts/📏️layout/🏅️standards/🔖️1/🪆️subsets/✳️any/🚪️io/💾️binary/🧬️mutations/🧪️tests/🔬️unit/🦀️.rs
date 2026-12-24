use semio_os_kernel as store;
use crate::LayoutMutation;
use crate::binary::*;
use semio_s_artifact_layout_layout_mutations_content::rename_layout;

#[semio_framework_async_macros::async_test]
async fn op_binary_round_trips_and_agrees_with_text() {
    let operation = LayoutMutation::RenameLayout(rename_layout::RenameLayout { new_name: "Renamed".into() });
    semio_os_store_test_support::assert_op_text_binary_equivalence(&operation);
    let bytes = encode_op(&operation).expect("encode");
    assert_eq!(decode_op(&bytes).expect("decode"), operation);
}

#[test]
fn original_receiving_uses_the_layout_protocol_tag_for_the_page_drawing() {
    use semio_framework_value::{DslValue, FromValue, NativeReceive};
    use store::os_dsl::original_receiving::{RetainedCloneGrant, ReceivingStock, receive_to_completion};
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../🧬️schema/🧬️mutations/🖊️set-page-background-drawing/🧪️tests/🔣️transport.json"
    )).unwrap();
    let stock = RetainedCloneGrant {
        maximum_items: 1 << 20,
        maximum_copy_bytes: 1 << 28,
        maximum_capacity_bytes: 1 << 28,
        maximum_release_bytes: 1 << 28,
        maximum_depth: 128,
    };
    let quantum = RetainedCloneGrant {
        maximum_items: 64,
        maximum_copy_bytes: 1 << 19,
        maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 2 << 20,
        maximum_depth: 128,
    };
    type Receiver = <LayoutMutation as NativeReceive<(String, DslValue)>>::Receiver;
    let receiver_bytes = std::mem::size_of::<Receiver>();
    assert!(receiver_bytes < quantum.maximum_copy_bytes, "Layout native receiver is {receiver_bytes} bytes");
    for case in fixture["cases"].as_array().unwrap() {
        let operation = LayoutMutation::from_value(DslValue::from(&case["input"])).unwrap();
        let bytes = encode_op(&operation).expect("encode Layout page Drawing operation");
        assert_eq!(&bytes[..2], &[1, 59]);
        let budget = ReceivingStock { stock, quantum, fuel: 1 << 20 };
        assert_eq!(receive_to_completion::<LayoutMutation>(&bytes, (0, bytes.len()), budget).unwrap(), operation, "{}", case["name"]);
    }
}

#[test]
fn every_protocol_tag_round_trips_a_committed_witness() {
    use semio_os_kernel::SemanticMutation as _;
    let witnesses = crate::parity::witnesses();
    let mut tags = std::collections::BTreeSet::new();
    for record in COMPONENT_PROTOCOL_SEMIO.lines().filter_map(|line| line.strip_prefix("record ")) {
        let (kind, tag) = record.split_once(" tag=").expect("tagged record");
        let tag: u8 = tag.parse().expect("one-byte varint tag");
        assert!(tags.insert(tag), "{kind}: tag {tag} is assigned twice");
        let mut rows = witnesses.iter().filter(|(_, _, mutation)| mutation.semantics().kind == kind).peekable();
        assert!(rows.peek().is_some(), "{kind}: no committed witness");
        for (name, _, mutation) in rows {
            let bytes = encode_op(mutation).expect("encode");
            assert_eq!(&bytes[..2], &[1, tag], "{name}");
            assert_eq!(&decode_op(&bytes).expect("decode"), mutation, "{name}");
        }
    }
    assert_eq!(tags.len(), crate::KINDS.len(), "one record per declared kind");
}

#[semio_framework_async_macros::async_test]
async fn document_binary_round_trips_a_store_with_applied_operations() {
    use semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA;

    let initial = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let envelope: semio_s_artifact_layout_layout_host::LayoutEnvelope = store::os_store::document_materialize::create_document_envelope(LAYOUT_DOCUMENT_SCHEMA, "layout-doc-binary-test", initial, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut doc_store = semio_s_artifact_layout_layout_host::new_layout_store(envelope, store::ActorId(store::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store fixture");
    doc_store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![LayoutMutation::RenameLayout(rename_layout::RenameLayout { new_name: "Renamed".into() })], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply rename");
    semio_os_store_test_support::assert_document_text_round_trip(&doc_store).await;
    semio_os_store_test_support::assert_document_pack_round_trip(&doc_store).await;
    semio_os_store_test_support::assert_live_equals_replay(&doc_store).await;
}
