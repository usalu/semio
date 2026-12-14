//! 🧪️ Retained clipboard traversal and cancellation laws.
use super::*;

#[test]
fn copy_traversal_emits_original_rows_in_packet_order() {
    use semio_framework_job::{allocate_operation_id, root_cancel_token, Generation, StepBudget, StepContext};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    fn now() -> Option<u64> { Some(0) }
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let selected = [0usize, 1, 2];
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 256, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let operation = allocate_operation_id(); let mut sequence = 0;
    let mut refs = ClipboardReferences::new();
    for _ in 0..10000 {
        let mut progress = RetainedCloneProgress::default(); let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
        let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
        if refs.step(&document, &document.pages[0], &selected, &mut cx).unwrap() { break; }
    }
    assert!(refs.complete);
    let mut traversal = CopyTraversal::default(); let mut rows = Vec::new(); let mut punctuation = Vec::new(); let mut done = false;
    for _ in 0..10000 {
        let mut progress = RetainedCloneProgress::default(); let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
        let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
        match traversal.step(&document, &document.pages[0], &selected, &refs, &mut cx).unwrap() {
            Some(CopyItem::Row(row)) => rows.push(row), Some(CopyItem::Bytes(delimiter)) => punctuation.extend_from_slice(delimiter.bytes()), Some(CopyItem::Complete) => { done = true; break; }, None => {},
        }
    }
    assert!(done);
    assert_eq!(rows, [RowAddress::Frame(0), RowAddress::Frame(1), RowAddress::Frame(2), RowAddress::Story(0), RowAddress::Link(0)]);
    assert!(std::str::from_utf8(&punctuation).unwrap().starts_with("{\"schema\":\"layout.clipboard.v1\",\"frames\":["));
}

#[test]
fn borrowed_copy_packet_cancellation_retires_partial_row_and_buffer() {
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step, receive_original_retained_work};
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, retained_clone::RetainedCloneSource};
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
    let stock = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.stories[0].content = "a💠λ".repeat(4096);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(716), Generation(1), stock, default_now_us, u64::MAX, u64::MAX);
    let mut admission = RetainedCloneSource::<LayoutSnapshot>::admission_owned(document, ()); let mut source = None;
    for _ in 0..128 {
        if admission.terminal_is_empty() { break; }
        caller.turn(grant, |cx| {
            let granted = cx.retained_grant();
            if let Some((turn, work)) = cx.with_original_effect(granted, |_, effect| match admission.phase() { "projectionStart" => admission.project_owned(effect), "ready" => admission.take_output(&mut source, effect), _ => admission.advance(effect) })? { receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?; }
            Ok(())
        }).unwrap();
    }
    assert!(admission.terminal_is_empty()); let mut source = source.unwrap();
    let selected = [0usize]; let mut references = ClipboardReferences::new();
    for _ in 0..10000 {
        let borrowed = source.try_borrow().unwrap();
        if caller.turn(grant, |cx| references.step(borrowed.get(), &borrowed.get().pages[0], &selected, cx).map_err(Into::into)).unwrap() { break; }
    }
    assert!(references.complete);
    let mut packet = CopyPacket::default(); let mut interrupted = false;
    for _ in 0..100000 {
        let borrowed = source.try_borrow().unwrap();
        assert!(caller.turn(grant, |cx| packet.step(borrowed, 0, &selected, &references, cx)).unwrap().is_none());
        if !packet.row.is_empty() && packet.state.as_ref().is_some_and(|state| state.scratch_len > 0) { interrupted = true; break; }
    }
    assert!(interrupted); packet.begin_close(); caller.cancel().cancel_now();
    for _ in 0..100000 { if packet.terminal_is_empty() { break; } caller.retirement_turn(grant, |cx| packet.close_step(cx)).unwrap(); }
    assert!(packet.terminal_is_empty());
    for _ in 0..100000 {
        if source.terminal_is_empty() { break; }
        caller.retirement_turn(grant, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, source.next_close_demand(body)?, |effect| source.close_step(body, effect))?; Ok(()) }).unwrap();
    }
    assert!(source.terminal_is_empty()); caller.retire(stock);
}
