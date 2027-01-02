use super::*;

#[test]
fn intrinsic_bytes_survive_action_publication_and_refuse_exhausted_credits() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🌱️value/🧬️bytes/🧪️tests/🧬️base64/🧫️fixtures/🔣️.json")).unwrap();
    let mut queue = BoundedActionQueue::default();
    for row in fixture["cases"].as_array().unwrap() {
        let bytes: Vec<u8> = serde_json::from_value(row["octets"].clone()).unwrap();
        let expected = DslValue::Object(vec![("octets".into(), DslValue::Bytes(bytes.clone()))]);
        let mut reservation = queue.reserve("c", "a", bytes.len() + 8).unwrap();
        reservation.builder().value(None, &expected).unwrap();
        reservation.publish().unwrap();
        assert_eq!(queue.pop_front().unwrap().into_descriptor().unwrap().args, Some(expected));
    }
    let mut reservation = queue.reserve("c", "a", 4).unwrap();
    assert_eq!(reservation.builder().value(None, &DslValue::Bytes(vec![0, 255, 1])), Err(BoundedActionFault::ByteCredits));
    assert_eq!(reservation.publish(), Err(BoundedActionFault::ByteCredits));
    assert!(queue.is_empty());
}

#[test]
fn retained_string_action_pages_a_large_utf8_value_and_publishes_once() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📦️retained-string-action/🔣️.json")).unwrap();
    let bytes = fixture["largeDraftBytes"].as_u64().unwrap() as usize;
    let source = format!("{}🚀", "a".repeat(bytes - "🚀".len()));
    let descriptor =
        ActionDescriptor { controller_id: fixture["controllerId"].as_str().unwrap().into(), action: fixture["action"].as_str().unwrap().into(), args: Some(DslValue::Object(vec![("path".into(), DslValue::String("/description".into()))])) };
    let mut retained = RetainedStringAction::new(descriptor, "value".into(), source.len()).unwrap();
    let mut steps = 0usize;
    while retained.copied_bytes() < source.len() {
        let start = retained.copied_bytes();
        let mut end = start.saturating_add(RETAINED_ACTION_STRING_PAGE_BYTES).min(source.len());
        while !source.is_char_boundary(end) {
            end -= 1;
        }
        retained.push_page(&source[start..end]).unwrap();
        steps += 1;
    }
    assert_eq!(steps, fixture["expectedSteps"].as_u64().unwrap() as usize);
    let queued = retained.finish(None).unwrap();
    assert_eq!(queued.descriptor.args.as_ref().and_then(|args| args.get("value")).and_then(DslValue::as_str), Some(source.as_str()));
    let oracle = serde_json::to_value(&queued.descriptor).unwrap();
    assert_eq!(oracle["args"]["value"].as_str(), Some(source.as_str()));
}

#[test]
fn retained_string_action_refusal_and_cancel_keep_the_source_owner() {
    let source = "draft".repeat(16_384);
    assert_eq!(RetainedStringAction::new(ActionDescriptor { controller_id: "c".into(), action: "a".into(), args: None }, "value".into(), RETAINED_ACTION_STRING_BYTE_CAPACITY + 1).err(), Some(BoundedActionFault::ByteCredits));
    let mut retained = RetainedStringAction::new(ActionDescriptor { controller_id: "c".into(), action: "a".into(), args: None }, "value".into(), source.len()).unwrap();
    retained.push_page(&source[..RETAINED_ACTION_STRING_PAGE_BYTES]).unwrap();
    drop(retained);
    assert_eq!(source.len(), 81_920);
    assert!(source.starts_with("draft"));
}

