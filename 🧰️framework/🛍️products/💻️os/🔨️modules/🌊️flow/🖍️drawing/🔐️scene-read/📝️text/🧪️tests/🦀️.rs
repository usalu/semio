use super::*;
use semio_framework_value::{RetainedWorkPoll, retirement::RetireOwned};
use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};

#[test]
fn text_store_retains_original_content_and_scene_metadata() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let text = &fixture["text"];
    let content = text["content"].as_str().unwrap().to_owned();
    let source_pointer = content.as_ptr();
    let node = StoredNode {
        kind: DrawingKind::Text,
        node: DrawingNode::Text { x: 10.0, y: 20.0, content, size: 14.0, family: DrawingFontFamily::NotoEmoji },
        transform: Affine2D([1.0, 2.0, 3.0, 4.0, 5.0, 6.0]),
        fill: None, stroke: None, clip: None, opacity: 1.0, fill_rule: None, miter_limit: None,
    };
    let mut store = DrawingStore::new();
    let handle = store.derive_node(node).unwrap();
    let source = store.packs.get(handle.as_str()).unwrap().text.as_ref().unwrap();
    let DrawingNode::Text { family, x, y, size, .. } = &source.node.node else { panic!("expected text") };
    assert_eq!(source.content.as_ptr(), source_pointer);
    assert_eq!(source.content.as_str(), text["content"].as_str().unwrap());
    assert_eq!(family.as_str(), text["family"].as_str().unwrap());
    assert_eq!((*x, *y, *size), (10.0, 20.0, 14.0));
    assert_eq!(source.node.transform.0, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
}

#[test]
fn text_read_hands_back_original_lease_and_rejects_stale_store() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut store = DrawingStore::new();
    let handle = store.derive_node(StoredNode { kind: DrawingKind::Text, node: DrawingNode::Text { x: 10.0, y: 20.0, content: fixture["text"]["content"].as_str().unwrap().into(), size: 14.0, family: DrawingFontFamily::NotoEmoji }, transform: Affine2D([1.0, 2.0, 3.0, 4.0, 5.0, 6.0]), fill: None, stroke: None, clip: None, opacity: 1.0, fill_rule: None, miter_limit: None }).unwrap();
    let key: [u8; 64] = handle.as_str().as_bytes().try_into().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 256 };
    let mut bank = EffectBank::new(Wallet::new(RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 16 * 65536, ..grant }, 1_000_000));
    let mut reader = None;
    let ((turn, actual), heap) = observe(|| bank.run(grant, DrawingTextRead::admit_work_demand(), |effect| RetainedWorkPoll::Complete(DrawingTextRead::admit(&key, &mut reader, effect))));
    let RetainedWorkPoll::Complete(turn) = turn else { panic!("text admission pending") };
    let progress = turn.result.unwrap().progress(); assert_eq!(actual.unwrap_or(0), heap.0); assert_eq!(bank.take_admitted(), Some(true)); bank.post(progress, grant, heap);
    let mut reader = reader.unwrap();
    for _ in 0..10000 {
        let (_, work) = reader.next_demand(&store, grant.maximum_copy_bytes).unwrap();
        let ((turn, actual), heap) = observe(|| bank.run(grant, work, |effect| RetainedWorkPoll::Complete(reader.step(&store, effect))));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("text read pending") };
        let step = turn.result.unwrap(); assert_eq!(actual.unwrap_or(0), heap.0); assert_eq!(bank.take_admitted(), Some(true)); bank.post(step.progress, grant, heap);
        if step.state == DrawingReadState::Ready { break; }
    }
    let mut source = None;
    let ((turn, actual), heap) = observe(|| bank.run(grant, 25, |effect| RetainedWorkPoll::Complete(reader.take_source(&store, &mut source, effect))));
    let RetainedWorkPoll::Complete(turn) = turn else { panic!("text handback pending") };
    let progress = turn.result.unwrap().unwrap(); assert_eq!(actual.unwrap_or(0), heap.0); assert_eq!(bank.take_admitted(), Some(true)); bank.post(progress, grant, heap);
    let source = source.unwrap();
    assert_eq!(std::sync::Arc::strong_count(&store.packs.get(handle.as_str()).unwrap().text.as_ref().unwrap().content), 2);
    assert_eq!(source.content.get().unwrap(), fixture["text"]["content"].as_str().unwrap());
    assert_eq!(source.view.family, DrawingFontFamily::NotoEmoji);
    assert_eq!(source.view.transform, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert!(source.retirement_cold_release().is_ok());

    let mut stale = None;
    let ((turn, _), heap) = observe(|| bank.run(grant, DrawingTextRead::admit_work_demand(), |effect| RetainedWorkPoll::Complete(DrawingTextRead::admit(&key, &mut stale, effect))));
    let RetainedWorkPoll::Complete(turn) = turn else { panic!("stale admission pending") }; assert_eq!(bank.take_admitted(), Some(true)); bank.post(turn.result.unwrap().progress(), grant, heap);
    let mut stale = stale.unwrap();
    let (_, work) = stale.next_demand(&store, grant.maximum_copy_bytes).unwrap();
    let ((turn, _), heap) = observe(|| bank.run(grant, work, |effect| RetainedWorkPoll::Complete(stale.step(&store, effect))));
    let RetainedWorkPoll::Complete(turn) = turn else { panic!("stale binding pending") }; assert_eq!(bank.take_admitted(), Some(true)); bank.post(turn.result.unwrap().progress, grant, heap);
    let other = DrawingStore::new();
    let mut refused = None;
    assert!(text_pump(DrawingTextRead::take_demand(), DrawingTextRead::take_work_demand(), |effect| stale.take_source(&other, &mut refused, effect)).unwrap().result.is_err());
    store.circle(1.0, 2.0, 3.0).unwrap();
    assert!(text_pump(DrawingTextRead::take_demand(), DrawingTextRead::take_work_demand(), |effect| stale.take_source(&store, &mut refused, effect)).unwrap().result.is_err());
    assert!(refused.is_none());
    drop(stale);
    assert_eq!(std::sync::Arc::strong_count(&store.packs.get(handle.as_str()).unwrap().text.as_ref().unwrap().content), 1);
}

