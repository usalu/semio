//! 📄️ A canonical Poll carrying one command page builds its typed page inline from the current authenticated wire.
use super::{ActorInput, OriginalTurnFailure, RetainedCloneProgress, StepContext, ValueError, ValueRefusalKind, poll_wire};
use semio_framework::kernel::{COMMAND_PAGE_MAXIMUM_BYTES, CommandPageCursor, FixedCommandPage};
use semio_framework_pack_json::JsonReadLimits;
use semio_plugin_abi::owned_abi::{OwnedCorePollLimits, PollInput};
use std::mem::size_of;

const PREFIX: &[u8] = br#"{"Poll":{"events":[],"command_page":[{"owner":"#;
const FIELDS: [&[u8]; 10] = [br#""generation":"#, br#""commandIndex":"#, br#""commandCount":"#, br#""instance":"#, br#""seq":"#, br#""kind":"#, br#""pageIndex":"#, br#""pageCount":"#, br#""itemCount":"#, br#""metadata":"#];
const PAGE: &[u8] = br#",["#;
const TAIL: &[u8] = br#"],"cold_pair_page":null,"limits":["#;
const CURSOR_FIELDS: u64 = 11;
const REQUIRED_DEPTH: usize = 4;
const REQUIRED_ITEMS: u64 = CURSOR_FIELDS + COMMAND_PAGE_MAXIMUM_BYTES as u64 + OwnedCorePollLimits::ARITY as u64 + 2;
const MAXIMUM_BYTES: usize = PREFIX.len() + 10 * 22 + 120 + PAGE.len() + 4 * COMMAND_PAGE_MAXIMUM_BYTES + TAIL.len() + 21 * OwnedCorePollLimits::ARITY + 4;

pub const fn select(limits: JsonReadLimits) -> Option<u64> {
    if limits.maximum_depth >= REQUIRED_DEPTH && limits.maximum_items >= REQUIRED_ITEMS && limits.maximum_allocation_bytes >= COMMAND_PAGE_MAXIMUM_BYTES {
        Some(limits.maximum_bytes)
    } else {
        None
    }
}

fn field<T: TryFrom<u64>>(rest: &mut &[u8], key: &[u8], end: u8) -> Option<T> {
    poll_wire::take(rest, key)?;
    T::try_from(poll_wire::uint(rest, end)?).ok()
}

fn cursor(rest: &mut &[u8]) -> Option<CommandPageCursor> {
    let owner = poll_wire::uint(rest, b',')?;
    Some(CommandPageCursor {
        owner,
        generation: field(rest, FIELDS[0], b',')?,
        command_index: field(rest, FIELDS[1], b',')?,
        command_count: field(rest, FIELDS[2], b',')?,
        instance: field(rest, FIELDS[3], b',')?,
        seq: field(rest, FIELDS[4], b',')?,
        kind: field(rest, FIELDS[5], b',')?,
        page_index: field(rest, FIELDS[6], b',')?,
        page_count: field(rest, FIELDS[7], b',')?,
        item_count: field(rest, FIELDS[8], b',')?,
        metadata: field(rest, FIELDS[9], b'}')?,
    })
}

fn page(rest: &mut &[u8], bytes: &mut [u8; COMMAND_PAGE_MAXIMUM_BYTES]) -> Option<usize> {
    if rest.first() == Some(&b']') {
        *rest = &rest[1..];
        return Some(0);
    }
    for length in 0..COMMAND_PAGE_MAXIMUM_BYTES {
        let (value, end) = poll_wire::uint_of(rest, b",]")?;
        bytes[length] = u8::try_from(value).ok()?;
        if end == b']' { return Some(length + 1); }
    }
    None
}

fn decode(rest: &mut &[u8], bytes: &mut [u8; COMMAND_PAGE_MAXIMUM_BYTES]) -> Option<(CommandPageCursor, usize, OwnedCorePollLimits)> {
    poll_wire::take(rest, PREFIX)?;
    let cursor = cursor(rest)?;
    poll_wire::take(rest, PAGE)?;
    let length = page(rest, bytes)?;
    poll_wire::take(rest, TAIL)?;
    Some((cursor, length, poll_wire::limits(rest)?))
}

/// ▶️ Answers `None` while the source cannot fund the exact canonical shape, so the generic decoder keeps the wire.
pub fn advance(wire: &[u8], remaining: &mut Option<u64>, out: &mut Option<ActorInput>, cx: &mut StepContext<'_>) -> Result<Option<Result<(), ValueError>>, OriginalTurnFailure> {
    let Some(maximum_bytes) = *remaining else { return Ok(None); };
    let grant = cx.retained_grant();
    let state_bytes = size_of::<Option<u64>>();
    let progress = RetainedCloneProgress {
        copied_items: 2,
        copied_bytes: state_bytes + size_of::<Option<ActorInput>>() + COMMAND_PAGE_MAXIMUM_BYTES,
        retained_capacity_bytes: COMMAND_PAGE_MAXIMUM_BYTES,
        ..Default::default()
    };
    if wire.len() <= PREFIX.len() || wire.len() > MAXIMUM_BYTES || wire.len() as u64 > maximum_bytes
        || cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < wire.len() as u64 + 2
        || grant.maximum_depth < REQUIRED_DEPTH || grant.maximum_release_bytes < COMMAND_PAGE_MAXIMUM_BYTES || !progress.fits(grant)
    {
        return Ok(None);
    }
    cx.retained_progress().checked_add(progress)?;
    let mut rest = wire;
    let mut bytes = [0; COMMAND_PAGE_MAXIMUM_BYTES];
    let decoded = decode(&mut rest, &mut bytes);
    cx.consume_fuel((wire.len() - rest.len()) as u64 + 1);
    if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
    let Some((cursor, length, limits)) = decoded else {
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: state_bytes, ..Default::default() })?;
        *remaining = None;
        return Ok(None);
    };
    cx.consume_fuel(1);
    let page = match FixedCommandPage::try_copy_from(&bytes[..length]) {
        Ok(page) => page,
        Err(_) => return Ok(Some(Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "command page allocation failed")))),
    };
    *remaining = None;
    *out = Some(ActorInput::Poll(PollInput { events: Vec::new(), command_page: Some((cursor, page)), cold_pair_page: None, limits }));
    cx.consume_retained(progress)?;
    Ok(Some(Ok(())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId};
    use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
    use semio_framework_value::RetainedCloneGrant;

    fn cases() -> serde_json::Value {
        serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🥒️wake-and-command-page-poll/🧫️command-page-poll.json")).unwrap()
    }

    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 10_000, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };

    #[test]
    fn canonical_command_page_poll_matches_the_serde_actor_wire() {
        for row in cases().as_array().unwrap() {
            let name = row["name"].as_str().unwrap();
            let mut wire = row["wire"].as_str().unwrap().as_bytes();
            let reference = serde_json::from_slice::<ActorInput>(wire);
            assert_eq!(reference.is_ok(), row["valid"].as_bool().unwrap(), "{name}");
            let mut bytes = [0; COMMAND_PAGE_MAXIMUM_BYTES];
            let parsed = decode(&mut wire, &mut bytes);
            assert_eq!(parsed.is_some(), row["canonical"].as_bool().unwrap(), "{name}");
            if let Some((cursor, length, limits)) = parsed {
                let ActorInput::Poll(expected) = reference.unwrap() else { panic!("{name}: expected Poll"); };
                let (expected_cursor, expected_page) = expected.command_page.as_ref().expect(name);
                assert_eq!((&cursor, &bytes[..length], limits), (expected_cursor, expected_page.as_slice(), expected.limits), "{name}");
                assert!(expected.events.is_empty() && expected.cold_pair_page.is_none(), "{name}");
            }
        }
    }

    #[test]
    fn command_page_poll_spends_one_unit_per_wire_byte_and_retires_its_page() {
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        for row in cases().as_array().unwrap().iter().filter(|row| row["canonical"].as_bool().unwrap()) {
            let name = row["name"].as_str().unwrap();
            let wire = row["wire"].as_str().unwrap().as_bytes();
            let mut selected = Some(wire.len() as u64);
            let mut input = None;
            let mut caller = OriginalJobFixtureCaller::admit(OperationId(958), Generation(2), STOCK, || Some(1), 1_000_000, 100_000);
            caller.audit_heap();
            caller.bare_turn(STOCK, |cx| {
                let work = cx.original_work_units_spent();
                assert!(matches!(advance(wire, &mut selected, &mut input, cx)?, Some(Ok(()))), "{name}");
                assert_eq!(cx.original_work_units_spent() - work, wire.len() as u128 + 2, "{name}");
                Ok(())
            }).unwrap();
            assert!(selected.is_none(), "{name}");
            let mut owner = ControlledRetirement::retain(input.take().unwrap());
            for _ in 0..128 {
                if owner.terminal_is_empty() { break; }
                caller.retirement_turn(STOCK, |cx| semio_plugin_abi::actor_input_receipt::retire_step(&mut owner, cx)).unwrap();
            }
            assert!(owner.terminal_is_empty(), "{name}");
            caller.retire(STOCK);
        }
    }

    #[test]
    fn command_page_poll_denies_short_sources_before_allocating() {
        let corpus = cases();
        let wire = corpus[1]["wire"].as_str().unwrap().as_bytes();
        let limits = JsonReadLimits { maximum_bytes: wire.len() as u64, maximum_allocation_bytes: COMMAND_PAGE_MAXIMUM_BYTES, maximum_depth: REQUIRED_DEPTH, maximum_items: REQUIRED_ITEMS };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(959), Generation(2), STOCK, || Some(1), 1_000_000, 100_000);
        caller.audit_heap();
        assert!(select(JsonReadLimits { maximum_allocation_bytes: COMMAND_PAGE_MAXIMUM_BYTES - 1, ..limits }).is_none());
        assert!(select(JsonReadLimits { maximum_items: REQUIRED_ITEMS - 1, ..limits }).is_none());
        assert!(select(JsonReadLimits { maximum_depth: REQUIRED_DEPTH - 1, ..limits }).is_none());
        for (grant, limits) in [
            (RetainedCloneGrant { maximum_items: 1, ..STOCK }, limits),
            (RetainedCloneGrant { maximum_capacity_bytes: COMMAND_PAGE_MAXIMUM_BYTES - 1, ..STOCK }, limits),
            (RetainedCloneGrant { maximum_release_bytes: COMMAND_PAGE_MAXIMUM_BYTES - 1, ..STOCK }, limits),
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
    fn command_page_poll_declines_every_non_canonical_row_without_a_partial_input() {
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
