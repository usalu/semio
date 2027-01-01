use super::*;

fn retire_returned_for_test<const N: usize>(slots: &mut RangeSlots<u64, N>, items: usize, copies: usize, fuel: u64) -> bool {
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: copies, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let mut turn = semio_framework_job::OriginalRetirementPump::new().turn(fuel, u64::MAX, || Some(0), grant).unwrap();
    let Some((result, _)) = turn.with_effect(|effect| slots.retire_returned_granted(effect)).unwrap() else { return false };
    result.unwrap().is_some()
}

#[test]
fn fixed_slots_preserve_duplicates_and_abandoned_owners() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-slots.json")).unwrap();
    let rows = fixture["requests"].as_array().unwrap();
    let key = |row: &serde_json::Value| RangeKey { instance: row["instance"].as_u64().unwrap() as u32, activation: 1, actor: row["request"].as_u64().unwrap(), operation: row["operation"].as_u64().unwrap(), generation: row["generation"].as_u64().unwrap(), request: row["request"].as_u64().unwrap(), source_operation: 99, source_generation: 1, source_epoch: 1, sequence: 1 };
    let mut slots: RangeSlots<u64, 2> = RangeSlots::new();
    let first = key(&rows[0]);
    let second = key(&rows[1]);
    let ticket = slots.insert(first, 111).unwrap();
    assert!(slots.insert(first, 222).is_err());
    assert!(slots.insert(RangeKey { operation: first.operation + 1, ..first }, 222).is_err());
    assert!(slots.take(fixture["foreignInstance"].as_u64().unwrap() as u32).is_none());
    let (checked, value) = slots.take(first.instance).unwrap();
    assert_eq!(checked, ticket);
    assert_eq!(value, 111);
    assert!(slots.insert(first, 333).is_err());
    assert!(slots.return_abandoned(checked, value));
    assert!(slots.take(first.instance).is_none());
    assert!(slots.insert(second, 222).is_ok());
    assert!(slots.insert(RangeKey { request: 13, ..second }, 333).is_err());
    let (refusing, value) = slots.take_next_abandoned().unwrap();
    assert_eq!(refusing, ticket);
    assert!(slots.return_abandoned(refusing, value));
    let (refusing, value) = slots.take_next_abandoned().unwrap();
    assert_eq!(value, 111);
    assert!(slots.mark_awaiting_return(refusing, value));
    assert!(slots.insert(first, 444).is_err());
    assert!(slots.observe_return(ReturnedSource { instance: first.instance, activation: first.activation, actor: first.actor, source_operation: first.source_operation, source_generation: first.source_generation, epoch: first.source_epoch }));
    assert!(retire_returned_for_test(&mut slots, 1, usize::MAX, 4096));
    assert!(slots.insert(first, 444).is_err());
}

#[test]
fn returned_source_epochs_reclaim_slots_but_reject_old_and_forged_returns() {
    let law: serde_json::Value = serde_json::from_str(include_str!("native-range-watermark.json")).unwrap();
    let n = |name: &str| law[name].as_u64().unwrap();
    let mut slots: RangeSlots<u64, 2> = RangeSlots::new();
    let key = |epoch: u64| RangeKey { instance: n("instance") as u32, activation: n("activation"), actor: n("actor"), operation: 9, generation: 3, request: n("requestBase") + epoch, source_operation: n("sourceOperation"), source_generation: n("sourceGeneration"), source_epoch: epoch, sequence: 1 };
    for epoch in 1..=n("pages") {
        let current = key(epoch);
        let ticket = slots.insert(current, epoch).unwrap();
        let (leased, value) = slots.take(current.instance).unwrap();
        assert_eq!(leased, ticket);
        assert!(slots.return_abandoned(leased, value));
        let (refusing, value) = slots.take_next_abandoned().unwrap();
        assert!(slots.mark_awaiting_return(refusing, value));
        assert!(!slots.observe_return(ReturnedSource { instance: current.instance, activation: current.activation, actor: current.actor + 1, source_operation: current.source_operation, source_generation: current.source_generation, epoch }));
        assert!(!slots.observe_return(ReturnedSource { instance: current.instance, activation: current.activation + 1, actor: current.actor, source_operation: current.source_operation, source_generation: current.source_generation, epoch }));
        assert!(!slots.observe_return(ReturnedSource { instance: current.instance, activation: current.activation, actor: current.actor, source_operation: current.source_operation, source_generation: current.source_generation + 1, epoch }));
        assert!(slots.insert(current, epoch).is_err());
        assert!(slots.observe_return(ReturnedSource { instance: current.instance, activation: current.activation, actor: current.actor, source_operation: current.source_operation, source_generation: current.source_generation, epoch }));
        assert!(!retire_returned_for_test(&mut slots, 1, 0, 4096));
        assert!(retire_returned_for_test(&mut slots, 1, usize::MAX, 4096));
        assert!(slots.insert(current, epoch).is_err());
    }
}