#[test]
fn correlated_receipts_survive_identical_payloads_without_entering_the_domain_descriptor() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧾️correlated-action-receipts/🔣️.json")).unwrap();
    let rows = fixture["receipts"].as_array().unwrap();
    let mut queue = BoundedActionQueue::default();
    let mut batch = queue.reserve_batch(rows.len(), rows.len() * 256).unwrap();
    for row in rows {
        batch
            .action(fixture["controller"].as_str().unwrap(), row["action"].as_str().unwrap(), 256, |builder| {
                builder.set_receipt(ActionQueueReceipt { source: ActionQueueReceiptSource::CanvasTextEditor, token: std::num::NonZeroU64::new(row["token"].as_u64().unwrap()).unwrap(), member: row["member"].as_u64().unwrap() as u8, abort_correlation_on_error: row["abort"].as_bool().unwrap() })?;
                builder.begin_object(None)?;
                builder.string(Some("surfaceId"), fixture["surface"].as_str().unwrap())?;
                builder.string(Some("text"), fixture["text"].as_str().unwrap())?;
                builder.end_container()
            })
            .unwrap();
    }
    batch.publish().unwrap();
    let mut descriptors = Vec::new();
    for row in rows {
        let bounded = queue.pop_front().unwrap();
        let receipt = bounded.receipt().unwrap();
        let envelope = bounded.into_envelope().unwrap();
        assert_eq!(envelope.receipt, Some(receipt));
        assert_eq!(receipt.token.get(), row["token"].as_u64().unwrap());
        assert_eq!(receipt.member, row["member"].as_u64().unwrap() as u8);
        let wire = serde_json::to_value(envelope.descriptor).unwrap();
        assert!(wire.get("receipt").is_none());
        assert!(wire.get("token").is_none());
        descriptors.push(wire);
    }
    assert_eq!(descriptors[0], descriptors[2]);
    assert_eq!(descriptors[1], descriptors[3]);
    assert!(queue.is_empty());
}

#[test]
fn a_duplicate_receipt_refuses_publication_without_leaving_a_queued_owner() {
    let mut queue = BoundedActionQueue::default();
    let mut reservation = queue.reserve("writer", "edit", 128).unwrap();
    let receipt = ActionQueueReceipt { source: ActionQueueReceiptSource::CanvasTextEditor, token: std::num::NonZeroU64::new(1).unwrap(), member: 0, abort_correlation_on_error: true };
    reservation.builder().set_receipt(receipt).unwrap();
    assert_eq!(reservation.builder().set_receipt(receipt), Err(BoundedActionFault::Structure));
    assert_eq!(reservation.publish(), Err(BoundedActionFault::Structure));
    assert!(queue.is_empty());
}

fn publish(queue: &mut BoundedActionQueue, index: usize) {
    let mut reservation = queue.reserve("controller", "dispatch", 128).expect("reservation");
    let builder = reservation.builder();
    builder.begin_object(None).expect("root");
    builder.number(Some("index"), index as f64).expect("number");
    builder.string(Some("value"), "owned").expect("string");
    builder.end_container().expect("root end");
    reservation.publish().expect("publication");
}

#[test]
fn reservation_rejects_max_plus_one_before_allocating_action_storage() {
    let mut queue = BoundedActionQueue::default();
    assert!(matches!(queue.reserve("controller", "dispatch", ACTION_ITEM_BYTE_CAPACITY + 1), Err(BoundedActionFault::ByteCredits)));
    assert!(matches!(queue.reserve(&"x".repeat(ACTION_STRING_BYTE_CAPACITY + 1), "dispatch", ACTION_ITEM_BYTE_CAPACITY), Err(BoundedActionFault::StringCredits)));
    assert!(queue.is_empty());
}

#[test]
fn hostile_depth_poison_has_only_flat_inline_storage_to_release() {
    let mut queue = BoundedActionQueue::default();
    let mut reservation = queue.reserve("controller", "dispatch", ACTION_ITEM_BYTE_CAPACITY).expect("reservation");
    for _ in 0..ACTION_DEPTH_CAPACITY {
        reservation.builder().begin_array(None).expect("admitted depth");
    }
    assert_eq!(reservation.builder().begin_array(None), Err(BoundedActionFault::DepthCredits));
    assert_eq!(reservation.publish(), Err(BoundedActionFault::DepthCredits));
    assert!(queue.is_empty());
}

#[test]
fn joined_string_writes_directly_into_the_pre_admitted_flat_slab() {
    let mut queue = BoundedActionQueue::default();
    let credits = checked_action_string_bytes(&["controller", "dispatch", "id", "surface", "/", "object"]).unwrap();
    let mut reservation = queue.reserve("controller", "dispatch", credits).expect("reservation");
    reservation.builder().begin_object(None).unwrap();
    reservation.builder().string_joined(Some("id"), &["surface", "/", "object"]).unwrap();
    reservation.builder().end_container().unwrap();
    reservation.publish().unwrap();
    let descriptor = queue.pop_front().unwrap().into_descriptor().unwrap();
    assert_eq!(descriptor.args.as_ref().and_then(|args| args.get("id")).and_then(DslValue::as_str), Some("surface/object"));

    let mut oversized = queue.reserve("controller", "dispatch", ACTION_ITEM_BYTE_CAPACITY).unwrap();
    assert_eq!(oversized.builder().string_joined(None, &[&"x".repeat(ACTION_STRING_BYTE_CAPACITY), "x"]), Err(BoundedActionFault::StringCredits));
    assert_eq!(oversized.publish(), Err(BoundedActionFault::StringCredits));
}

