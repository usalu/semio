use super::semio_flow_into_sequence::SemioFlowIntoSequence;
use super::semio_table_into_sequence::SemioTableIntoSequence;
use super::sequence_into_semio_flow::SequenceIntoSemioFlow;
use super::sequence_into_semio_table::SequenceIntoSemioTable;
use crate::{SequenceHostSnapshot, SequenceSnapshot};
use semio_framework::io_schema::IoPayload;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_test_original_snapshot_owners::{original_grant, with_decoding, with_encoding};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Deserializer, IoRunControl, Serializer};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot;
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;

fn cases() -> Vec<serde_json::Value> {
    let vectors: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🚪️io/🧪️tests/🧫️fixtures/🔁️carrier-contracts.json")).expect("neutral vectors");
    vectors["cases"].as_array().expect("cases").clone()
}

fn snapshot(fixture: &serde_json::Value) -> neural_engine::ColdOwner<SequenceSnapshot> {
    let host: SequenceHostSnapshot = semio_framework_pack_json::from_json_str(&fixture.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    neural_engine::ColdOwner::new(SequenceSnapshot::from_host_snapshot(host))
}

fn export<T: Serializer<SequenceSnapshot>>(snapshot: &SequenceSnapshot) -> IoPayload {
    with_encoding(|owner| semio_framework_async::poll::resolve_ready(T::serialize(snapshot, &ArchiveChildren::empty(), &mut IoRunControl::encoding(owner.native(), original_grant())))).expect("export").value
}

fn import<T: Deserializer<SequenceSnapshot>>(payload: &IoPayload) -> (neural_engine::ColdOwner<SequenceHostSnapshot>, Vec<String>) {
    let outcome = with_decoding(|owner| semio_framework_async::poll::resolve_ready(T::deserialize(payload, &mut IoRunControl::decoding(owner.native(), original_grant())))).expect("import");
    let value = neural_engine::ColdOwner::new(outcome.value);
    (neural_engine::ColdOwner::new(value.to_host_snapshot()), outcome.diagnostics.iter().map(|diagnostic| diagnostic.code.to_string()).collect())
}

fn binary<S: pack::snapshot::ArtifactPack>(payload: &IoPayload) -> S {
    let IoPayload::Binary(bytes) = payload else { panic!("binary hub snapshot") };
    S::decode_pack(bytes).expect("hub snapshot pack")
}

fn step_ids(fixture: &serde_json::Value) -> Vec<String> {
    fixture["steps"].as_array().expect("steps").iter().map(|step| step["id"].as_str().expect("id").to_string()).collect()
}

#[test]
fn flow_round_trip_is_exact() {
    for case in cases() {
        let source = snapshot(&case["fixture"]);
        let payload = export::<SequenceIntoSemioFlow>(&source);
        let hub: SemioFlowSnapshot = binary(&payload);
        assert_eq!(hub.nodes.iter().map(|node| node.id.clone()).collect::<Vec<_>>(), step_ids(&case["fixture"]));
        assert_eq!(hub.edges.len(), case["fixture"]["edges"].as_array().expect("edges").len());
        let (restored, codes) = import::<SemioFlowIntoSequence>(&payload);
        assert_eq!(codes, ["sequence.import.child-content"]);
        assert_eq!(*restored, *neural_engine::ColdOwner::new(source.to_host_snapshot()));
    }
}

#[test]
fn table_round_trip_keeps_step_order_and_edges() {
    for case in cases() {
        let source = snapshot(&case["fixture"]);
        let payload = export::<SequenceIntoSemioTable>(&source);
        let hub: SemioTableSnapshot = binary(&payload);
        let ids = hub.rows.iter().map(|row| match &row.cells[0] { SemioValue::Str { value } => value.clone(), _ => panic!("id cell") }).collect::<Vec<_>>();
        assert_eq!(ids, step_ids(&case["fixture"]));
        assert_eq!(hub.columns.len(), 8);
        let (restored, codes) = import::<SemioTableIntoSequence>(&payload);
        assert_eq!(codes, ["sequence.import.child-content"]);
        let original = neural_engine::ColdOwner::new(source.to_host_snapshot());
        assert_eq!(restored.steps, original.steps);
        let sorted = |edges: &[crate::SequenceEdge]| {
            let mut edges = edges.to_vec();
            edges.sort_by(|left, right| left.id.cmp(&right.id));
            edges
        };
        assert_eq!(sorted(&restored.edges), sorted(&original.edges));
    }
}
