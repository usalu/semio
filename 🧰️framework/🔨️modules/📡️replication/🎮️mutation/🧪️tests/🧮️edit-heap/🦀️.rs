use super::*;
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🧮️edit-heap/🔣️.json")).expect("edit heap fixture parses")
}

fn text(case: &serde_json::Value, key: &str) -> Option<String> {
    case[key].as_u64().map(|bytes| String::with_capacity(bytes as usize))
}

fn build(case: &serde_json::Value) -> Edit<u64> {
    let count = |key: &str| case[key].as_u64().expect("count") as usize;
    let id = String::with_capacity(count("editId"));
    let inverse: Vec<u64> = (0..count("inverse") as u64).collect();
    let dependencies = Vec::with_capacity(count("dependencies"));
    let meta = MutationMeta {
        mutation_id: Some(semio_framework_replication_ids::MutationId(String::with_capacity(count("mutationId")))),
        dependencies,
        base_version: 0,
        author_id: None,
        timestamp: semio_framework_replication_ids::HybridLogicalTimestamp { actor: 1, physical_ms: 2, logical: 3 },
        undo_policy: semio_framework_replication_wire_core::UndoPolicy::ExactBaseOnly,
        payload_hash: None,
        semantic_kind: None,
        label: text(case, "label"),
        group_id: text(case, "group"),
        origin: Default::default(),
        transaction: None,
    };
    Edit {
        id,
        actor: None,
        line: text(case, "line"),
        forwards: Vec::with_capacity(count("forwards")),
        inverse: inverse.into(),
        mutation_meta: vec![meta],
        verb: text(case, "verb"),
        sequence_number: 0,
        started_at: String::with_capacity(count("startedAt")),
        finished_at: text(case, "finishedAt"),
    }
}

/// 🧮️ The language-agnostic law: the reported owned heap equals what the allocator retained, and a third-party read of the same allocations (the std allocator observation) agrees.
#[test]
fn owned_heap_bytes_equal_the_net_allocator_retention_of_the_built_edit() {
    let fixture = fixture();
    assert_eq!(fixture["schema"].as_str(), Some("semio.replication.edit-heap"));
    for case in fixture["cases"].as_array().expect("cases") {
        let id = case["id"].as_str().expect("case id");
        let (edit, heap) = observe(|| build(case));
        let net = heap.requested_bytes - heap.released_bytes;
        assert_eq!(edit.owned_heap_bytes(), net, "{id}: owned heap bytes against net allocator retention");
        drop(edit);
    }
}
