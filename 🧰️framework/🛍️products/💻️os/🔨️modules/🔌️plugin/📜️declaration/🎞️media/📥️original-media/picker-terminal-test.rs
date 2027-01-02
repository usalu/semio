//! 🧪️ Keeps the settled picker route on the original Source across retries.
use super::*;
use super::super::ORIGINAL_MEDIA_COMMAND_KIND;
use semio_framework::kernel::{CommandPageCursor, FixedCommandPage};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }

#[test]
fn terminal_commit_and_refusal_replay_the_same_original_route() {
    let law: serde_json::Value = serde_json::from_str(include_str!("picker-terminal-replay.json")).unwrap();
    let op = law["operation"].as_u64().unwrap();
    let revision = [law["revisionByte"].as_u64().unwrap() as u8; 32];
    for case in law["cases"].as_array().unwrap() {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(op), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 24);
        caller.retain_dispatch().unwrap();
        let base = [2; 32];
        let loan = OriginalMediaLoan { operation_id: op, generation: 1, instance_id: 4, document_id: "document", base_revision: &base };
        let transport = Transport { owner: 4, seq: 1, kind: ORIGINAL_MEDIA_COMMAND_KIND, extent: 1 };
        let mut picker = RawPicker::<u8, 8192>::empty();
        assert!(caller.turn(grant(), |cx| picker.issue(loan, 0, transport.kind, 8192, cx)).unwrap());
        let begin = Control::Begin { name: "file.bin", media_type: "application/octet-stream" };
        assert_eq!(caller.turn(grant(), |cx| Ok(picker.control(loan, loan, transport, begin, cx)?.result)).unwrap(), ResultCode::Accepted);
        let cursor = CommandPageCursor { owner: 4, generation: 1, instance: 4, seq: 1, kind: transport.kind, command_index: 0, command_count: 1, item_count: 1, metadata: 1, page_index: 0, page_count: 1 };
        let mut page = Some((cursor, FixedCommandPage::try_copy_from(&[7]).unwrap()));
        assert_eq!(caller.turn(grant(), |cx| Ok(picker.page(loan, &mut page, cx)?.unwrap().result)).unwrap(), ResultCode::Pending);
        for _ in 0..10000 {
            if caller.turn(grant(), |cx| Ok(picker.poll(loan, false, cx)?.map(|ack| ack.result))).unwrap() == Some(ResultCode::Accepted) { break; }
        }
        assert_eq!(caller.turn(grant(), |cx| Ok(picker.control(loan, loan, transport, Control::Complete { preview: false }, cx)?.result)).unwrap(), ResultCode::Pending);
        let mut receipt = caller.turn(grant(), |cx| picker.reserve_format_receipt(cx)).unwrap();
        let replacement = case["replacement"].as_bool().unwrap().then(|| PickerPublishedReplacement::new(law["incarnation"].as_u64().unwrap(), law["representationId"].as_str().unwrap()).unwrap());
        let commit = PickerPublishedCommit { operation: op + 1, generation: law["generation"].as_u64().unwrap(), revision, replacement };
        let published = case["commit"].as_bool().unwrap();
        let mut foreign = OriginalJobFixtureCaller::admit(OperationId(op + 2), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 24);
        foreign.retain_dispatch().unwrap();
        if published {
            assert!(foreign.turn(grant(), |cx| picker.publish_committed_receipt(&mut receipt, commit, cx)).is_err());
            assert!(receipt.is_some());
        }
        assert!(caller.turn(grant(), |cx| if published { picker.publish_committed_receipt(&mut receipt, commit, cx) } else { picker.publish_format_receipt(receipt.take().unwrap(), FormatResult::Refused, cx) }).unwrap());
        assert!(receipt.is_none());
        if published {
            let replacement = PickerPublishedCommit { operation: commit.operation + 1, ..commit };
            assert!(!caller.turn(grant(), |cx| picker.publish_committed_receipt(&mut receipt, replacement, cx)).unwrap());
        }
        let mut terminal = None;
        for _ in 0..10000 {
            terminal = caller.turn(grant(), |cx| Ok(picker.poll(loan, true, cx)?.map(|ack| (ack.result, ack.commit.copied())))).unwrap();
            if terminal.is_some() { break; }
        }
        let expected = if published { ResultCode::Accepted } else { ResultCode::Refused };
        assert_eq!(terminal, Some((expected, published.then_some(commit))));
        if let Some(replacement) = terminal.and_then(|(_, commit)| commit).and_then(|commit| commit.replacement) {
            assert_eq!(replacement.id(), law["representationId"].as_str().unwrap());
            assert_eq!(replacement.incarnation(), law["incarnation"].as_u64().unwrap());
        }
        let moved = [3; 32];
        let stale = OriginalMediaLoan { base_revision: &moved, ..loan };
        for _ in 0..2 {
            let replay = caller.turn(grant(), |cx| Ok({ let ack = picker.control(loan, stale, transport, Control::Complete { preview: false }, cx)?; (ack.result, ack.commit.copied()) })).unwrap();
            assert_eq!(replay, (expected, published.then_some(commit)));
        }
        let wrong_transport = Transport { seq: 2, ..transport };
        let wrong = caller.turn(grant(), |cx| Ok({ let ack = picker.control(loan, loan, wrong_transport, Control::Complete { preview: false }, cx)?; (ack.result, ack.commit.copied()) })).unwrap();
        assert!(matches!(wrong.0, ResultCode::Stale | ResultCode::Refused));
        assert!(wrong.1.is_none());
        assert!(foreign.turn(grant(), |cx| picker.control(loan, loan, transport, Control::Complete { preview: false }, cx).map(|_| ())).is_err());
        for _ in 0..10000 { if caller.turn(grant(), |cx| picker.close(cx)).unwrap() { break; } }
        assert!(picker.terminal_is_empty());
        drop(picker); caller.retire(grant()); foreign.retire(grant());
    }
}

#[test]
fn fixed_replacement_refuses_empty_non_ascii_and_over_bound_ids() {
    assert!(PickerPublishedReplacement::new(1, "").is_none());
    assert!(PickerPublishedReplacement::new(1, &"x".repeat(65)).is_none());
    assert!(PickerPublishedReplacement::new(1, "é").is_none());
    assert_eq!(PickerPublishedReplacement::new(7, &"x".repeat(64)).unwrap().id().len(), 64);
}

#[test]
fn receipt_reserves_the_complete_fixed_commit_slot() {
    let progress = RawPicker::<u8, 8192>::format_receipt_progress();
    assert!(progress.copied_bytes >= std::mem::size_of::<Option<PickerPublishedCommit>>() + std::mem::size_of::<FormatReceipt>());
    assert!(std::mem::size_of::<PickerPublishedCommit>() >= 32 + 64 + 3 * std::mem::size_of::<u64>());
}
