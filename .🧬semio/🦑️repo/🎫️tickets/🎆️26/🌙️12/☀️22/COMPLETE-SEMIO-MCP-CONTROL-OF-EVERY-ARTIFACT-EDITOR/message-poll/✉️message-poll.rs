//! ✉️ A canonical Poll carrying one Shell or Backbone message decodes its base64 payload in place, in bounded spans.
use super::{ActorInput, OriginalTurnFailure, RetainedCloneProgress, StepContext, ValueError, ValueRefusalKind, poll_wire};
use semio_framework::kernel::{Event, MessageEndpoint, PluginInstanceId};
use semio_framework_io_base64::decode_standard_quad;
use semio_framework_pack_json::JsonReadLimits;
use semio_plugin_abi::owned_abi::{OwnedCorePollLimits, PollInput};
use std::mem::size_of;

const PREFIX: &[u8] = br#"{"Poll":{"events":[{"message":{"source":{"#;
const SHELL: &[u8] = br#""shell":{"instance":""#;
const BACKBONE: &[u8] = br#""backbone":{"uri":""#;
const PAYLOAD: &[u8] = br#"}},"payload":""#;
const TAIL: &[u8] = br#""}}],"command_page":null,"cold_pair_page":null,"limits":["#;
const REQUIRED_DEPTH: usize = 7;
const REQUIRED_ITEMS: u64 = OwnedCorePollLimits::ARITY as u64 + 4;
const NAME_MAXIMUM_BYTES: usize = 1024;
const TAIL_MAXIMUM_BYTES: usize = TAIL.len() + 21 * OwnedCorePollLimits::ARITY + 2;
const SPAN_BYTES: usize = 4096;
const EVENT_BYTES: usize = size_of::<Event>();

#[derive(Clone, Copy)]
struct Frame {
    backbone: bool,
    name_start: usize,
    name_end: usize,
    start: usize,
    end: usize,
    at: usize,
    limits: OwnedCorePollLimits,
}

enum Stage {
    Idle,
    Scan(Frame),
    Decode(Frame, Vec<Event>),
}

pub struct Receiving {
    selected: Option<(u64, usize)>,
    stage: Stage,
}

fn name(rest: &mut &[u8]) -> Option<usize> {
    let length = rest.iter().take(NAME_MAXIMUM_BYTES + 1).position(|byte| *byte == b'"' || *byte == b'\\' || *byte < 0x20)?;
    if rest[length] != b'"' { return None; }
    *rest = &rest[length + 1..];
    Some(length)
}

fn frame(wire: &[u8]) -> Option<Frame> {
    let mut rest = wire;
    poll_wire::take(&mut rest, PREFIX)?;
    let backbone = rest.starts_with(BACKBONE);
    poll_wire::take(&mut rest, if backbone { BACKBONE } else { SHELL })?;
    let name_start = wire.len() - rest.len();
    let name_end = name_start + name(&mut rest)?;
    poll_wire::take(&mut rest, PAYLOAD)?;
    let start = wire.len() - rest.len();
    let from = wire.len().saturating_sub(TAIL_MAXIMUM_BYTES).max(start);
    let end = from + wire[from..].windows(TAIL.len()).rposition(|window| window == TAIL)?;
    let limits = poll_wire::limits(&mut &wire[end + TAIL.len()..])?;
    ((end - start) % 4 == 0).then_some(Frame { backbone, name_start, name_end, start, end, at: start, limits })
}

