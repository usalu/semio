use super::*;

fn hex(value: &str) -> Vec<u8> {
    value.as_bytes().as_chunks::<2>().0.iter().map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect()
}

fn transition_record(doc_id: &str, actor: &str, transition: protocol::HistoryTransition, timestamp: (u64, u64, u64)) -> HistoryTransitionRecord {
    let envelope = protocol::history_transition_envelope(
        &transition,
        &protocol::ArtifactId(doc_id.to_string()),
        &protocol::ActorId(actor.into()),
        Vec::new(),
        protocol::HybridLogicalTimestamp { actor: timestamp.0, physical_ms: timestamp.1, logical: timestamp.2 },
    );
    HistoryTransitionRecord::from_envelope(&envelope)
}

fn commit(checkpoint_id: &str, parent_id: Option<&str>, change_id: &str, mutation_ids: &[&str]) -> protocol::HistoryTransition {
    protocol::HistoryTransition::Commit(protocol::TransitionCheckpoint {
        checkpoint_id: checkpoint_id.to_string(),
        parent_id: parent_id.map(str::to_string),
        change_id: change_id.to_string(),
        mutation_ids: mutation_ids.iter().map(|id| protocol::MutationId(id.to_string())).collect(),
        description: None,
        saved_at: "2024-01-15T10:31:00Z".to_string(),
        authors: vec![protocol::Author { id: "u1".to_string(), name: "Ueli Saluz".to_string(), avatar: None }],
        message: Some("first checkpoint".to_string()),
        timestamp: "2024-01-15T10:32:00Z".to_string(),
        line_id: None,
    })
}

async fn sample_log() -> HistoryLog {
    HistoryLog {
        doc_id: "doc-1".to_string(),
        schema: "org.semio.demo.v1".to_string(),
        edits: [
            HistoryEdit { line: None,
                id: "edit-1".to_string(),
                actor: Some("alice".into()),
                started_at: "2024-01-15T10:30:00Z".to_string(),
                finished_at: Some("2024-01-15T10:30:05Z".to_string()), verb: Some("typeText".to_string()),
                ops: vec![OpPayload { text: Some("set foo=1".to_string()), binary: None }, OpPayload { text: Some("set bar=2".to_string()), binary: None }].into(),
                inverse: Default::default(),
                meta: None, lane: None,
            },
            HistoryEdit { line: None,
                id: "edit-2".to_string(),
                actor: None,
                started_at: "not-a-canonical-timestamp".to_string(),
                finished_at: None, verb: None,
                ops: vec![OpPayload { text: Some("set baz=3".to_string()), binary: None }].into(),
                inverse: Default::default(),
                meta: Some(vec![HistoryOpMeta {
                    op_id: Some("op-1".to_string()),
                    dependencies: vec!["edit-1".to_string()],
                    base_version: 7,
                    author_id: Some("alice".into()),
                    hlt: Some((1, 1_700_000_000_000, 3)),
                    undo_policy: 2,
                    payload_hash: Some([9u8; 32]),
                    group_id: Some("group-composite-1".to_string()),
                    origin: protocol::mutation::MutationOrigin::Contributed { plugin_id: "flow".to_string(), mutation_id: protocol::ids::SchemaId("widget.doc#recolor".to_string()), payload_hash: protocol::ids::PayloadHash([3u8; 32]) },
                    messages: Vec::new(),
                    transaction: Some(protocol::mutation::TransactionRef { id: "tx-0123456789abcdef".to_string(), tool: "s.puzzle.2d#select".to_string() }),
                    references: None,
                }].into()), lane: None,
            },
        ].into_iter().collect(),
        transitions: vec![
            transition_record("doc-1", "alice", commit("ck-1", None, "change-1", &["edit-1#0", "edit-1#1", "op-1"]), (1, 1_700_000_001_000, 0)),
            transition_record("doc-1", "alice", protocol::HistoryTransition::Branch { alternative_id: "alt-1".to_string(), name: "main".to_string(), checkpoint_id: "ck-1".to_string() }, (1, 1_700_000_001_000, 1)),
        ],
        composition: None,
        conflicts: Vec::new(),
        viewer_line: None,
        viewer_checkpoint: None,
    }
}

async fn sample_conflicts() -> Vec<HistoryConflict> {
    vec![
        HistoryConflict {
            id: "conflict-quarantine-1".to_string(),
            kind: 0,
            status: 0,
            actors: vec!["alice".into(), "bob".into()],
            hlt: (1, 1_700_000_000_000, 4),
            edit_ids: Vec::new(),
            envelopes: vec![vec![1, 2, 3], vec![4, 5, 6, 7]],
            messages: vec![HistoryMessage { level: 2, code: "mutation.duplicate-id".to_string(), message: "id collided".to_string(), target: vec!["node-1".to_string()], op_index: Some(0) }],
        },
        HistoryConflict {
            id: "conflict-degraded-1".to_string(),
            kind: 1,
            status: 1,
            actors: vec!["carol".into()],
            hlt: (2, 1_700_000_001_000, 0),
            edit_ids: vec!["edit-1".to_string(), "edit-2".to_string()],
            envelopes: Vec::new(),
            messages: vec![
                HistoryMessage { level: 0, code: "mutation.cascade".to_string(), message: "cascaded".to_string(), target: Vec::new(), op_index: None },
                HistoryMessage { level: 1, code: "mutation.partial".to_string(), message: "partial apply".to_string(), target: vec!["a".to_string(), "b".to_string()], op_index: Some(1) },
            ],
        },
    ]
}

include!("🧩️composition-and-retained-decode/🦀️.rs");

include!("⚔️conflicts-and-messages/🦀️.rs");

include!("📜️text-grammar-and-payloads/🦀️.rs");

include!("🔐️codec-and-append/🦀️.rs");