#[test]
fn full_queue_fails_before_builder_and_retry_preserves_fifo() {
    let mut queue = BoundedActionQueue::default();
    for index in 0..ACTION_QUEUE_ITEM_CAPACITY {
        publish(&mut queue, index);
    }
    assert!(matches!(queue.reserve("controller", "retry", 128), Err(BoundedActionFault::ItemCredits)));
    let first = queue.pop_front().expect("first").into_descriptor().expect("descriptor");
    assert_eq!(first.args.as_ref().and_then(|args| args.get("index")).and_then(DslValue::as_f64), Some(0.0));
    publish(&mut queue, ACTION_QUEUE_ITEM_CAPACITY);
    let mut last = None;
    while let Some(action) = queue.pop_front() {
        last = Some(action.into_descriptor().expect("descriptor"));
    }
    assert_eq!(last.and_then(|action| action.args).as_ref().and_then(|args| args.get("index")).and_then(DslValue::as_f64), Some(ACTION_QUEUE_ITEM_CAPACITY as f64));
    assert_eq!(queue.bytes(), 0);
}

#[test]
fn token_addressed_removal_preserves_peer_order_and_exact_byte_ownership() {
    let mut queue = BoundedActionQueue::default();
    publish(&mut queue, 0);
    publish(&mut queue, 1);
    publish(&mut queue, 2);
    let before = queue.bytes();
    let removed = queue.remove_at(1).expect("the middle token owns one action");
    assert_eq!(queue.bytes(), before - removed.owned_bytes());
    assert_eq!(removed.into_descriptor().unwrap().args.as_ref().and_then(|args| args.get("index")).and_then(DslValue::as_f64), Some(1.0));
    let first = queue.pop_front().unwrap().into_descriptor().unwrap();
    let last = queue.pop_front().unwrap().into_descriptor().unwrap();
    assert_eq!(first.args.as_ref().and_then(|args| args.get("index")).and_then(DslValue::as_f64), Some(0.0));
    assert_eq!(last.args.as_ref().and_then(|args| args.get("index")).and_then(DslValue::as_f64), Some(2.0));
    assert!(queue.is_empty());
    assert_eq!(queue.bytes(), 0);
}

#[test]
fn detached_claim_reserves_exact_aggregate_credits_and_rejects_stale_epoch() {
    let mut queue = BoundedActionQueue::default();
    assert_eq!(queue.claim(ACTION_ITEM_BYTE_CAPACITY + 1), Err(BoundedActionFault::ByteCredits));
    let claim = queue.claim(ACTION_ITEM_BYTE_CAPACITY).expect("exact detached claim");
    assert_eq!(queue.claimed_items(), 1);
    assert_eq!(queue.claimed_bytes(), ACTION_ITEM_BYTE_CAPACITY);
    assert!(queue.reserve("controller", "dispatch", ACTION_QUEUE_BYTE_CAPACITY).is_err());
    queue.release_claim(claim).expect("claim release");
    let replacement = queue.claim(128).expect("reused slot with new epoch");
    assert_eq!(queue.release_claim(claim), Err(BoundedActionFault::Structure));

    let mut reservation = queue.reserve_claimed(replacement, "controller", "dispatch").expect("claimed builder");
    reservation.builder().begin_object(None).unwrap();
    reservation.builder().string(Some("value"), "owned").unwrap();
    reservation.builder().end_container().unwrap();
    reservation.publish().expect("claimed publication");
    assert_eq!(queue.claimed_items(), 0);
    assert_eq!(queue.len(), 1);
    assert_eq!(queue.pop_front().unwrap().into_descriptor().unwrap().action, "dispatch");
    assert!(queue.is_empty());
}

#[test]
fn detached_claim_close_releases_one_fixed_owner_per_grant() {
    let mut queue = BoundedActionQueue::default();
    let _first = queue.claim(128).unwrap();
    let _second = queue.claim(256).unwrap();
    assert!(!queue.close_claim_step());
    assert_eq!(queue.claimed_items(), 1);
    assert!(!queue.close_claim_step());
    assert!(queue.close_claim_step());
    assert!(queue.is_empty());
}

