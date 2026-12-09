//! ⏰️ A canonical Wake Poll builds its one inline typed Wake event from the current authenticated wire.
use super::{ActorInput, OriginalTurnFailure, RetainedCloneProgress, StepContext, ValueError, ValueRefusalKind, poll_wire};
use semio_framework::kernel::Event;
use semio_framework_pack_json::JsonReadLimits;
use semio_plugin_abi::owned_abi::{OwnedCorePollLimits, PollInput};
use std::mem::size_of;

const PREFIX: &[u8] = br#"{"Poll":{"events":["wake"#;
const REQUIRED_DEPTH: usize = 3;
const REQUIRED_ITEMS: u64 = OwnedCorePollLimits::ARITY as u64 + 1;
const EVENT_BYTES: usize = size_of::<Event>();
const MAXIMUM_BYTES: usize = PREFIX.len() + poll_wire::LIMITS_PREFIX.len() + 21 * OwnedCorePollLimits::ARITY + 3;

pub const fn select(limits: JsonReadLimits) -> Option<u64> {
    if limits.maximum_depth >= REQUIRED_DEPTH && limits.maximum_items >= REQUIRED_ITEMS && limits.maximum_allocation_bytes >= EVENT_BYTES {
        Some(limits.maximum_bytes)
    } else {
        None
    }
}

fn decode(rest: &mut &[u8]) -> Option<OwnedCorePollLimits> {
    poll_wire::take(rest, PREFIX)?;
    poll_wire::take(rest, b"\"")?;
    poll_wire::take(rest, poll_wire::LIMITS_PREFIX)?;
    poll_wire::limits(rest)
}

