use super::*;
use semio_framework::kernel::RequestId;

#[test]
fn original_range_wire_matches_neutral_fixture() {
    let row: serde_json::Value = serde_json::from_str(include_str!("range-source.json")).unwrap();
    let effect = Effect::CurrentByteRange { req: RequestId(row["request"].as_u64().unwrap()), operation: row["operation"].as_u64().unwrap(), generation: row["generation"].as_u64().unwrap(), revision: [row["revisionByte"].as_u64().unwrap() as u8; 32], offset: row["offset"].as_u64().unwrap(), length: row["length"].as_u64().unwrap() as u32, url: row["url"].as_str().unwrap().into() };
    let source = RangeSource::from_effect(&effect).unwrap();
    let bytes: Vec<_> = (0..RANGE_SOURCE_BYTES).map(|i| source.byte(i)).collect();
    let oracle = row["expectedHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
    assert_eq!(bytes, oracle);
    assert_eq!(u64::from_le_bytes(bytes[0..8].try_into().unwrap()), 7);
    assert_eq!(u64::from_le_bytes(bytes[8..16].try_into().unwrap()), 9);
    assert_eq!(u64::from_le_bytes(bytes[16..24].try_into().unwrap()), 3);
    assert_eq!(&bytes[24..56], &[1; 32]);
    assert_eq!(u64::from_le_bytes(bytes[56..64].try_into().unwrap()), 123);
    assert_eq!(u32::from_le_bytes(bytes[64..68].try_into().unwrap()), 4);
    let len = bytes[68] as usize;
    assert_eq!(&bytes[69..69 + len], row["url"].as_str().unwrap().as_bytes());
    assert!(bytes[69 + len..].iter().all(|byte| *byte == 0));
}

#[test]
fn neutral_handshake_requires_matching_receipt_and_retirement() {
    let law: serde_json::Value = serde_json::from_str(include_str!("range-handshake.json")).unwrap();
    let sequence = law["sequence"].as_u64().unwrap();
    let foreign = law["foreignSequence"].as_u64().unwrap();
    for case in law["cases"].as_array().unwrap() {
        let state = match case["state"].as_str().unwrap() { "ready" => RangePhase::Ready, "sent" => RangePhase::Sent, "accepted" => RangePhase::Accepted, _ => panic!("unknown state") };
        let next = match case["action"].as_str().unwrap() { "send" => state.send().unwrap(), "foreign" => state.receive(sequence, foreign, true).unwrap_err(), "reject" => state.receive(sequence, sequence, false).unwrap(), "accept" => state.receive(sequence, sequence, true).unwrap(), "retire" => state.retire().unwrap(), _ => panic!("unknown action") };
        let expected = match case["next"].as_str().unwrap() { "sent" => RangePhase::Sent, "accepted" => RangePhase::Accepted, "returned" => RangePhase::Returned, _ => panic!("unknown next state") };
        assert_eq!(next, expected);
    }
}

#[test]
fn original_range_outcome_and_receipt_cross_the_shard_wire() {
    use crate::{ShardFrame, ShardOutcome};
    use semio_framework_actor::{ActorId, OriginalActorTurnWork};
    let input = RetainedTurnInput { operation: 9, generation: 3, epoch: 1, work: OriginalActorTurnWork { clock_binding: 1, absolute_deadline_us: 1000, fuel: 100 }, grant: RetainedCloneGrant { maximum_items: 10, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 16 } };
    let outcome = ShardOutcome::OriginalRange { actor: 7, input, retained_policy: input.grant, work_fuel: 50, deadline_us: 900, receiving_sequence: 5, source_spent: Default::default(), source_work_units_spent: 0, bytes: [31; RANGE_SOURCE_BYTES] };
    let mut wire = Vec::new();
    semio_framework_async::block_on(outcome.pack_encode(&mut wire)).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("range-wire.json")).unwrap();
    let oracle = fixture["expectedHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
    let mut fixed = [0; crate::range_wire::NATIVE_RANGE_WIRE_BYTES];
    assert!(crate::range_wire::encode_range_wire(&outcome, &mut fixed));
    assert_eq!(fixed.as_slice(), oracle);
    assert_eq!(wire.as_slice(), oracle);
    assert_eq!(wire[0], 9);
    let mut cursor = 0;
    assert_eq!(semio_framework_async::block_on(ShardOutcome::pack_decode(&wire, &mut cursor)).unwrap(), outcome);
    assert_eq!(cursor, wire.len());
    let mut cursor = 0;
    assert!(semio_framework_async::block_on(ShardOutcome::pack_decode(&wire[..wire.len() - 1], &mut cursor)).is_err());
    let frame = ShardFrame::RangeReceived { actor: ActorId(7), input, receiving_sequence: 5, spent: Default::default(), work_units_spent: 0, accepted: true };
    wire.clear();
    semio_framework_async::block_on(frame.pack_encode(&mut wire)).unwrap();
    assert_eq!(wire[0], 5);
    let mut cursor = 0;
    assert_eq!(semio_framework_async::block_on(ShardFrame::pack_decode(&wire, &mut cursor)).unwrap(), frame);
    assert_eq!(cursor, wire.len());
}

#[test]
fn actual_issued_batch_borrows_only_the_held_original_range() {
    use semio_framework::kernel::{ColdPairIngressStatus, CommandIngressStatus, RequestId, TurnStatus};
    let close_law: serde_json::Value = serde_json::from_str(include_str!("fixed-wire-close.json")).unwrap();
    for case in close_law["cases"].as_array().unwrap() {
    let accepted = case["accepted"].as_bool().unwrap();
    let inject_bad_return = case["badReturn"].as_bool().unwrap();
    let law: serde_json::Value = serde_json::from_str(include_str!("range-recipient.json")).unwrap();
    let source_law: serde_json::Value = serde_json::from_str(include_str!("range-source.json")).unwrap();
    let copy_law: serde_json::Value = serde_json::from_str(include_str!("range-recipient-copy.json")).unwrap();
    let n = |name: &str| law[name].as_u64().unwrap();
    let root = RetainedTurnInput { operation: n("operation"), generation: n("generation"), epoch: n("epoch"), work: semio_framework_actor::OriginalActorTurnWork { clock_binding: n("clock"), absolute_deadline_us: n("deadline"), fuel: n("fuel") }, grant: RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 64 } };
    let mut event = OriginalShardEvent::new(semio_framework::kernel::Event::Wake, root).unwrap();
    let admission = event.checkout_guest(root.grant).unwrap().unwrap();
    event.input.receive_guest(admission.return_original(Default::default(), 0).unwrap(), ActorGuestPhase::Ready).unwrap();
    let dispatched = event.checkout_guest(root.grant).unwrap().unwrap();
    let mut foreign=dispatched; foreign.epoch^=1;
    assert!(event.guest_policy(foreign).is_err());
    assert!(event.original_mut_for_guest(foreign).is_err());
    assert_eq!(event.issued_input(),Some(&root));
    assert!(event.guest_policy(dispatched).is_ok());
    let result = TurnResult { retained_receipt: dispatched.return_original(Default::default(), 0).unwrap(), ui_patches: Default::default(), effects: vec![Effect::CurrentByteRange { req: RequestId(source_law["request"].as_u64().unwrap()), operation: source_law["operation"].as_u64().unwrap(), generation: source_law["generation"].as_u64().unwrap(), revision: [source_law["revisionByte"].as_u64().unwrap() as u8; 32], url: source_law["url"].as_str().unwrap().into(), offset: source_law["offset"].as_u64().unwrap(), length: source_law["length"].as_u64().unwrap() as u32 }], presence: Vec::new(), next_wake: None, status: TurnStatus::Idle, fuel_used: 0, command_ingress: CommandIngressStatus::Idle, cold_pair_ingress: ColdPairIngressStatus::Idle, lifecycle_receipt: None, ui_patch_receipt: None };
    event.retain_dispatched_result(result).unwrap();
    assert!(event.begin_range_capture(0, root.grant, root.work.fuel, root.work.absolute_deadline_us, Some(0)).unwrap());
    while !event.capture_range_step(root.work.absolute_deadline_us, Some(0)).unwrap() {}
    let mut packet = event.take_range_packet(41).unwrap().unwrap();
    let (input, retained_policy, work_fuel, receiving_sequence, wire) = match &packet {
        super::super::super::ShardOutcome::OriginalRange { input, retained_policy, work_fuel, receiving_sequence, bytes, .. } => (*input, *retained_policy, *work_fuel, *receiving_sequence, *bytes),
        _ => panic!("range packet"),
    };
    let budget = semio_framework_actor::lane_defaults::budget_for(semio_framework_actor::Lane::Interactive);
    let mut issued = super::super::super::IssuedShardTurn::whole(budget, root, 1).unwrap();
    let mut foreign = input; foreign.epoch += 1;
    let (matches, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| event.range_checkout_matches(input, receiving_sequence, &wire));
    assert!(matches);
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
    assert!(!event.range_checkout_matches(foreign, receiving_sequence, &wire));
    assert!(!event.range_checkout_matches(input, receiving_sequence + 1, &wire));
    let mut altered = wire; altered[0] ^= 1;
    assert!(!event.range_checkout_matches(input, receiving_sequence, &altered));
    assert!(OriginRangeRecipient::begin(&mut issued, &event, foreign, receiving_sequence).is_err());
    assert!(OriginRangeRecipient::begin(&mut issued, &event, input, receiving_sequence + 1).is_err());
    assert!(issued.issued_envelope(0).is_none());
    let mut copied = None;
    {
        let mut admitted = OriginRangeRecipient::begin(&mut issued, &event, input, receiving_sequence).unwrap();
        assert_eq!(*admitted.original_input(), root);
        assert!(matches!(admitted.source_effect(), Effect::CurrentByteRange { .. }));
        assert_eq!(admitted.remaining_grant().unwrap(), retained_policy);
        assert_eq!(admitted.remaining_fuel().unwrap(), work_fuel);
        let (birth, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| admitted.begin_copy(&mut copied));
        assert!(birth.unwrap());
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| admitted.copy_step(copied.as_mut().unwrap()));
        assert!(!step.unwrap());
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        assert_eq!(copied.as_ref().unwrap().copied_len() as u64, copy_law["offsets"][0].as_u64().unwrap());
    }
    assert_eq!(issued.issued_envelope(0), Some(root));
    {
        let mut admitted = OriginRangeRecipient::begin(&mut issued, &event, input, receiving_sequence).unwrap();
        assert_eq!(*admitted.original_input(), root);
        assert!(admitted.remaining_grant().unwrap().maximum_copy_bytes < retained_policy.maximum_copy_bytes);
        assert!(admitted.remaining_fuel().unwrap() < work_fuel);
        for index in 1..3 {
            let complete = admitted.copy_step(copied.as_mut().unwrap()).unwrap();
            assert_eq!(copied.as_ref().unwrap().copied_len() as u64, copy_law["offsets"][index].as_u64().unwrap());
            assert_eq!(complete, index == 2);
        }
    }
    assert_eq!(copied.as_ref().unwrap().bytes().unwrap(), &wire);
    let oracle = source_law["expectedHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
    assert_eq!(copied.as_ref().unwrap().bytes().unwrap().as_slice(), oracle);
    let mut returned = None;
    {
        let mut admitted = OriginRangeRecipient::begin(&mut issued, &event, input, receiving_sequence).unwrap();
        let (closed, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| admitted.close_copy(&mut copied, &mut returned));
        assert!(closed.unwrap());
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
    }
    assert!(copied.is_none());
    let returned = returned.unwrap();
    assert!(returned.is_complete());
    let (progress, work) = returned.amounts();
    assert!(progress.copied_bytes >= wire.len());
    assert_eq!(work, copy_law["work"].as_u64().unwrap() + 1);
    event.record_origin_copy(&returned, &mut packet).unwrap();
    assert!(event.record_origin_copy(&returned, &mut packet).is_err());
    let mut slot = super::recipient_wire::FixedNativeRangeSlot::default();
    assert!(!slot.occupied());
    {
        let mut admitted = OriginRangeRecipient::begin(&mut issued, &event, input, receiving_sequence).unwrap();
        let mut foreign_packet = packet.clone();
        if let super::super::super::ShardOutcome::OriginalRange { receiving_sequence, .. } = &mut foreign_packet { *receiving_sequence += 1; }
        assert!(admitted.prepare_wire(&foreign_packet, slot.output_mut().unwrap()).is_err());
        assert!(!slot.occupied());
        let (ready, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| admitted.prepare_wire(&packet, slot.output_mut().unwrap()));
        assert!(ready.unwrap());
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        let mut duplicate = None;
        assert!(admitted.prepare_wire(&packet, &mut duplicate).is_err());
        assert!(duplicate.is_none());
    }
    assert!(slot.occupied());
    assert!(slot.inspect().is_none());
    let prepared = slot.owner_mut().unwrap();
    assert!(prepared.bytes().is_none());
    {
        let mut admitted = OriginRangeRecipient::begin(&mut issued, &event, input, receiving_sequence).unwrap();
        assert!(admitted.reserve_wire_move(std::pin::Pin::new(&*prepared)).is_err());
        assert!(prepared.bytes().is_none());
    }
    event.record_origin_wire(prepared, &mut packet).unwrap();
    assert!(event.record_origin_wire(prepared, &mut packet).is_err());
    let prepared = slot.owner().unwrap();
    assert!(slot.inspect().is_some());
    let mut expected = [0; crate::range_wire::NATIVE_RANGE_WIRE_BYTES];
    assert!(crate::range_wire::encode_range_wire(&packet, &mut expected));
    assert_eq!(prepared.bytes(), Some(&expected));
    {
        let mut admitted = OriginRangeRecipient::begin(&mut issued, &event, input, receiving_sequence).unwrap();
        let owner_address = prepared as *const _ as usize;
        let ((actual_address, matches, demand, work), heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {
            let reserved = admitted.reserve_wire_move(std::pin::Pin::new(prepared)).unwrap().expect("funded fixed move");
            let (demand, work) = reserved.demand();
            (reserved.owner_address(), reserved.bytes() == &expected, demand, work)
        });
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        assert_eq!(actual_address, owner_address);
        assert!(matches);
        assert_eq!(demand.copied_items, 1);
        assert!(demand.copied_bytes >= expected.len());
        assert_eq!(work, 1);
    }
    event.receive_range_progress(input, receiving_sequence, Default::default(), 0, accepted).unwrap();
    assert!(slot.occupied());
    assert!(!event.begin_fixed_wire_close(&mut issued, 41, &mut slot, root.grant, None).unwrap());
    assert!(slot.occupied());
    assert!(event.begin_fixed_wire_close(&mut issued, 42, &mut slot, root.grant, Some(0)).is_err());
    assert!(slot.occupied());
    let mut empty = root.grant; empty.maximum_items = 0;
    assert!(!event.begin_fixed_wire_close(&mut issued, 41, &mut slot, empty, Some(0)).unwrap());
    assert!(slot.occupied());
    if inject_bad_return {
        slot.inject_bad_guest_return = true;
        assert!(event.begin_fixed_wire_close(&mut issued, 41, &mut slot, root.grant, Some(0)).is_err());
        assert_eq!(!slot.occupied(), case["ownerRetired"].as_bool().unwrap());
        assert_eq!(slot.close_status(), Some((accepted, false)));
        assert!(slot.close_failed());
        assert!(event.input.refused_receipt().is_some());
        assert!(event.begin_fixed_wire_close(&mut issued, 41, &mut slot, root.grant, Some(0)).is_err());
        continue;
    }
    assert!(event.begin_fixed_wire_close(&mut issued, 41, &mut slot, root.grant, Some(0)).unwrap());
    assert!(slot.occupied(), "the debited close cursor still owns the wire");
    assert_eq!(slot.close_status(), Some((accepted, true)));
    assert!(slot.inspect().is_none());
    assert!(event.begin_fixed_wire_close(&mut issued, 41, &mut slot, root.grant, Some(0)).is_err());
    assert!(slot.occupied());
    assert_eq!(event.pending.as_ref().unwrap().effects.len(), 1, "neither disposition retires the Effect yet");
    assert!(!event.finish_fixed_wire_close(&mut issued, 41, &mut slot, root.grant, None).unwrap());
    assert!(event.finish_fixed_wire_close(&mut issued, 42, &mut slot, root.grant, Some(0)).is_err());
    assert!(!event.finish_fixed_wire_close(&mut issued, 41, &mut slot, empty, Some(0)).unwrap());
    assert!(slot.occupied());
    assert!(event.finish_fixed_wire_close(&mut issued, 41, &mut slot, root.grant, Some(0)).unwrap());
    assert_eq!(!slot.occupied(), case["ownerRetired"].as_bool().unwrap());
    assert!(event.finish_fixed_wire_close(&mut issued, 41, &mut slot, root.grant, Some(0)).is_err());
    if accepted {
        while event.has_range_capture() { assert!(event.close_accepted_range_step(root.grant).is_ok()); }
        assert_eq!(!event.pending.as_ref().unwrap().effects.is_empty(), case["effectRetained"].as_bool().unwrap());
    } else {
        assert!(!event.has_range_capture());
        assert_eq!(!event.pending.as_ref().unwrap().effects.is_empty(), case["effectRetained"].as_bool().unwrap());
    }
    let receipt = event.return_actor_turn().unwrap();
    issued.settle_original_event(receipt).unwrap();
    event.input.take_dispatched_input().unwrap();
    event.pending.take();
    }
}