#[test]
fn claimed_draft_builds_incrementally_and_publishes_only_complete_owner() {
    let mut queue = BoundedActionQueue::default();
    let claim = queue.claim(256).expect("draft claim");
    let mut draft = queue.draft_claimed(claim, "controller", "dispatch").expect("detached draft");
    draft.builder().begin_object(None).unwrap();
    draft.builder().begin_array(Some("values")).unwrap();
    draft.builder().number(None, 1.0).unwrap();
    draft.builder().number(None, 2.0).unwrap();
    draft.builder().end_container().unwrap();
    draft.builder().end_container().unwrap();
    let prepared = draft.finish().expect("complete flat owner");
    assert_eq!(queue.len(), 0);
    assert_eq!(queue.bytes(), 0);
    assert!(!queue.is_empty());
    assert_eq!(queue.claimed_items(), 1);
    queue.publish_prepared_claimed(prepared).expect("claimed publication");
    assert_eq!(queue.claimed_items(), 0);
    let action = queue.pop_front().expect("published owner").into_descriptor().expect("descriptor");
    assert!(matches!(action.args.as_ref().and_then(|args| args.get("values")), Some(DslValue::Array(values)) if values.len() == 2));

    let stale = queue.claim(64).expect("stale claim");
    let draft = queue.draft_claimed(stale, "controller", "stale").expect("stale draft");
    queue.release_claim(stale).expect("cancel claim");
    let prepared = draft.finish().expect("shallow stale owner");
    assert_eq!(queue.publish_prepared_claimed(prepared), Err(BoundedActionFault::Structure));
    assert!(queue.is_empty());
}

#[test]
fn detached_claim_batch_reserves_and_publishes_all_pages_atomically_in_fifo_order() {
    let mut queue = BoundedActionQueue::default();
    let claims = queue.claim_batch(&[128, 128, 128]).expect("three exact page claims");
    assert_eq!(claims.len(), 3);
    assert_eq!(queue.claimed_items(), 3);
    let mut batch = PreparedClaimedActionBatch::new(claims);
    for index in 0..3 {
        let claim = batch.claim(index).expect("page claim");
        let mut draft = queue.draft_claimed(claim, "controller", ["first", "second", "third"][index]).expect("page draft");
        draft.builder().begin_object(None).unwrap();
        draft.builder().number(Some("index"), index as f64).unwrap();
        draft.builder().end_container().unwrap();
        batch.push(draft.finish().unwrap()).expect("ordered page");
    }
    assert_eq!(queue.len(), 0);
    assert_eq!(queue.bytes(), 0);
    assert!(!queue.is_empty());
    queue.publish_prepared_claimed_batch(batch).expect("atomic page publication");
    assert_eq!(queue.claimed_items(), 0);
    assert_eq!(queue.front_batch_len(), Ok(Some(3)));
    assert_eq!(queue.pop_front().unwrap().into_descriptor().unwrap().action, "first");
    assert_eq!(queue.front_batch_len(), Ok(Some(2)));
    assert_eq!(queue.pop_front().unwrap().into_descriptor().unwrap().action, "second");
    assert_eq!(queue.pop_front().unwrap().into_descriptor().unwrap().action, "third");
}

#[test]
fn detached_claim_batch_rejects_capacity_plus_one_before_ownership_and_closes_one_claim_at_a_time() {
    let mut queue = BoundedActionQueue::default();
    assert!(matches!(queue.claim_batch(&[1; ACTION_CLAIM_BATCH_CAPACITY + 1]), Err(BoundedActionFault::ItemCredits)));
    assert_eq!(queue.claimed_items(), 0);
    let claims = queue.claim_batch(&[32; ACTION_CLAIM_BATCH_CAPACITY]).expect("max fixed batch");
    let mut batch = PreparedClaimedActionBatch::new(claims);
    let mut turns = 0;
    while let Some(claim) = batch.take_last_claim() {
        queue.release_claim(claim).expect("cursorized batch claim release");
        turns += 1;
    }
    assert_eq!(turns, ACTION_CLAIM_BATCH_CAPACITY);
    assert_eq!(queue.claimed_items(), 0);
    assert!(queue.is_empty());
}