#[test]
fn one_source_turn_may_return_sequential_ranges_only_after_each_receipt() {
    let mut slots: RangeSlots<u64, 3> = RangeSlots::new();
    let first = RangeKey { instance: 7, activation: 1, actor: 41, operation: 9, generation: 3, request: 11, source_operation: 99, source_generation: 1, source_epoch: 4, sequence: 1 };
    let second = RangeKey { request: 12, sequence: 2, ..first };
    slots.insert(first, 1).unwrap();
    assert!(slots.insert(second, 2).is_err());
    let (ticket, value) = slots.take(7).unwrap();
    assert!(slots.mark_awaiting_return(ticket, value));
    slots.insert(second, 2).unwrap();
    assert!(!slots.observe_return(ReturnedSource { instance: 7, activation: 1, actor: 41, source_operation: 99, source_generation: 1, epoch: 4 }));
    let (ticket, value) = slots.take(7).unwrap();
    assert!(slots.mark_awaiting_return(ticket, value));
    assert!(slots.observe_return(ReturnedSource { instance: 7, activation: 1, actor: 41, source_operation: 99, source_generation: 1, epoch: 4 }));
    assert!(retire_returned_for_test(&mut slots, 1, usize::MAX, 4096));
    assert!(retire_returned_for_test(&mut slots, 1, usize::MAX, 4096));
    assert!(!retire_returned_for_test(&mut slots, 1, usize::MAX, 4096));
    assert!(slots.insert(RangeKey { request: 13, sequence: 3, ..first }, 3).is_err());
}

#[test]
fn host_funded_slot_retirement_obeys_the_neutral_grant_law() {
    let law: serde_json::Value = serde_json::from_str(include_str!("native-range-retirement.json")).unwrap();
    let mut slots: RangeSlots<u64, 1> = RangeSlots::new();
    let key = RangeKey { instance: 7, activation: 1, actor: 41, operation: 9, generation: 3, request: 11, source_operation: 99, source_generation: 1, source_epoch: 4, sequence: 1 };
    slots.insert(key, 1).unwrap();
    let (ticket, value) = slots.take(7).unwrap();
    assert!(slots.mark_awaiting_return(ticket, value));
    assert!(slots.observe_return(ReturnedSource { instance: 7, activation: 1, actor: 41, source_operation: 99, source_generation: 1, epoch: 4 }));
    for row in law["cases"].as_array().unwrap() {
        let copy = if row["copy"] == "zero" { 0 } else { usize::MAX };
        let (retired, physical) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| retire_returned_for_test(&mut slots, row["items"].as_u64().unwrap() as usize, copy, row["fuel"].as_u64().unwrap()));
        assert_eq!((physical.requested_bytes, physical.released_bytes), (0, 0));
        assert_eq!(retired, row["retired"].as_bool().unwrap(), "{row}");
    }
    assert!(slots.insert(key, 2).is_err());
}

#[test]
fn positive_lease_waits_for_exact_source_turn_return() {
    let law: serde_json::Value = serde_json::from_str(include_str!("native-range-positive.json")).unwrap();
    let mut slots: RangeSlots<u64, 1> = RangeSlots::new();
    let key = RangeKey { instance: 7, activation: 1, actor: 41, operation: 9, generation: 3, request: law["request"].as_u64().unwrap(), source_operation: 99, source_generation: 1, source_epoch: law["sourceEpoch"].as_u64().unwrap(), sequence: law["sequence"].as_u64().unwrap() };
    let ticket = slots.insert(key, 1).unwrap();
    let cases = law["cases"].as_array().unwrap();
    assert_eq!(slots.has_ready(7), cases[0]["ready"].as_bool().unwrap());
    assert!(slots.test_mark_positive_sent(ticket));
    assert_eq!(slots.has_ready(7), cases[1]["ready"].as_bool().unwrap());
    assert!(!slots.observe_return(ReturnedSource { instance: 7, activation: 1, actor: 42, source_operation: 99, source_generation: 1, epoch: key.source_epoch }));
    assert_eq!(slots.has_ready(7), cases[2]["ready"].as_bool().unwrap());
    assert!(slots.observe_return(ReturnedSource { instance: 7, activation: 1, actor: 41, source_operation: 99, source_generation: 1, epoch: key.source_epoch }));
    assert_eq!(slots.has_ready(7), cases[3]["ready"].as_bool().unwrap());
    let (leased, value) = slots.take_ready(7).unwrap();
    assert_eq!(leased, ticket);
    assert_eq!(slots.has_ready(7), cases[4]["ready"].as_bool().unwrap());
    assert!(slots.is_positive_leased(leased));
    assert!(slots.return_abandoned(leased, value));
    assert!(!slots.is_positive_leased(leased));
}