/// ▶️ Answers `None` while the source cannot fund the exact canonical shape, so the generic decoder keeps the wire.
pub fn advance(wire: &[u8], remaining: &mut Option<u64>, out: &mut Option<ActorInput>, cx: &mut StepContext<'_>) -> Result<Option<Result<(), ValueError>>, OriginalTurnFailure> {
    let Some(maximum_bytes) = *remaining else { return Ok(None); };
    let grant = cx.retained_grant();
    let state_bytes = size_of::<Option<u64>>();
    let progress = RetainedCloneProgress {
        copied_items: 2,
        copied_bytes: state_bytes + size_of::<Option<ActorInput>>() + EVENT_BYTES,
        retained_capacity_bytes: EVENT_BYTES,
        ..Default::default()
    };
    if wire.len() <= PREFIX.len() || wire.len() > MAXIMUM_BYTES || wire.len() as u64 > maximum_bytes
        || cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < wire.len() as u64 + 2
        || grant.maximum_depth < REQUIRED_DEPTH || grant.maximum_release_bytes < EVENT_BYTES || !progress.fits(grant)
    {
        return Ok(None);
    }
    cx.retained_progress().checked_add(progress)?;
    let mut rest = wire;
    let decoded = decode(&mut rest);
    cx.consume_fuel((wire.len() - rest.len()) as u64 + 1);
    if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
    let Some(limits) = decoded else {
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: state_bytes, ..Default::default() })?;
        *remaining = None;
        return Ok(None);
    };
    let mut events = Vec::new();
    cx.consume_fuel(1);
    if events.try_reserve_exact(1).is_err() {
        return Ok(Some(Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "wake event allocation failed"))));
    }
    let retained_capacity_bytes = events.capacity() * EVENT_BYTES;
    events.push(Event::Wake);
    *remaining = None;
    *out = Some(ActorInput::Poll(PollInput { events, command_page: None, cold_pair_page: None, limits }));
    cx.consume_retained(RetainedCloneProgress { retained_capacity_bytes, ..progress })?;
    Ok(Some(Ok(())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId};
    use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
    use semio_framework_value::RetainedCloneGrant;

    fn cases() -> serde_json::Value {
        serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🥒️wake-and-command-page-poll/🧫️wake-poll.json")).unwrap()
    }

    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 10_000, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };

    #[test]
    fn canonical_wake_poll_matches_the_serde_actor_wire() {
        for row in cases().as_array().unwrap() {
            let name = row["name"].as_str().unwrap();
            let mut wire = row["wire"].as_str().unwrap().as_bytes();
            let reference = serde_json::from_slice::<ActorInput>(wire);
            assert_eq!(reference.is_ok(), row["valid"].as_bool().unwrap(), "{name}");
            let parsed = decode(&mut wire);
            assert_eq!(parsed.is_some(), row["canonical"].as_bool().unwrap(), "{name}");
            if let Some(limits) = parsed {
                let ActorInput::Poll(expected) = reference.unwrap() else { panic!("{name}: expected Poll"); };
                assert!(matches!(expected.events.as_slice(), [Event::Wake]), "{name}");
                assert_eq!(limits, expected.limits, "{name}");
                assert!(expected.command_page.is_none() && expected.cold_pair_page.is_none(), "{name}");
            }
        }
    }

    #[test]
    fn wake_poll_spends_one_unit_per_wire_byte_and_retires_its_event() {
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        let corpus = cases();
        let wire = corpus[0]["wire"].as_str().unwrap().as_bytes();
        let mut selected = Some(wire.len() as u64);
        let mut input = None;
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(956), Generation(2), STOCK, || Some(1), 1_000_000, 100_000);
        caller.audit_heap();
        caller.bare_turn(STOCK, |cx| {
            let work = cx.original_work_units_spent();
            assert!(matches!(advance(wire, &mut selected, &mut input, cx)?, Some(Ok(()))));
            assert_eq!(cx.original_work_units_spent() - work, wire.len() as u128 + 2);
            Ok(())
        }).unwrap();
        assert!(selected.is_none());
        let mut owner = ControlledRetirement::retain(input.take().unwrap());
        for _ in 0..128 {
            if owner.terminal_is_empty() { break; }
            caller.retirement_turn(STOCK, |cx| semio_plugin_abi::actor_input_receipt::retire_step(&mut owner, cx)).unwrap();
        }
        assert!(owner.terminal_is_empty());
        caller.retire(STOCK);
    }

    #[test]
    fn wake_poll_denies_short_sources_before_allocating() {
        let corpus = cases();
        let wire = corpus[0]["wire"].as_str().unwrap().as_bytes();
        let limits = JsonReadLimits { maximum_bytes: wire.len() as u64, maximum_allocation_bytes: EVENT_BYTES, maximum_depth: REQUIRED_DEPTH, maximum_items: REQUIRED_ITEMS };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(957), Generation(2), STOCK, || Some(1), 1_000_000, 100_000);
        caller.audit_heap();
        assert!(select(JsonReadLimits { maximum_allocation_bytes: EVENT_BYTES - 1, ..limits }).is_none());
        assert!(select(JsonReadLimits { maximum_items: REQUIRED_ITEMS - 1, ..limits }).is_none());
        assert!(select(JsonReadLimits { maximum_depth: REQUIRED_DEPTH - 1, ..limits }).is_none());
        for (grant, limits) in [
            (RetainedCloneGrant { maximum_items: 1, ..STOCK }, limits),
            (RetainedCloneGrant { maximum_capacity_bytes: EVENT_BYTES - 1, ..STOCK }, limits),
            (RetainedCloneGrant { maximum_release_bytes: EVENT_BYTES - 1, ..STOCK }, limits),
            (RetainedCloneGrant { maximum_depth: REQUIRED_DEPTH - 1, ..STOCK }, limits),
            (STOCK, JsonReadLimits { maximum_bytes: limits.maximum_bytes - 1, ..limits }),
        ] {
            let mut selected = select(limits);
            let mut input = None;
            caller.bare_turn(grant, |cx| {
                let before = (cx.retained_progress(), cx.original_work_units_spent());
                assert!(advance(wire, &mut selected, &mut input, cx)?.is_none());
                assert_eq!((cx.retained_progress(), cx.original_work_units_spent()), before);
                Ok(())
            }).unwrap();
            assert!(input.is_none());
            assert_eq!(selected, select(limits));
        }
        caller.retire(STOCK);
    }

    #[test]
    fn wake_poll_declines_every_non_canonical_row_without_a_partial_input() {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(960), Generation(2), STOCK, || Some(1), 1_000_000, 100_000);
        caller.audit_heap();
        for row in cases().as_array().unwrap().iter().filter(|row| !row["canonical"].as_bool().unwrap()) {
            let wire = row["wire"].as_str().unwrap().as_bytes();
            let mut selected = Some(u64::MAX);
            let mut input = None;
            caller.bare_turn(STOCK, |cx| {
                assert!(advance(wire, &mut selected, &mut input, cx)?.is_none(), "{}", row["name"]);
                Ok(())
            }).unwrap();
            assert!(input.is_none(), "{}", row["name"]);
        }
        caller.retire(STOCK);
    }
}