include!("🧮️fold-scan-frontier-and-index/🦀️.rs");

include!("⏳️native-fold-law/🦀️.rs");
include!("📇️head-record/🦀️.rs");
include!("➕️history-tail/🦀️.rs");

#[test]
fn original_history_receipt_mismatch_retains_primary_without_allocating_a_failure_frame(){
 let law:serde_json::Value=serde_json::from_str(include_str!("history-receipt.json")).unwrap();
 let(positive,born,_)=semio_os_history_testing_retirement::observe_backing(||Vec::<u8>::with_capacity(73));assert_eq!(born,73);drop(positive);
 for row in law["cases"].as_array().unwrap(){
  let primary=ValueError::new(ValueRefusalKind::InvalidValue,law["primary"].as_str().unwrap().to_owned());let pointer=primary.message.as_ptr();
  let grant=RetainedCloneGrant{maximum_items:1,maximum_depth:1,maximum_copy_bytes:row["copiedBytes"].as_u64().unwrap()as usize,..Default::default()};let original=if row["grantMatches"].as_bool().unwrap(){grant}else{RetainedCloneGrant{maximum_items:0,..grant}};
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:grant.maximum_copy_bytes,..Default::default()};
  let(failure,born,released)=semio_os_history_testing_retirement::observe_backing(||receive_failure(Some((original,progress)),grant,primary));
  assert_eq!((born,released),(0,0));assert_eq!(failure.primary().unwrap().message.as_ptr(),pointer);assert_eq!(failure.receipt_refusal().is_some(),row["receiptRefused"].as_bool().unwrap());assert_eq!(failure.retained_progress(),progress);
 }
}

/// 🧺️ The cold fold funds whatever its retirement owner demands: histories of every size with undos and redos in between fold,
/// and exactly the undone edits are missing from the applied ones.
#[test]
fn cold_fold_retires_every_history_size() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/cold-fold-sizes.json")).unwrap();
    let (undo, redo) = (law["undoEvery"].as_u64().unwrap(), law["redoEvery"].as_u64().unwrap());
    for count in law["edits"].as_array().unwrap().iter().map(|count| count.as_u64().unwrap()) {
        let edits = (1..=count).map(|index| HistoryEdit { line: None, id: format!("edit-{index}"), actor: Some("alice".into()), started_at: "2024-01-15T10:30:00Z".to_string(), finished_at: None, verb: None, ops: vec![OpPayload { text: Some(format!("set value={index}")), binary: None }].into(), inverse: Default::default(), meta: None, lane: None }).collect::<Vec<_>>();
        let mut transitions = Vec::new();
        let mut withdrawn = 0;
        for index in (1..=count).filter(|index| index % undo == 0) {
            let target = || vec![protocol::MutationId(format!("edit-{index}#0"))];
            transitions.push(transition_record("doc-1", "alice", protocol::HistoryTransition::Revert { mutation_ids: target() }, (1, 1_700_000_000_000 + index, 0)));
            if index % redo == 0 { transitions.push(transition_record("doc-1", "alice", protocol::HistoryTransition::Reinstate { mutation_ids: target() }, (1, 1_700_000_000_000 + index, 1))); } else { withdrawn += 1; }
        }
        let log = HistoryLog { doc_id: "doc-1".to_string(), schema: "org.semio.demo.v1".to_string(), edits: edits.into_iter().collect(), transitions, ..Default::default() };
        let fold = log.fold().unwrap_or_else(|error| panic!("{count} edits: {error}"));
        assert_eq!(fold.applied.len() as u64, count - withdrawn, "{count} edits");
    }
}

/// 🫙️ A history without one edit folds too: its retirement owners are empty and demand nothing.
#[test]
fn cold_fold_folds_the_empty_history() {
    let fold = HistoryLog { doc_id: "doc-1".to_string(), schema: "org.semio.demo.v1".to_string(), ..Default::default() }.fold().unwrap();
    assert!(fold.applied.is_empty() && fold.redo.is_empty() && fold.checkpoints.is_empty());
}

/// ⚖️ LAW: a history the writer saves is read back up to the ceiling of the document archive; a longer one is refused and
/// nothing of it is saved.
#[semio_framework_async_macros::async_test]
async fn a_history_saves_and_reopens_at_its_ceiling_and_is_refused_above_it() {
    let ceiling = HistoryReadLimits::DOCUMENT.file_bytes as usize;
    assert_eq!(ceiling, 128 * 1024 * 1024);
    let log = |edits: usize, bytes: usize| HistoryLog {
        doc_id: "doc-1".to_string(),
        schema: "org.semio.demo.v1".to_string(),
        edits: (0..edits)
            .map(|index| HistoryEdit { line: None, id: format!("edit-{index}"), actor: None, started_at: "2024-01-15T10:30:00Z".to_string(), finished_at: None, verb: None, ops: vec![OpPayload { text: None, binary: Some(vec![7; bytes]) }].into(), inverse: Default::default(), meta: None, lane: None })
            .collect(),
        transitions: Vec::new(),
        composition: None,
        conflicts: Vec::new(),
        viewer_line: None,
        viewer_checkpoint: None,
    };
    let saved = encode_history(&log(8, ceiling / 8 - 4096), &EncodeOptions::default()).await.expect("a history within the ceiling saves");
    assert!(saved.len() <= ceiling && saved.len() > ceiling - 65_536);
    assert_eq!(decode_history(&saved, &DecodeOptions::default()).await.expect("and reopens").edits.len(), 8);
    let refused = encode_history(&log(9, ceiling / 8), &EncodeOptions::default()).await;
    assert!(matches!(refused, Err(ProtocolError::LimitExceeded(SAVED_HISTORY_REFUSAL))), "a longer history is refused before it is saved");
}