#[test]
fn host_binding_is_exact_to_ticket_source_and_live_positive_lease() {
    use semio_framework_value::retained_clone::OriginalSourceTurnIssuer;
    let law: serde_json::Value = serde_json::from_str(include_str!("native-range-host-binding.json")).unwrap();
    let first = OriginalSourceTurnIssuer::new().issue().unwrap().identity();
    let other = OriginalSourceTurnIssuer::new().issue().unwrap().identity();
    let expected = RangeTicket { slot: 1, generation: 9 };
    for row in law["cases"].as_array().unwrap() {
        let ticket = match row["ticket"].as_str().unwrap() {
            "same" => expected,
            "slot" => RangeTicket { slot: 2, ..expected },
            "generation" => RangeTicket { generation: 10, ..expected },
            _ => panic!("fixture ticket"),
        };
        let source = |key: &str| match row[key].as_str().unwrap() {
            "same" => Some(first),
            "other" => Some(other),
            "none" => None,
            _ => panic!("fixture source"),
        };
        assert_eq!(host_binding_matches(expected, ticket, source("registered"), first, source("effect"), row["positive"].as_bool().unwrap()), row["valid"].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn membership_lease_identity_rejects_reused_slot_generation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-membership-identity.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let identity = |slot: &str, generation: &str| NativeRangeLeaseIdentity(RangeTicket { slot: row[slot].as_u64().unwrap() as usize, generation: row[generation].as_u64().unwrap() });
        assert_eq!(identity("slot", "generation") == identity("otherSlot", "otherGeneration"), row["equal"].as_bool().unwrap());
    }
}

#[test]
fn positive_projection_is_exact_and_waits_for_turn_return() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-projection.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut slots: RangeSlots<u64, 1> = RangeSlots::new();
        let key = RangeKey { instance: 7, activation: 1, actor: 41, operation: 9, generation: 3, request: 11, source_operation: 99, source_generation: 1, source_epoch: 4, sequence: 1 };
        let ticket = slots.insert(key, 1).unwrap();
        let mut candidate = key;
        match row["changed"].as_str().unwrap() {
            "none" => {}, "actor" => candidate.actor += 1, "operation" => candidate.operation += 1,
            "generation" => candidate.generation += 1, "request" => candidate.request += 1,
            "sourceOperation" => candidate.source_operation += 1, "sourceGeneration" => candidate.source_generation += 1,
            "epoch" => candidate.source_epoch += 1, "sequence" => candidate.sequence += 1, _ => panic!("fixture"),
        }
        let accepted = slots.project_positive(candidate);
        assert_eq!(accepted, row["accepted"].as_bool().unwrap());
        assert!(!slots.has_ready(key.instance));
        if accepted {
            assert!(!slots.project_positive(candidate));
            assert!(!slots.observe_return(ReturnedSource { instance: key.instance, activation: key.activation, actor: key.actor, source_operation: key.source_operation, source_generation: key.source_generation + 1, epoch: key.source_epoch }));
            assert!(!slots.observe_return(ReturnedSource { instance: key.instance, activation: key.activation, actor: key.actor, source_operation: key.source_operation, source_generation: key.source_generation, epoch: key.source_epoch + 1 }));
            assert!(!slots.has_ready(key.instance));
            assert!(slots.observe_return(ReturnedSource { instance: key.instance, activation: key.activation, actor: key.actor, source_operation: key.source_operation, source_generation: key.source_generation, epoch: key.source_epoch }));
            assert_eq!(slots.take_ready(key.instance).unwrap().0, ticket);
        }
    }
}

#[test]
fn prepared_range_stage_keeps_the_offered_owner_on_full() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-stage.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut slots: RangeSlots<u64, 1> = RangeSlots::new();
        let key = RangeKey { instance: 7, activation: 1, actor: 41, operation: 9, generation: 3, request: 11, source_operation: 99, source_generation: 1, source_epoch: 4, sequence: 1 };
        if row["occupied"].as_bool().unwrap() { assert!(slots.insert(key, 99).is_ok()); }
        let offered = RangeKey { request: 12, sequence: 2, ..key };
        let result = slots.insert(offered, 123);
        assert_eq!(result.is_ok(), row["admitted"].as_bool().unwrap());
        assert_eq!(result.err() == Some(123), row["retained"].as_bool().unwrap());
    }
}