#[test]
fn issued_range_recipient_settles_recorded_work_once() {
    let law: serde_json::Value = serde_json::from_str(include_str!("range-settlement.json")).unwrap();
    let root = RetainedTurnInput { operation: 19, generation: 2, epoch: 3, work: semio_framework_actor::OriginalActorTurnWork { clock_binding: 7, absolute_deadline_us: 9000, fuel: 100000 }, grant: RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 64 } };
    let budget = semio_framework_actor::lane_defaults::budget_for(semio_framework_actor::Lane::Interactive);
    let mut unissued = super::super::super::IssuedShardTurn::whole(budget, root, 1).unwrap();
    let empty = root.return_original(Default::default(), 0).unwrap();
    assert_eq!(unissued.settle_original_event(empty).is_ok(), law["cases"][0]["accepted"].as_bool().unwrap());
    let mut turn = super::super::super::IssuedShardTurn::whole(budget, root, 1).unwrap();
    let bytes = law["copyBytes"].as_u64().unwrap() as usize;
    let work = law["work"].as_u64().unwrap();
    let mut destination = [0u8; 8];
    let ((), heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| destination.copy_from_slice(&[42; 8]));
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
    { let mut recipient = turn.envelope_recipient(0).unwrap(); recipient.record_receipt(progress, work).unwrap(); }
    assert_eq!(turn.settle_original_event(empty).is_ok(), law["cases"][1]["accepted"].as_bool().unwrap());
    let exact = root.return_original(progress, work).unwrap();
    assert_eq!(turn.settle_original_event(exact).is_ok(), law["cases"][2]["accepted"].as_bool().unwrap());
    assert_eq!(turn.settle_original_event(exact).is_ok(), law["cases"][3]["accepted"].as_bool().unwrap());
    assert_eq!(destination, [42; 8]);
}