#[test]
fn batch_reservation_is_atomic_and_preserves_order() {
    let mut queue = BoundedActionQueue::default();
    let mut batch = queue.reserve_batch(2, 256).expect("batch");
    batch.action("controller", "first", 128, |_| Ok(())).expect("first");
    batch.action("controller", "second", 128, |_| Ok(())).expect("second");
    batch.publish().expect("publish");
    assert_eq!(queue.front_batch_len(), Ok(Some(2)));
    assert_eq!(queue.pop_front().expect("first").into_descriptor().expect("first descriptor").action, "first");
    assert_eq!(queue.front_batch_len(), Ok(Some(1)));
    assert_eq!(queue.pop_front().expect("second").into_descriptor().expect("second descriptor").action, "second");
}

#[test]
fn batch_countdown_survives_middle_and_terminal_removal_without_joining_neighbours() {
    let mut queue = BoundedActionQueue::default();
    let mut batch = queue.reserve_batch(3, 96).unwrap();
    for action in ["first", "second", "third"] {
        batch.action("controller", action, 32, |_| Ok(())).unwrap();
    }
    batch.publish().unwrap();
    publish(&mut queue, 9);
    assert_eq!(queue.remove_at(1).unwrap().into_descriptor().unwrap().action, "second");
    assert_eq!(queue.front_batch_len(), Ok(Some(2)));
    assert_eq!(queue.pop_back().unwrap().into_descriptor().unwrap().action, "dispatch");
    assert_eq!(queue.front_batch_len(), Ok(Some(2)));
    assert_eq!(queue.pop_back().unwrap().into_descriptor().unwrap().action, "third");
    assert_eq!(queue.front_batch_len(), Ok(Some(1)));
    assert_eq!(queue.pop_front().unwrap().into_descriptor().unwrap().action, "first");
}

#[test]
fn batch_marker_uses_existing_bounded_action_padding() {
    struct BeforeBatchMarker {
        controller_id: TextSpan,
        action: TextSpan,
        nodes: Box<[Option<FlatNode>; ACTION_NODE_CAPACITY]>,
        bytes: Box<[u8; ACTION_ITEM_BYTE_CAPACITY]>,
        node_len: usize,
        byte_len: usize,
        root: Option<u16>,
        receipt: Option<ActionQueueReceipt>,
    }
    assert_eq!(std::mem::size_of::<BoundedAction>(), std::mem::size_of::<BeforeBatchMarker>());
}

#[test]
fn incomplete_or_over_credit_batch_publishes_nothing() {
    let mut queue = BoundedActionQueue::default();
    let mut batch = queue.reserve_batch(2, 128).expect("batch");
    batch.action("controller", "first", 64, |_| Ok(())).expect("first");
    assert_eq!(batch.publish(), Err(BoundedActionFault::ItemCredits));
    assert!(queue.is_empty());
    assert!(matches!(queue.reserve_batch(ACTION_BATCH_ITEM_CAPACITY + 1, 1), Err(BoundedActionFault::ItemCredits)));
}

#[test]
fn semantic_commit_runs_only_after_the_flat_owner_is_complete() {
    let mut queue = BoundedActionQueue::default();
    let mut committed = false;
    let mut reservation = queue.reserve("controller", "dispatch", 32).unwrap();
    reservation.builder().begin_object(None).unwrap();
    assert_eq!(reservation.publish_with(|| committed = true), Err(BoundedActionFault::Structure));
    assert!(!committed);
    assert!(queue.is_empty());

    let mut reservation = queue.reserve("controller", "dispatch", 32).unwrap();
    reservation.builder().begin_object(None).unwrap();
    reservation.builder().end_container().unwrap();
    reservation.publish_with(|| committed = true).unwrap();
    assert!(committed);
    assert_eq!(queue.len(), 1);
}

#[test]
fn rejected_revision_commit_publishes_no_flat_owner() {
    let mut queue = BoundedActionQueue::default();
    let mut batch = queue.reserve_batch(1, 32).unwrap();
    batch.action("controller", "dispatch", 32, |_| Ok(())).unwrap();
    assert_eq!(batch.publish_with_checked(|| false), Err(BoundedActionFault::Structure));
    assert!(queue.is_empty());

    let mut batch = queue.reserve_batch(2, 64).unwrap();
    batch.action("controller", "dispatch", 32, |_| Ok(())).unwrap();
    assert_eq!(batch.publish_partial_with_checked(|| false), Err(BoundedActionFault::Structure));
    assert!(queue.is_empty());
}