fn text_grant(d: RetirementDemand) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth } }
fn text_pump<R>(d: RetirementDemand, work: u64, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> Option<R> {
    semio_framework_job::OriginalRetirementPump::new().turn(work, u64::MAX, || Some(0), text_grant(d)).unwrap().with_effect(f).unwrap().map(|(value, _)| value)
}
fn close_text_transfer(transfer: &mut DrawingTextTransfer) {
    transfer.begin_close();
    for _ in 0..100000 {
        if transfer.terminal_is_empty() { return; }
        let d = transfer.next_close_demand(5).unwrap();
        let work = transfer.next_close_work_demand(5).unwrap();
        if let Some(RetainedWorkPoll::Complete(turn)) = text_pump(d, work, |effect| transfer.close_step(5, effect)) { turn.result.unwrap(); }
    }
    panic!("text transfer did not close");
}
#[test]
fn text_transfer_pages_unicode_and_cancels_with_paid_close() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let expected = fixture["text"]["content"].as_str().unwrap();
    for cancel_after in [None, Some(0), Some(4), Some(12)] {
        let retained = std::sync::Arc::new(expected.to_owned());
        let mut source = Some(DrawingTextSource { content: semio_framework_value::retirement::arc_custody::ArcLease::new(retained.clone()), view: TextSceneView { x: 10.0, y: 20.0, size: 14.0, family: DrawingFontFamily::NotoEmoji, transform: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0], opacity: 1.0, fill: None, stroke: None }, handle: [b'a'; 64], owner: 9, epoch: 17 });
        let mut transfer = None;
        let turn = text_pump(DrawingTextTransfer::admit_demand(), 1, |effect| DrawingTextTransfer::admit(&mut source, &mut transfer, effect)).unwrap();
        turn.result.unwrap();
        let mut transfer = transfer.unwrap();
        for step in 0..100000 {
            if cancel_after == Some(step) || transfer.output_ready() { break; }
            let (d, _) = transfer.next_demand(5, u64::MAX).unwrap();
            if let Some(result) = text_pump(d, u64::MAX, |effect| transfer.step(5, effect)) { result.unwrap(); }
        }
        if cancel_after.is_none() {
            assert!(transfer.output_ready());
            let mut output = None;
            let (d, work) = transfer.next_demand(5, u64::MAX).unwrap();
            text_pump(d, work, |effect| transfer.take(&mut output, effect)).unwrap().result.unwrap();
            let output = output.unwrap();
            assert_eq!(output.content, expected);
            assert_eq!((output.owner, output.epoch, output.handle), (9, 17, [b'a'; 64]));
            assert_eq!(output.view.transform, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
            let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::new(output).unwrap_or_else(|_| panic!("output retirement unsupported"));
            for _ in 0..100000 {
                if retirement.terminal_is_empty() { break; }
                let d = retirement.selected_demand(5).unwrap();
                let work = retirement.next_computational_work(5).unwrap();
                if let Some(RetainedWorkPoll::Complete(turn)) = text_pump(d, work, |effect| retirement.step(5, effect)) { turn.result.unwrap(); }
            }
            assert!(retirement.terminal_is_empty());
        }
        close_text_transfer(&mut transfer);
        assert_eq!(std::sync::Arc::strong_count(&retained), 1);
    }
}

#[test]
fn decimal_text_identity_preserves_all_unsigned_bits() {
    for (number, expected) in [(0, "0"), (9, "9"), (10, "10"), (u64::MAX, "18446744073709551615")] {
        let mut output = None;
        let demand = DrawingTextDecimal::demand();
        let underfunded = text_pump(demand, DrawingTextDecimal::work_demand() - 1, |effect| DrawingTextDecimal::write(number, &mut output, effect)).unwrap();
        assert!(underfunded.result.unwrap().is_none());
        assert!(output.is_none());
        let turn = text_pump(demand, DrawingTextDecimal::work_demand(), |effect| DrawingTextDecimal::write(number, &mut output, effect)).unwrap();
        assert!(turn.result.unwrap().is_some());
        assert_eq!(output.unwrap().as_str(), expected);
    }
}