#[test]
fn direct_capture_writes_the_fixed_wire_without_a_packet_or_vec() {
    use semio_framework::kernel::{ColdPairIngressStatus, CommandIngressStatus, RequestId, TurnStatus};
    let law: serde_json::Value = serde_json::from_str(include_str!("range-recipient.json")).unwrap();
    let source: serde_json::Value = serde_json::from_str(include_str!("range-source.json")).unwrap();
    let n = |name: &str| law[name].as_u64().unwrap();
    for accepted in [false, true] {
        let root = RetainedTurnInput { operation: n("operation"), generation: n("generation"), epoch: n("epoch"), work: semio_framework_actor::OriginalActorTurnWork { clock_binding: n("clock"), absolute_deadline_us: n("deadline"), fuel: n("fuel") }, grant: RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 64 } };
        let mut event = OriginalShardEvent::new(semio_framework::kernel::Event::Wake, root).unwrap();
        let admission = event.checkout_guest(root.grant).unwrap().unwrap();
        event.input.receive_guest(admission.return_original(Default::default(), 0).unwrap(), ActorGuestPhase::Ready).unwrap();
        let dispatched = event.checkout_guest(root.grant).unwrap().unwrap();
        event.retain_dispatched_result(TurnResult { retained_receipt: dispatched.return_original(Default::default(), 0).unwrap(), ui_patches: Default::default(), effects: vec![Effect::CurrentByteRange { req: RequestId(source["request"].as_u64().unwrap()), operation: source["operation"].as_u64().unwrap(), generation: source["generation"].as_u64().unwrap(), revision: [source["revisionByte"].as_u64().unwrap() as u8; 32], url: source["url"].as_str().unwrap().into(), offset: source["offset"].as_u64().unwrap(), length: source["length"].as_u64().unwrap() as u32 }], presence: Vec::new(), next_wake: None, status: TurnStatus::Idle, fuel_used: 0, command_ingress: CommandIngressStatus::Idle, cold_pair_ingress: ColdPairIngressStatus::Idle, lifecycle_receipt: None, ui_patch_receipt: None }).unwrap();
        assert!(event.begin_range_capture(0, root.grant, root.work.fuel, root.work.absolute_deadline_us, Some(0)).unwrap());
        while !event.capture_range_step(root.work.absolute_deadline_us, Some(0)).unwrap() {}
        assert!(!event.mark_fixed_range_sent(None).unwrap());
        assert!(event.fixed_range_preparation().is_none());
        assert!(event.mark_fixed_range_sent(Some(0)).unwrap());
        assert!(!event.mark_fixed_range_sent(Some(0)).unwrap());
        let capture = event.range.as_ref().unwrap();
        let (input, sequence) = (capture.input, capture.sequence);
        assert_eq!(event.fixed_range_preparation(), Some((input, sequence)));
        let budget = semio_framework_actor::lane_defaults::budget_for(semio_framework_actor::Lane::Interactive);
        let mut issued = super::super::super::IssuedShardTurn::whole(budget, root, 1).unwrap();
        let mut slot = super::recipient_wire::FixedNativeRangeSlot::default();
        {
            let mut recipient = OriginRangeRecipient::begin(&mut issued, &event, input, sequence).unwrap();
            let (prepared, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| recipient.prepare_wire_direct(41, slot.output_mut().unwrap()));
            assert!(prepared.unwrap());
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        }
        assert!(slot.occupied() && slot.inspect().is_none());
        assert!(event.fixed_range_preparation().is_none());
        assert!(event.refuse_unpublished_fixed_range().is_err());
        assert!(slot.occupied());
        event.record_origin_wire_direct(41, slot.owner_mut().unwrap()).unwrap();
        assert!(event.record_origin_wire_direct(41, slot.owner_mut().unwrap()).is_err());
        let (owner, actual_input, actual_sequence, bytes) = slot.inspect().unwrap();
        assert_eq!((owner, actual_input, actual_sequence), (41, input, sequence));
        let mut cursor = 0;
        let decoded = semio_framework_async::block_on(super::super::super::ShardOutcome::pack_decode(bytes, &mut cursor)).unwrap();
        let super::super::super::ShardOutcome::OriginalRange { actor, input: observed, receiving_sequence, bytes: source_bytes, .. } = decoded else { panic!("expected direct range outcome") };
        assert_eq!((actor, observed, receiving_sequence), (41, input, sequence));
        let oracle = source["expectedHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
        assert_eq!(source_bytes.as_slice(), oracle);
        assert_eq!(cursor, bytes.len());
        event.receive_range_progress(input, sequence, Default::default(), 0, accepted).unwrap();
        assert!(event.begin_fixed_wire_close(&mut issued, 41, &mut slot, root.grant, Some(0)).unwrap());
        assert!(event.finish_fixed_wire_close(&mut issued, 41, &mut slot, root.grant, Some(0)).unwrap());
        assert!(!slot.occupied());
        if accepted { while event.has_range_capture() { assert!(event.close_accepted_range_step(root.grant).is_ok()); } }
        assert_eq!(event.pending.as_ref().unwrap().effects.len(), usize::from(!accepted));
        let receipt = event.return_actor_turn().unwrap();
        issued.settle_original_event(receipt).unwrap();
        event.input.take_dispatched_input().unwrap();
        event.pending.take();
    }
}

