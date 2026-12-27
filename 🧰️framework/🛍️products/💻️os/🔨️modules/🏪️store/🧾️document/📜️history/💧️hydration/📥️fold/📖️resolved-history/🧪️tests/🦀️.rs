//! 🧪️ Actual caller and paid lifecycle laws for the document history fold.
use semio_os_store_document::persisted_document_hydration::OriginalDocumentHistoryFold;
use semio_framework_job::{close_original_effect_step, OriginalNativeRetirement};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep};
use semio_os_spr::HistoryLog;
use std::sync::Arc;
use semio_framework_job::{allocate_operation_id, Generation, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_os_spr::{ActorId, ArtifactId, HistoryEdit, HistoryOpMeta, HistoryTransition, HistoryTransitionRecord, HybridLogicalTimestamp, MutationId, OpPayload, history_transition_envelope};

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 134217728, maximum_capacity_bytes: 268435456, maximum_release_bytes: 536870912, maximum_depth: 4096 }
}
fn caller(operation: semio_framework_job::OperationId) -> OriginalJobFixtureCaller {
    OriginalJobFixtureCaller::admit(operation, Generation(1), grant(), || Some(1000), 1500, 100000000)
}
fn edit(id: &str, clock: i64) -> HistoryEdit {
    HistoryEdit { id: id.into(), line: None, actor: Some("actor".into()), started_at: "2024-01-15T10:30:00Z".into(), finished_at: None, verb: None,
        ops: vec![OpPayload { text: Some(format!("set {id}")), binary: None }].into(), inverse: Default::default(),
        meta: Some(vec![HistoryOpMeta { op_id: Some(id.into()), hlt: Some((1, clock, 0)), ..Default::default() }].into()), lane: None }
}
fn transition(transition: HistoryTransition, clock: u64) -> HistoryTransitionRecord {
    HistoryTransitionRecord::from_envelope(&history_transition_envelope(&transition, &ArtifactId("doc".into()), &ActorId("actor".into()), Vec::new(), HybridLogicalTimestamp { actor: 1, physical_ms: clock, logical: 0 }))
}
fn history(ids: &[(&str, i64)], transitions: Vec<HistoryTransitionRecord>) -> Arc<HistoryLog> {
    Arc::new(HistoryLog { doc_id: "doc".into(), schema: "schema".into(), edits: ids.iter().map(|(id, clock)| edit(id, *clock)).collect(), transitions, composition: None, conflicts: Vec::new(), viewer_line: None, viewer_checkpoint: None })
}
fn revert() -> HistoryTransitionRecord { transition(HistoryTransition::Revert { mutation_ids: vec![MutationId("second".into())] }, 300) }
fn reinstate() -> HistoryTransitionRecord { transition(HistoryTransition::Reinstate { mutation_ids: vec![MutationId("second".into())] }, 400) }
fn finish(owner: &mut OriginalDocumentHistoryFold, caller: &mut OriginalJobFixtureCaller, decoder: &mut OriginalJobDecodeOwner) {
    for _ in 0..100000 {
        if owner.terminal_is_empty() { return; }
        caller.retirement_turn_with_decoder(grant(), decoder, |cx| owner.close_on_source(cx)).expect("original paid fold close");
    }
    panic!("original history fold did not retire")
}
fn check(source: Arc<HistoryLog>, expected: &[&str]) {
    assert_eq!(source.fold().expect("reference history fold").applied, expected.iter().map(|id| id.to_string()).collect::<Vec<_>>());
    let mut caller = caller(allocate_operation_id());
    let mut decoder = caller.receipted_decoder(grant());
    let mut owner = OriginalDocumentHistoryFold::default();
    let mut ready = false;
    for _ in 0..100000 {
        ready = caller.turn_with_decoder(grant(), &mut decoder, |cx| owner.advance(&source, cx)).expect("paid history fold");
        if ready { break; }
    }
    assert!(ready, "paid history fold did not settle");
    caller.turn(grant(), |cx| {
        assert!(!owner.rejected(cx)?);
        assert_eq!(owner.applied(cx)?.expect("applied frontier"), expected.iter().map(|id| id.to_string()).collect::<Vec<_>>());
        Ok(())
    }).unwrap();
    let mut recipient = semio_framework_dsl_record::receiving::OwnedSlot::<Vec<String>>::default();
    let mut transferred = false;
    for _ in 0..1000 {
        transferred = caller.turn(grant(), |cx| owner.take_applied(cx, &mut recipient.value)).unwrap();
        if transferred { break; }
    }
    assert!(transferred);
    assert_eq!(recipient.value.as_ref().unwrap(), &expected.iter().map(|id| id.to_string()).collect::<Vec<_>>());
    caller.turn(grant(), |cx| { assert!(owner.applied(cx)?.is_none()); Ok(()) }).unwrap();
    let mut second = None;
    assert!(caller.turn(grant(), |cx| owner.take_applied(cx, &mut second)).is_err());
    assert!(second.is_none());
    finish(&mut owner, &mut caller, &mut decoder);
    for _ in 0..100000 {
        if recipient.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| {
            let demand=recipient.close_demands(cx.retained_grant().maximum_copy_bytes)?;
            close_original_effect_step(cx, demand, |effect| recipient.close_step(effect).map(RetainedCloneStep::Progress))?;
            Ok(())
        }).unwrap();
    }
    assert!(recipient.terminal_is_empty());
    caller.close_decoder(&mut decoder, grant());
    caller.fund_closure(65536, 0); caller.retire(grant());
}

#[test]
fn actual_caller_observes_undo_redo_and_branch_applied_ids() {
    check(history(&[], vec![]), &[]);
    check(history(&[("first", 100)], vec![]), &["first"]);
    check(history(&[("first", 100), ("second", 200)], vec![]), &["first", "second"]);
    check(history(&[("first", 100), ("second", 200)], vec![revert()]), &["first"]);
    check(history(&[("first", 100), ("second", 200)], vec![revert(), reinstate()]), &["first", "second"]);
    check(history(&[("first", 100), ("second", 200), ("branch", 500)], vec![revert()]), &["first", "branch"]);
}

#[test]
fn foreign_source_cannot_drive_or_read_and_original_cancellation_closes() {
    let source = history(&[("first", 100), ("second", 200)], vec![revert()]);
    let operation = allocate_operation_id();
    let mut original = caller(operation);
    let mut decoder = original.receipted_decoder(grant());
    let mut owner = OriginalDocumentHistoryFold::default();
    original.turn_with_decoder(grant(), &mut decoder, |cx| owner.advance(&source, cx)).expect("original fold admission");
    let different = history(&[("other", 100)], vec![]);
    assert!(original.turn_with_decoder(grant(), &mut decoder, |cx| owner.advance(&different, cx)).is_err());
    let mut foreign = caller(operation);
    let mut foreign_decoder = foreign.receipted_decoder(grant());
    assert!(foreign.turn_with_decoder(grant(), &mut foreign_decoder, |cx| owner.advance(&source, cx)).is_err());
    assert!(foreign.turn_with_decoder(grant(), &mut foreign_decoder, |cx| owner.applied(cx).map(|_| ())).is_err());
    assert!(foreign.retirement_turn_with_decoder(grant(), &mut foreign_decoder, |cx| owner.close_on_source(cx)).is_err());
    foreign.close_decoder(&mut foreign_decoder, grant());
    foreign.fund_closure(65536, 0); foreign.retire(grant());
    original.cancel().cancel_now();
    finish(&mut owner, &mut original, &mut decoder);
    original.close_decoder(&mut decoder, grant());
    original.fund_closure(65536, 0); original.retire(grant());
}