#[test]
fn close_releases_one_flat_inline_owner_per_grant() {
    let mut queue = BoundedActionQueue::default();
    publish(&mut queue, 1);
    publish(&mut queue, 2);
    drop(queue.pop_back().expect("one owner"));
    assert_eq!(queue.len(), 1);
    drop(queue.pop_back().expect("one owner"));
    assert!(queue.is_empty());
}

#[test]
fn production_boundary_has_no_forget_or_background_drop_escape() {
    const SOURCE: &str = include_str!("../../🎬️action/🦀️.rs");
    assert!(!SOURCE.contains(concat!("mem::", "forget")));
    assert!(!SOURCE.contains(concat!("thread::", "spawn")));
    assert!(!SOURCE.contains(concat!("impl Clone", " for BoundedAction")));
    assert!(!SOURCE.contains(concat!("#[derive(Clone, Debug)]", "\npub struct BoundedAction")));
}

//#region 🎬️IntentAdmission
// 🎬️ LAW: the wgpu target's semantic controls speak `UiIntent`, not the legacy `ActionDescriptor` —
// carrying the addressing React's own `UiDocumentStore::buildIntent` stamps, and refused by the same
// two rules React's runtime applies before an intent becomes a command: a revision more than one
// behind the surface is STALE, and a `seq` this surface already admitted is a DUPLICATE.
// Parity reference: `🗣️Interpreter/🟦️.tsx`'s `onIntent`, `📃️UiDocumentStore/🟦️.tsx`'s `buildIntent`,
// `🛠️ShellHelpers/🟦️.tsx`'s `uiIntentPayload`/`uiIntentToActionDescriptor`.

fn intent(seq: u64, revision: u64) -> UiIntentCommand {
    UiIntentCommand {
        address: UiIntentAddress { surface: "note.play.navigator".into(), revision, node: 7, node_key: "spacing".into() },
        trigger: ui_contract::Trigger::Change,
        action: ui_contract::ActionId::try_v1("ctrl", "setValue").expect("action id"),
        args: Some(DslValue::Object(vec![("windowId".into(), DslValue::String("w1".into()))])),
        input: Some(DslValue::float(10.5)),
        seq,
    }
}

#[test]
fn a_stale_revision_intent_never_reaches_the_queue() {
    let mut queue = BoundedActionQueue::default();
    assert!(!intent_is_stale(4, 5), "one revision behind is the in-flight case every live gesture is in");
    assert!(intent_is_stale(4, 6), "two behind is geometry the user never saw");
    assert_eq!(queue.admit_intent(&intent(1, 4), 5), UiIntentAdmission::Accepted);
    assert_eq!(queue.admit_intent(&intent(2, 4), 6), UiIntentAdmission::Stale);
    assert_eq!(queue.admitted_seq("note.play.navigator"), 1, "a refused intent must not advance the surface's cursor");
}

#[test]
fn per_surface_seq_orders_and_deduplicates_intents() {
    let mut queue = BoundedActionQueue::default();
    assert_eq!(queue.admit_intent_seq(&intent(1, 1)), UiIntentAdmission::Accepted);
    assert_eq!(queue.admit_intent_seq(&intent(2, 1)), UiIntentAdmission::Accepted);
    assert_eq!(queue.admit_intent_seq(&intent(2, 1)), UiIntentAdmission::Duplicate, "the same seq twice is one gesture delivered twice");
    assert_eq!(queue.admit_intent_seq(&intent(1, 1)), UiIntentAdmission::Duplicate, "an out-of-order arrival is refused, not applied behind a newer one");
    assert_eq!(queue.admit_intent_seq(&intent(3, 1)), UiIntentAdmission::Accepted);

    let mut other = intent(1, 1);
    other.address.surface = "note.play.inspector".into();
    assert_eq!(queue.admit_intent_seq(&other), UiIntentAdmission::Accepted, "seq is monotonic PER SURFACE, never globally");
}

#[test]
fn a_surfaces_sequencer_is_monotonic_and_independent_of_its_neighbours() {
    let mut sequencer = UiIntentSequencer::default();
    assert_eq!(sequencer.next("a"), 1);
    assert_eq!(sequencer.next("a"), 2);
    assert_eq!(sequencer.next("b"), 1);
    assert_eq!(sequencer.next("a"), 3);
    assert_eq!(sequencer.last("a"), 3);
    assert_eq!(sequencer.last("b"), 1);
    assert_eq!(sequencer.last("c"), 0);
}