#[test]
fn unpublished_fixed_capture_returns_the_original_source_without_a_receipt() {
    use semio_framework::kernel::{ColdPairIngressStatus, CommandIngressStatus, RequestId, TurnStatus};
    let law: serde_json::Value = serde_json::from_str(include_str!("range-recipient.json")).unwrap();
    let source: serde_json::Value = serde_json::from_str(include_str!("range-source.json")).unwrap();
    let cases: serde_json::Value = serde_json::from_str(include_str!("fixed-unpublished.json")).unwrap();
    let n = |name: &str| law[name].as_u64().unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let root = RetainedTurnInput { operation: n("operation"), generation: n("generation"), epoch: n("epoch"), work: semio_framework_actor::OriginalActorTurnWork { clock_binding: n("clock"), absolute_deadline_us: n("deadline"), fuel: n("fuel") }, grant: RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 64 } };
        let mut event = OriginalShardEvent::new(semio_framework::kernel::Event::Wake, root).unwrap();
        let admission = event.checkout_guest(root.grant).unwrap().unwrap();
        event.input.receive_guest(admission.return_original(Default::default(), 0).unwrap(), ActorGuestPhase::Ready).unwrap();
        let dispatched = event.checkout_guest(root.grant).unwrap().unwrap();
        event.retain_dispatched_result(TurnResult { retained_receipt: dispatched.return_original(Default::default(), 0).unwrap(), ui_patches: Default::default(), effects: vec![Effect::CurrentByteRange { req: RequestId(source["request"].as_u64().unwrap()), operation: source["operation"].as_u64().unwrap(), generation: source["generation"].as_u64().unwrap(), revision: [source["revisionByte"].as_u64().unwrap() as u8; 32], url: source["url"].as_str().unwrap().into(), offset: source["offset"].as_u64().unwrap(), length: source["length"].as_u64().unwrap() as u32 }], presence: Vec::new(), next_wake: None, status: TurnStatus::Idle, fuel_used: 0, command_ingress: CommandIngressStatus::Idle, cold_pair_ingress: ColdPairIngressStatus::Idle, lifecycle_receipt: None, ui_patch_receipt: None }).unwrap();
        if case["capture"].as_bool().unwrap() {
            assert!(event.begin_range_capture(0, root.grant, root.work.fuel, root.work.absolute_deadline_us, Some(0)).unwrap());
            if case["sent"].as_bool().unwrap() {
                while !event.capture_range_step(root.work.absolute_deadline_us, Some(0)).unwrap() {}
                assert!(event.mark_fixed_range_sent(Some(0)).unwrap());
            }
        }
        event.refuse_unpublished_fixed_range().unwrap();
        assert!(!event.has_range_capture());
        assert!(event.next_range_index().unwrap().is_none());
        assert_eq!(event.pending.as_ref().unwrap().effects.len(), case["effects"].as_u64().unwrap() as usize);
        let receipt = event.return_actor_turn().unwrap();
        let budget = semio_framework_actor::lane_defaults::budget_for(semio_framework_actor::Lane::Interactive);
        let mut issued = super::super::super::IssuedShardTurn::whole(budget, root, 1).unwrap();
        issued.settle_original_event(receipt).unwrap();
        event.input.take_dispatched_input().unwrap();
        event.pending.take();
    }
}