fn alphabet(wire: &[u8], at: usize, stop: usize, end: usize) -> bool {
    wire[at..stop].iter().enumerate().all(|(offset, byte)| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/') || *byte == b'=' && at + offset + 2 >= end)
}

fn decoded_length(wire: &[u8], frame: &Frame) -> usize {
    let text = &wire[frame.start..frame.end];
    text.len() / 4 * 3 - text.iter().rev().take(2).filter(|byte| **byte == b'=').count()
}

fn refused(message: &'static str) -> Option<Result<(), ValueError>> {
    Some(Err(ValueError::literal(ValueRefusalKind::InvalidValue, message)))
}

impl Receiving {
    pub const fn new(limits: JsonReadLimits) -> Self {
        let selected = if limits.maximum_depth >= REQUIRED_DEPTH && limits.maximum_items >= REQUIRED_ITEMS { Some((limits.maximum_bytes, limits.maximum_allocation_bytes)) } else { None };
        Self { selected, stage: Stage::Idle }
    }

    pub const fn holds_partial(&self) -> bool {
        matches!(self.stage, Stage::Decode(..))
    }

    /// 🫴️ Hands a half-decoded message to the input owner, whose paid retirement releases it.
    pub fn take_partial(&mut self) -> Option<ActorInput> {
        match std::mem::replace(&mut self.stage, Stage::Idle) {
            Stage::Decode(frame, events) => Some(poll(events, frame.limits)),
            _ => None,
        }
    }
}

fn poll(events: Vec<Event>, limits: OwnedCorePollLimits) -> ActorInput {
    ActorInput::Poll(PollInput { events, command_page: None, cold_pair_page: None, limits })
}

/// ▶️ Answers `None` while the generic decoder keeps the wire; once a span is taken every later call continues it.
pub fn advance(wire: &[u8], state: &mut Receiving, out: &mut Option<ActorInput>, cx: &mut StepContext<'_>) -> Result<Option<Result<(), ValueError>>, OriginalTurnFailure> {
    if matches!(state.stage, Stage::Idle) {
        let Some((maximum_bytes, maximum_allocation_bytes)) = state.selected else { return Ok(None); };
        let header = PREFIX.len() + BACKBONE.len() + NAME_MAXIMUM_BYTES + PAYLOAD.len() + TAIL_MAXIMUM_BYTES;
        if !wire.starts_with(PREFIX) || wire.len() as u64 > maximum_bytes || cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < header.min(wire.len()) as u64 + 2 {
            return Ok(None);
        }
        let frame = frame(wire);
        cx.consume_fuel(frame.map_or(header.min(wire.len()), |frame| frame.start + wire.len() - frame.end) as u64 + 1);
        let grant = cx.retained_grant();
        let Some(frame) = frame.filter(|frame| {
            let largest = decoded_length(wire, frame).max(EVENT_BYTES);
            grant.maximum_depth >= REQUIRED_DEPTH && largest <= maximum_allocation_bytes && largest <= grant.maximum_capacity_bytes && largest <= grant.maximum_release_bytes
        }) else {
            state.selected = None;
            return Ok(None);
        };
        state.stage = Stage::Scan(frame);
    }
    if cx.should_yield() || cx.is_cancelled() { return Ok(Some(Ok(()))); }
    match &mut state.stage {
        Stage::Idle => unreachable!("an idle message receiver selected its frame above"),
        Stage::Scan(frame) => {
            let span = (frame.end - frame.at).min(SPAN_BYTES).min(cx.fuel_remaining().saturating_sub(1) as usize);
            let stop = frame.at + span;
            if !alphabet(wire, frame.at, stop, frame.end) {
                state.selected = None;
                state.stage = Stage::Idle;
                return Ok(None);
            }
            frame.at = stop;
            cx.consume_fuel(span as u64 + 1);
            if stop < frame.end { return Ok(Some(Ok(()))); }
            let frame = *frame;
            let name_length = frame.name_end - frame.name_start;
            let payload_length = decoded_length(wire, &frame);
            let progress = RetainedCloneProgress { copied_items: 3, copied_bytes: name_length + EVENT_BYTES, retained_capacity_bytes: name_length + EVENT_BYTES + payload_length, ..Default::default() };
            if !progress.fits(cx.retained_grant()) { return Ok(Some(Ok(()))); }
            let Ok(text) = std::str::from_utf8(&wire[frame.name_start..frame.name_end]) else { return Ok(refused("message source is not UTF-8")); };
            let (mut name, mut payload, mut events) = (String::new(), Vec::new(), Vec::new());
            if name.try_reserve_exact(name_length).is_err() || payload.try_reserve_exact(payload_length).is_err() || events.try_reserve_exact(1).is_err() {
                return Ok(Some(Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "message event allocation failed"))));
            }
            name.push_str(text);
            let source = if frame.backbone { MessageEndpoint::Backbone { uri: name } } else { MessageEndpoint::Shell { instance: PluginInstanceId(name) } };
            let retained_capacity_bytes = name_length + events.capacity() * EVENT_BYTES + payload.capacity();
            events.push(Event::Message { source, payload });
            state.stage = Stage::Decode(Frame { at: frame.start, ..frame }, events);
            cx.consume_retained(RetainedCloneProgress { retained_capacity_bytes, ..progress })?;
            Ok(Some(Ok(())))
        }
        Stage::Decode(frame, events) => {
            let grant = cx.retained_grant();
            let fuel = cx.fuel_remaining().saturating_sub(1).min(SPAN_BYTES as u64) as usize / 4;
            let quads = ((frame.end - frame.at) / 4).min(fuel).min(grant.maximum_copy_bytes / 3);
            if grant.maximum_items == 0 || quads == 0 && frame.at < frame.end { return Ok(Some(Ok(()))); }
            let Some(Event::Message { payload, .. }) = events.first_mut() else { unreachable!("a decoding message receiver holds its message"); };
            let before = payload.len();
            for _ in 0..quads {
                let quad = [wire[frame.at], wire[frame.at + 1], wire[frame.at + 2], wire[frame.at + 3]];
                let Ok((word, count)) = decode_standard_quad(quad, frame.at - frame.start, frame.at + 4 == frame.end) else { return Ok(refused("expected padded canonical base64 octets")); };
                if payload.len() + count > payload.capacity() { return Ok(refused("expected padded canonical base64 octets")); }
                payload.extend_from_slice(&word[..count]);
                frame.at += 4;
            }
            let copied_bytes = payload.len() - before;
            cx.consume_fuel(quads as u64 * 4 + 1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() })?;
            if frame.at == frame.end {
                *out = state.take_partial();
                state.selected = None;
            }
            Ok(Some(Ok(())))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId};
    use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
    use semio_framework_value::RetainedCloneGrant;

    fn cases() -> serde_json::Value {
        serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🥒️wake-and-command-page-poll/🧫️message-poll.json")).unwrap()
    }

    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 10_000, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    const LIMITS: JsonReadLimits = JsonReadLimits { maximum_bytes: 1 << 20, maximum_allocation_bytes: 1 << 20, maximum_depth: 64, maximum_items: 10_000 };

    #[test]
    fn canonical_message_poll_matches_the_independently_encoded_fixture() {
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(961), Generation(2), STOCK, || Some(1), 1_000_000, 100_000);
        caller.audit_heap();
        for row in cases().as_array().unwrap() {
            let name = row["name"].as_str().unwrap();
            let wire = row["wire"].as_str().unwrap().as_bytes();
            let mut state = Receiving::new(LIMITS);
            let mut input = None;
            let mut answer = Some(Ok(()));
            for _ in 0..64 {
                caller.bare_turn(STOCK, |cx| { answer = advance(wire, &mut state, &mut input, cx)?; Ok(()) }).unwrap();
                if input.is_some() || !matches!(answer, Some(Ok(()))) { break; }
            }
            assert_eq!(input.is_some(), row["canonical"].as_bool().unwrap(), "{name}");
            let Some(input) = input else { continue; };
            {
                let ActorInput::Poll(poll) = &input else { panic!("{name}: expected Poll"); };
                let [Event::Message { source, payload }] = poll.events.as_slice() else { panic!("{name}: expected one message"); };
                let actual = match source { MessageEndpoint::Shell { instance } => ("shell", instance.0.as_str()), MessageEndpoint::Backbone { uri } => ("backbone", uri.as_str()), _ => panic!("{name}: foreign endpoint") };
                assert_eq!(actual, (row["source"].as_str().unwrap(), row["name_of_source"].as_str().unwrap()), "{name}");
                let expected: Vec<u8> = row["payload"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
                assert_eq!(payload, &expected, "{name}");
            }
            let mut owner = ControlledRetirement::retain(input);
            for _ in 0..128 {
                if owner.terminal_is_empty() { break; }
                caller.retirement_turn(STOCK, |cx| semio_plugin_abi::actor_input_receipt::retire_step(&mut owner, cx)).unwrap();
            }
            assert!(owner.terminal_is_empty(), "{name}");
        }
        caller.retire(STOCK);
    }
}