#[test]
fn an_intents_payload_names_its_scalar_by_trigger_and_merges_over_the_authored_args() {
    let change = intent(1, 1);
    let descriptor = change.descriptor();
    assert_eq!(descriptor.controller_id, "ctrl", "the controller IS the action's authored scope — React's `intent.action.scope`");
    assert_eq!(descriptor.action, "setValue");
    let args = descriptor.args.expect("merged args");
    assert_eq!(args.get("windowId").and_then(DslValue::as_str), Some("w1"), "the authored args survive the merge — replacing them wholesale muted whole panels");
    assert_eq!(args.get("value").and_then(DslValue::as_f64), Some(10.5));

    let mut delta = intent(2, 1);
    delta.trigger = ui_contract::Trigger::Delta;
    delta.input = Some(DslValue::float(-1.0));
    assert_eq!(delta.descriptor().args.and_then(|args| args.get("delta").and_then(DslValue::as_f64)), Some(-1.0), "a relative bump travels under `delta`, not `value`");

    let mut bare = intent(3, 1);
    bare.input = None;
    let bare_args = bare.descriptor().args.expect("a payload-free trigger still carries the authored args");
    assert_eq!(bare_args.get("windowId").and_then(DslValue::as_str), Some("w1"), "a payload-free trigger dispatches the authored args untouched");
}

#[test]
fn a_versioned_action_id_survives_as_its_own_address() {
    let mut versioned = intent(1, 1);
    versioned.action = ui_contract::ActionId::new(ui_contract::UiText::try_from_str("ctrl").unwrap(), ui_contract::UiText::try_from_str("setValue").unwrap(), 2);
    assert_eq!(versioned.descriptor().action, "setValue@2", "version two must never be dispatched as version one — React's `uiIntentToActionDescriptor` spells it the same way");
}
//#endregion 🎬️IntentAdmission

//#region 🆔️ControllerIdentity
// 🆔️ W2k: `descriptor()` used to answer the SESSION controller the reconcile pass stamped, while
// React's `uiIntentToActionDescriptor` answers `intent.action.scope` (`🛠️ShellHelpers/🟦️.tsx:2054`).
// The two agree for every SDK-authored binding (`ActionFactory` mints the scope FROM the controller
// id), and diverged for anything else — a document binding a verb in another app's scope.

#[test]
fn an_intents_controller_is_its_actions_authored_scope_not_the_session() {
    let mut command = intent(1, 1);
    command.action = ui_contract::ActionId::try_v1("other-app", "setValue").expect("action id");
    assert_eq!(command.controller_id(), "other-app");
    assert_eq!(command.descriptor().controller_id, "other-app", "React addresses the scope, so wgpu must too");
}

#[test]
fn a_versioned_verb_still_travels_as_name_at_version() {
    let mut command = intent(1, 1);
    command.action = ui_contract::ActionId::new(command.action.scope.clone(), command.action.name.clone(), 3);
    assert_eq!(command.descriptor().action, "setValue@3");
    assert_eq!(command.descriptor().controller_id, "ctrl");
}
//#endregion 🆔️ControllerIdentity

#[test]
fn ordered_retained_action_blocks_later_rows_until_published_or_cancelled() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📦️ordered-retained-action/🔣️.json")).unwrap();
    let mut queue = BoundedActionQueue::default();
    let before = fixture["before"].as_str().unwrap();
    let after = fixture["after"].as_str().unwrap();
    queue.reserve("c", before, 16).unwrap().publish().unwrap();
    let descriptor = ActionDescriptor { controller_id: fixture["controller"].as_str().unwrap().into(), action: fixture["action"].as_str().unwrap().into(), args: None };
    let source = "x".repeat(fixture["valueBytes"].as_u64().unwrap() as usize);
    let claim = queue.reserve_owned_string(descriptor, fixture["argument"].as_str().unwrap().into(), source.clone()).unwrap();
    queue.reserve("c", after, 16).unwrap().publish().unwrap();
    assert_eq!(queue.pop_front().unwrap().into_descriptor().unwrap().action, before);
    assert_eq!(queue.front_kind(), ActionQueueFront::PendingRetained);
    assert_eq!(queue.front_batch_len(), Err(BoundedActionFault::Structure));
    assert!(queue.pop_front().is_none());
    queue.publish_owned_string(claim).unwrap();
    assert_eq!(queue.front_kind(), ActionQueueFront::Owned);
    let owned = queue.pop_owned_front().unwrap();
    assert_eq!(serde_json::to_value(&owned.descriptor).unwrap()["args"]["selectionJson"], source);
    assert_eq!(queue.pop_front().unwrap().into_descriptor().unwrap().action, after);
    let claim = queue.reserve_owned_string(ActionDescriptor { controller_id: "c".into(), action: "selection".into(), args: None }, "selectionJson".into(), "x".into()).unwrap();
    queue.cancel_owned_string(claim).unwrap();
    assert_eq!(queue.front_kind(), ActionQueueFront::Empty);
    assert!(queue.is_empty());
}

#[test]
fn ordered_retained_claim_refuses_excess_and_preserves_surrounding_batches() {
    let mut queue = BoundedActionQueue::default();
    let descriptor = || ActionDescriptor { controller_id: "c".into(), action: "selection".into(), args: None };
    assert_eq!(queue.reserve_owned_string(descriptor(), "selectionJson".into(), "x".repeat(RETAINED_ACTION_STRING_BYTE_CAPACITY + 1)).err(), Some(BoundedActionFault::ByteCredits));
    let claim = queue.reserve_owned_string(descriptor(), "selectionJson".into(), "x".into()).unwrap();
    queue.reserve("c", "later", 16).unwrap().publish().unwrap();
    queue.cancel_owned_string(claim).unwrap();
    assert_eq!(queue.cancel_owned_string(claim), Err(BoundedActionFault::Structure));
    assert_eq!(queue.retained_bytes(), 0);
    assert_eq!(queue.pop_front().unwrap().into_descriptor().unwrap().action, "later");
    assert!(queue.is_empty());
}

#[test]
fn ordered_retained_claim_is_owned_by_its_queue_and_rejects_duplicate_argument() {
    let mut first = BoundedActionQueue::default();
    let mut second = BoundedActionQueue::default();
    let descriptor = || ActionDescriptor { controller_id: "c".into(), action: "selection".into(), args: None };
    let claim = first.reserve_owned_string(descriptor(), "selectionJson".into(), "x".into()).unwrap();
    assert_eq!(second.publish_owned_string(claim), Err(BoundedActionFault::Structure));
    first.cancel_owned_string(claim).unwrap();
    let duplicate = ActionDescriptor { args: Some(DslValue::Object(vec![("selectionJson".into(), DslValue::String("old".into()))])), ..descriptor() };
    assert_eq!(second.reserve_owned_string(duplicate, "selectionJson".into(), "x".into()).err(), Some(BoundedActionFault::Structure));
}

#[test]
fn retained_fifo_retirement_releases_pending_and_published_owners() {
    let mut queue = BoundedActionQueue::default();
    let descriptor = || ActionDescriptor { controller_id: "c".into(), action: "selection".into(), args: None };
    let first = queue.reserve_owned_string(descriptor(), "selectionJson".into(), "one".into()).unwrap();
    let second = queue.reserve_owned_string(descriptor(), "selectionJson".into(), "two".into()).unwrap();
    queue.publish_owned_string(second).unwrap();
    assert!(queue.pop_owned_back().is_some());
    assert_eq!(queue.front_kind(), ActionQueueFront::PendingRetained);
    assert!(queue.pop_owned_back().is_some());
    assert_eq!(queue.publish_owned_string(first), Err(BoundedActionFault::Structure));
    assert_eq!(queue.retained_bytes(), 0);
    assert!(queue.is_empty());
}

#[test]
fn ordered_retained_receipt_moves_with_the_exact_action() {
    let mut queue=BoundedActionQueue::default();
    let receipt=ActionQueueReceipt { source: ActionQueueReceiptSource::BoardSelection, token: std::num::NonZeroU64::new(73).unwrap(), member: 0, abort_correlation_on_error: false };
    let descriptor=ActionDescriptor { controller_id: "c".into(), action: "selection".into(), args: None };
    let claim=queue.reserve_owned_string_with_receipt(descriptor, "selectionJson".into(), "x".repeat(8192), Some(receipt)).unwrap();
    queue.publish_owned_string(claim).unwrap();
    let action=queue.pop_owned_front().unwrap();
    assert_eq!(action.receipt,Some(receipt));
    assert!(serde_json::to_value(action.descriptor).unwrap().get("receipt").is_none());
}
