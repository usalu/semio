//! 🌀️ A canonical Poll turn result is emitted as direct bytes: no generic receiver, no per-token quote, one exact allocation.
use super::{OriginalTurnFailure, StepContext, ValueError, ValueRefusalKind};
use semio_framework_kernel::{ActorInstanceLifecycleReceipt, ActorInstanceLifetime, ActorUiPatchReceipt, ColdDocumentPairCursor, ColdPairIngressStatus, CommandIngressStatus, CommandPageCursor, Effect, MessageEndpoint, RetainedTurnReceipt, TurnResult};
use semio_framework_kernel_identity::{RequestOutcome, TurnStatus};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
use semio_ui_contract::{Activity, UiPatch, UiPatchOp};
use std::mem::size_of;

const METADATA_BYTES: usize = size_of::<Option<Vec<u8>>>() + size_of::<u8>();

/// 🔢️ Where emitted bytes go: counted first so the one allocation is exact, then written.
trait Sink {
    fn put(&mut self, bytes: &[u8]);
}

struct Count(usize);
impl Sink for Count {
    fn put(&mut self, bytes: &[u8]) { self.0 += bytes.len(); }
}

struct Fill<'a>(&'a mut Vec<u8>);
impl Sink for Fill<'_> {
    fn put(&mut self, bytes: &[u8]) { self.0.extend_from_slice(bytes); }
}

fn uint<S: Sink>(sink: &mut S, mut value: u64) {
    let mut digits = [0u8; 20];
    let mut at = digits.len();
    loop {
        at -= 1;
        digits[at] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 { break; }
    }
    sink.put(&digits[at..]);
}

fn quoted<S: Sink>(sink: &mut S, value: u64) {
    sink.put(b"\"");
    uint(sink, value);
    sink.put(b"\"");
}

fn boolean<S: Sink>(sink: &mut S, value: bool) { sink.put(if value { b"true" } else { b"false" }); }

fn text<S: Sink>(sink: &mut S, value: &str) {
    sink.put(b"\"");
    let bytes = value.as_bytes();
    let mut start = 0;
    for (at, &byte) in bytes.iter().enumerate() {
        let escape: &[u8] = match byte {
            b'"' => b"\\\"",
            b'\\' => b"\\\\",
            0x08 => b"\\b",
            0x09 => b"\\t",
            0x0a => b"\\n",
            0x0c => b"\\f",
            0x0d => b"\\r",
            0..=0x1f => &[b'\\', b'u', b'0', b'0', b"0123456789abcdef"[usize::from(byte >> 4)], b"0123456789abcdef"[usize::from(byte & 15)]],
            _ => continue,
        };
        sink.put(&bytes[start..at]);
        sink.put(escape);
        start = at + 1;
    }
    sink.put(&bytes[start..]);
    sink.put(b"\"");
}

fn bytes<S: Sink>(sink: &mut S, value: &[u8]) {
    sink.put(b"[");
    for (at, &byte) in value.iter().enumerate() {
        if at != 0 { sink.put(b","); }
        let digits = [b'0' + byte / 100, b'0' + byte / 10 % 10, b'0' + byte % 10];
        sink.put(&digits[usize::from(byte < 100) + usize::from(byte < 10)..]);
    }
    sink.put(b"]");
}

/// 🔠️ A byte field the host receives in bulk: one canonical base64 text.
fn octets<S: Sink>(sink: &mut S, value: &[u8]) {
    sink.put(b"\"");
    for group in value.chunks(3) {
        sink.put(&semio_framework_value::bytes::base64_word(group));
    }
    sink.put(b"\"");
}

fn fields<S: Sink>(sink: &mut S, rows: &[(&str, u64)]) {
    for (at, (key, value)) in rows.iter().enumerate() {
        sink.put(if at == 0 { b"{" } else { b"," });
        sink.put(key.as_bytes());
        uint(sink, *value);
    }
    sink.put(b"}");
}

fn grant<S: Sink>(sink: &mut S, value: &RetainedCloneGrant) {
    fields(sink, &[(r#""maximumItems":"#, value.maximum_items as u64), (r#""maximumCopyBytes":"#, value.maximum_copy_bytes as u64), (r#""maximumCapacityBytes":"#, value.maximum_capacity_bytes as u64), (r#""maximumReleaseBytes":"#, value.maximum_release_bytes as u64), (r#""maximumDepth":"#, value.maximum_depth as u64)]);
}

fn progress<S: Sink>(sink: &mut S, value: &RetainedCloneProgress) {
    fields(sink, &[(r#""copiedItems":"#, value.copied_items as u64), (r#""copiedBytes":"#, value.copied_bytes as u64), (r#""retainedCapacityBytes":"#, value.retained_capacity_bytes as u64), (r#""releasedBytes":"#, value.released_bytes as u64)]);
}

fn receipt<S: Sink>(sink: &mut S, value: &RetainedTurnReceipt) {
    let input = &value.input;
    sink.put(br#"{"input":{"operation":"#);
    uint(sink, input.operation);
    sink.put(br#","generation":"#);
    uint(sink, input.generation);
    sink.put(br#","epoch":"#);
    uint(sink, input.epoch);
    sink.put(br#","work":"#);
    fields(sink, &[(r#""clockBinding":"#, input.work.clock_binding), (r#""absoluteDeadlineUs":"#, input.work.absolute_deadline_us), (r#""fuel":"#, input.work.fuel)]);
    sink.put(br#","grant":"#);
    grant(sink, &input.grant);
    sink.put(br#"},"spent":"#);
    progress(sink, &value.spent);
    sink.put(br#","workUnitsSpent":"#);
    uint(sink, value.work_units_spent);
    sink.put(br#","remaining":"#);
    grant(sink, &value.remaining);
    sink.put(br#","remainingFuel":"#);
    uint(sink, value.remaining_fuel);
    sink.put(b"}");
}

fn lifetime<S: Sink>(sink: &mut S, value: &ActorInstanceLifetime) {
    sink.put(br#"{"activationGeneration":"#);
    quoted(sink, value.activation_generation);
    sink.put(br#","instanceId":"#);
    uint(sink, u64::from(value.instance_id));
    sink.put(br#","guestLifetime":"#);
    quoted(sink, value.guest_lifetime);
    sink.put(b"}");
}

fn lifecycle<S: Sink>(sink: &mut S, value: &ActorInstanceLifecycleReceipt) {
    let (kind, life, request, close) = match value {
        ActorInstanceLifecycleReceipt::Captured { lifetime, request_sequence } => (&br#"{"kind":"captured""#[..], lifetime, request_sequence, None),
        ActorInstanceLifecycleReceipt::Accepted { lifetime, request_sequence, close_generation } => (&br#"{"kind":"accepted""#[..], lifetime, request_sequence, Some(close_generation)),
        ActorInstanceLifecycleReceipt::Retired { lifetime, request_sequence, close_generation } => (&br#"{"kind":"retired""#[..], lifetime, request_sequence, Some(close_generation)),
    };
    sink.put(kind);
    sink.put(br#","lifetime":"#);
    lifetime(sink, life);
    sink.put(br#","requestSequence":"#);
    quoted(sink, *request);
    if let Some(close) = close {
        sink.put(br#","closeGeneration":"#);
        quoted(sink, *close);
    }
    sink.put(b"}");
}

fn patch_receipt<S: Sink>(sink: &mut S, value: &ActorUiPatchReceipt) {
    sink.put(br#"{"lifetime":"#);
    lifetime(sink, &value.lifetime);
    sink.put(br#","patchSequence":"#);
    quoted(sink, value.patch_sequence);
    sink.put(b"}");
}

fn command_cursor<S: Sink>(sink: &mut S, value: &CommandPageCursor) {
    fields(sink, &[(r#""owner":"#, value.owner), (r#""generation":"#, value.generation), (r#""commandIndex":"#, u64::from(value.command_index)), (r#""commandCount":"#, u64::from(value.command_count)), (r#""instance":"#, u64::from(value.instance)), (r#""seq":"#, value.seq), (r#""kind":"#, u64::from(value.kind)), (r#""pageIndex":"#, u64::from(value.page_index)), (r#""pageCount":"#, u64::from(value.page_count)), (r#""itemCount":"#, u64::from(value.item_count)), (r#""metadata":"#, u64::from(value.metadata))]);
}

fn cold_cursor<S: Sink>(sink: &mut S, value: &ColdDocumentPairCursor) {
    sink.put(br#"{"lifetime":"#);
    lifetime(sink, &value.lifetime);
    sink.put(br#","transferGeneration":"#);
    uint(sink, value.transfer_generation);
    sink.put(br#","pageIndex":"#);
    uint(sink, u64::from(value.page_index));
    sink.put(br#","pageCount":"#);
    uint(sink, u64::from(value.page_count));
    sink.put(b"}");
}

fn command_ingress<S: Sink>(sink: &mut S, value: &CommandIngressStatus) -> Option<()> {
    let (name, cursor) = match value {
        CommandIngressStatus::Idle => return Some(sink.put(br#""idle""#)),
        CommandIngressStatus::PageAccepted(cursor) => (&br#"{"pageAccepted":"#[..], cursor),
        CommandIngressStatus::Backpressure(cursor) => (&br#"{"backpressure":"#[..], cursor),
        CommandIngressStatus::CommandPending(cursor) => (&br#"{"commandPending":"#[..], cursor),
        CommandIngressStatus::CommandComplete(cursor) => (&br#"{"commandComplete":"#[..], cursor),
        CommandIngressStatus::Fault { cursor, fault } => {
            sink.put(br#"{"fault":{"cursor":"#);
            command_cursor(sink, cursor);
            sink.put(br#","fault":"#);
            bytes(sink, fault);
            return Some(sink.put(b"}}"));
        }
        CommandIngressStatus::WindowSelectionAck(_) | CommandIngressStatus::MountedDownloadAck(_) | CommandIngressStatus::OriginalMediaAck(_) | CommandIngressStatus::NaturalSourceAck(_) => return None,
    };
    sink.put(name);
    command_cursor(sink, cursor);
    Some(sink.put(b"}"))
}

fn cold_ingress<S: Sink>(sink: &mut S, value: &ColdPairIngressStatus) -> Option<()> {
    let (name, cursor) = match value {
        ColdPairIngressStatus::Idle => return Some(sink.put(br#""idle""#)),
        ColdPairIngressStatus::PageAccepted(cursor) => (&br#"{"pageAccepted":"#[..], cursor),
        ColdPairIngressStatus::Backpressure(cursor) => (&br#"{"backpressure":"#[..], cursor),
        ColdPairIngressStatus::Loading(cursor) => (&br#"{"loading":"#[..], cursor),
        ColdPairIngressStatus::Fault { cursor, fault } => {
            sink.put(br#"{"fault":{"cursor":"#);
            cold_cursor(sink, cursor);
            sink.put(br#","fault":"#);
            bytes(sink, fault);
            return Some(sink.put(b"}}"));
        }
        ColdPairIngressStatus::Applied(_) => return None,
    };
    sink.put(name);
    cold_cursor(sink, cursor);
    Some(sink.put(b"}"))
}

fn status<S: Sink>(sink: &mut S, value: &TurnStatus) -> Option<()> {
    match value {
        TurnStatus::Idle => sink.put(br#""idle""#),
        TurnStatus::MoreWork => sink.put(br#""moreWork""#),
        TurnStatus::Faulted(fault) => {
            sink.put(br#"{"faulted":"#);
            bytes(sink, fault);
            sink.put(b"}");
        }
        TurnStatus::CheckpointReady { .. } => return None,
    }
    Some(())
}

fn named<S: Sink>(sink: &mut S, open: &[u8], key: &[u8], value: &str) {
    sink.put(open);
    sink.put(key);
    text(sink, value);
    sink.put(b"}}");
}

fn endpoint<S: Sink>(sink: &mut S, value: &MessageEndpoint) {
    match value {
        MessageEndpoint::Shell { instance } => named(sink, br#"{"shell":{"#, br#""instance":"#, &instance.0),
        MessageEndpoint::Backbone { uri } => named(sink, br#"{"backbone":{"#, br#""uri":"#, uri),
        MessageEndpoint::PluginInstance { id } => named(sink, br#"{"pluginInstance":{"#, br#""id":"#, &id.0),
        MessageEndpoint::Extension { id } => named(sink, br#"{"extension":{"#, br#""id":"#, id),
        MessageEndpoint::Topic { name } => named(sink, br#"{"topic":{"#, br#""name":"#, name),
    }
}

fn effect<S: Sink>(sink: &mut S, value: &Effect) -> Option<()> {
    match value {
        Effect::Notify { message } => named(sink, br#"{"notify":{"#, br#""message":"#, message),
        Effect::Navigate { uri } => named(sink, br#"{"navigate":{"#, br#""uri":"#, uri),
        Effect::Subscribe { topic } => named(sink, br#"{"subscribe":{"#, br#""topic":"#, topic),
        Effect::Unsubscribe { topic } => named(sink, br#"{"unsubscribe":{"#, br#""topic":"#, topic),
        Effect::RequestSync => sink.put(br#""requestSync""#),
        Effect::SendMessage { target, payload, origin } => {
            sink.put(br#"{"sendMessage":{"target":"#);
            endpoint(sink, target);
            sink.put(br#","payload":"#);
            octets(sink, payload);
            sink.put(br#","origin":"#);
            if let Some(origin) = origin {
                sink.put(br#"{"operation":""#);
                uint(sink, origin.operation);
                sink.put(br#"","admissionGeneration":""#);
                uint(sink, origin.admission_generation);
                sink.put(br#"","disposition":"#);
                sink.put(match origin.disposition { semio_framework_kernel::BackboneEffectDisposition::Message => br#""message""#, semio_framework_kernel::BackboneEffectDisposition::Drained => br#""drained""# });
                sink.put(b"}");
            } else { sink.put(b"null"); }
            sink.put(b"}}");
        }
        Effect::PublishEvent { topic, payload } => {
            sink.put(br#"{"publishEvent":{"topic":"#);
            text(sink, topic);
            sink.put(br#","payload":"#);
            bytes(sink, payload);
            sink.put(b"}}");
        }
        Effect::SetTimer { id, after_ms, repeat } => {
            sink.put(br#"{"setTimer":{"id":"#);
            uint(sink, *id);
            sink.put(br#","afterMs":"#);
            uint(sink, *after_ms);
            sink.put(br#","repeat":"#);
            boolean(sink, *repeat);
            sink.put(b"}}");
        }
        Effect::CancelJob { job } => {
            sink.put(br#"{"cancelJob":{"job":"#);
            uint(sink, *job);
            sink.put(b"}}");
        }
        Effect::Respond { req, result } => {
            sink.put(br#"{"respond":{"req":"#);
            uint(sink, req.0);
            let (open, body) = match result {
                RequestOutcome::Ok(body) => (&br#","result":{"ok":"#[..], body),
                RequestOutcome::Err(body) => (&br#","result":{"err":"#[..], body),
            };
            sink.put(open);
            bytes(sink, body);
            sink.put(b"}}}");
        }
        _ => return None,
    }
    Some(())
}

fn ui_patches<'a, S: Sink>(sink: &mut S, patches: impl Iterator<Item = &'a UiPatch>) -> Option<()> {
    sink.put(b"[");
    for (at, patch) in patches.enumerate() {
        if at != 0 { sink.put(b","); }
        sink.put(br#"{"surface":"#);
        text(sink, patch.surface.0.as_str());
        sink.put(br#","baseRevision":"#);
        uint(sink, patch.base_revision.0);
        sink.put(br#","revision":"#);
        uint(sink, patch.revision.0);
        sink.put(br#","ops":["#);
        for (at, op) in patch.ops.iter().enumerate() {
            if at != 0 { sink.put(b","); }
            match op {
                UiPatchOp::SetRoot { id } => {
                    sink.put(br#"{"type":"setRoot","id":"#);
                    uint(sink, id.0);
                }
                UiPatchOp::Remove { id } => {
                    sink.put(br#"{"type":"remove","id":"#);
                    uint(sink, id.0);
                }
                UiPatchOp::SetActivity { id, activity, disabled } => {
                    sink.put(br#"{"type":"setActivity","id":"#);
                    uint(sink, id.0);
                    sink.put(match activity {
                        Activity::Waiting => &br#","activity":"waiting","disabled":"#[..],
                        Activity::Loading => &br#","activity":"loading","disabled":"#[..],
                        Activity::Idle => &br#","activity":"idle","disabled":"#[..],
                        Activity::Finished => &br#","activity":"finished","disabled":"#[..],
                    });
                    boolean(sink, *disabled);
                }
                _ => return None,
            }
            sink.put(b"}");
        }
        sink.put(b"]}");
    }
    sink.put(b"]");
    Some(())
}

fn turn<S: Sink>(sink: &mut S, value: &TurnResult) -> Option<()> {
    if !value.presence.is_empty() { return None; }
    sink.put(br#"{"Ok":{"retainedReceipt":"#);
    receipt(sink, &value.retained_receipt);
    sink.put(br#","uiPatches":"#);
    ui_patches(sink, value.ui_patches.iter())?;
    sink.put(br#","effects":["#);
    for (at, item) in value.effects.iter().enumerate() {
        if at != 0 { sink.put(b","); }
        effect(sink, item)?;
    }
    sink.put(b"]");
    if let Some(wake) = value.next_wake {
        sink.put(br#","nextWake":"#);
        uint(sink, wake);
    }
    sink.put(br#","status":"#);
    status(sink, &value.status)?;
    sink.put(br#","fuelUsed":"#);
    uint(sink, value.fuel_used);
    sink.put(br#","commandIngress":"#);
    command_ingress(sink, &value.command_ingress)?;
    sink.put(br#","coldPairIngress":"#);
    cold_ingress(sink, &value.cold_pair_ingress)?;
    sink.put(br#","lifecycleReceipt":"#);
    match &value.lifecycle_receipt {
        Some(item) => lifecycle(sink, item),
        None => sink.put(b"null"),
    }
    sink.put(br#","uiPatchReceipt":"#);
    match &value.ui_patch_receipt {
        Some(item) => patch_receipt(sink, item),
        None => sink.put(b"null"),
    }
    sink.put(b"}}");
    Some(())
}

/// 📏️ The exact canonical byte length of the wire, or `None` while the result has a shape only the generic encoder writes.
fn measure(value: &TurnResult) -> Option<usize> {
    let mut count = Count(0);
    turn(&mut count, value)?;
    Some(count.0)
}

/// 🔤️ The canonical wire in one exact allocation: the same bytes the generic encoder writes, or `None` for a shape it alone writes.
#[cfg(test)]
pub fn encode(value: &TurnResult) -> Option<Vec<u8>> {
    let length = measure(value)?;
    let mut output = Vec::new();
    output.try_reserve_exact(length).ok()?;
    turn(&mut Fill(&mut output), value)?;
    Some(output)
}

/// 🚦️ What one funded attempt at the canonical wire did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inline {
    /// 🛤️ The result has a shape only the generic encoder writes, or no funding of this Source can ever pay the wire: the generic encoder keeps it.
    Declined,
    /// ⏳️ This turn cannot pay the wire yet; nothing was spent and a later turn retries.
    Pending,
    /// ✅️ The whole wire is retained in one exact allocation.
    Ready,
}

/// ▶️ One funded turn pays one unit per output byte plus two, and the one exact allocation.
pub fn advance(value: &TurnResult, output: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<Inline, OriginalTurnFailure> {
    let Some(length) = measure(value) else { return Ok(Inline::Declined); };
    let need = length as u64 + 2;
    let planned = RetainedCloneProgress { copied_items: 1, copied_bytes: METADATA_BYTES, retained_capacity_bytes: length, ..Default::default() };
    let total = cx.original_total_retained_grant();
    if length > total.maximum_capacity_bytes || total.maximum_depth == 0 || !planned.fits(total) || cx.original_total_fuel_remaining() < need {
        return Ok(Inline::Declined);
    }
    let grant = cx.retained_grant();
    if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < need || grant.maximum_depth == 0 || !planned.fits(grant) {
        return Ok(Inline::Pending);
    }
    cx.retained_progress().checked_add(planned)?;
    let mut buffer = Vec::new();
    if buffer.try_reserve_exact(length).is_err() {
        return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "turn output allocation failed").into());
    }
    turn(&mut Fill(&mut buffer), value);
    let capacity = buffer.capacity();
    *output = Some(buffer);
    cx.consume_fuel(need);
    cx.consume_retained(RetainedCloneProgress { retained_capacity_bytes: capacity, ..planned })?;
    Ok(Inline::Ready)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::OriginalTurnOutput;
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};

    const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 128 };

    fn clock() -> Option<u64> { Some(100) }

    fn cases() -> Vec<serde_json::Value> {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️turn-result.json")).unwrap();
        fixture["cases"].as_array().unwrap().clone()
    }

    struct Run { wire: Vec<u8>, turns: usize, work: u64, receipt: RetainedCloneProgress }

    fn drive(mut output: OriginalTurnOutput, turn: TurnResult, grant: RetainedCloneGrant) -> Run {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(71), Generation(3), GRANT, clock, 1_000_000, 1_000_000);
        let (mut incoming, mut epoch) = (Some(turn), 0);
        for _ in 0..256 {
            epoch += 1;
            if caller.turn(GRANT, |cx| { cx.bind_original_source_epoch(epoch)?; output.capture_step(cx, |_| Ok::<_, OriginalTurnFailure>(incoming.take().unwrap())) }).unwrap() { break; }
        }
        let (mut turns, mut work, mut total) = (0, 0, RetainedCloneProgress::default());
        for _ in 0..10_000 {
            epoch += 1;
            turns += 1;
            let ((done, spent), heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| {
                cx.bind_original_source_epoch(epoch)?;
                let before = cx.fuel_remaining();
                Ok((output.encode_batch_step(cx)?, before - cx.fuel_remaining()))
            }).unwrap());
            let receipt = caller.receipt();
            assert_eq!((heap.requested_bytes, heap.released_bytes), (receipt.retained_capacity_bytes, receipt.released_bytes));
            total = total.checked_add(receipt).unwrap();
            work += spent;
            if done { break; }
        }
        let wire = output.encoded().expect("encoded wire").to_vec();
        caller.cancel().cancel_now();
        for _ in 0..10_000 {
            epoch += 1;
            if caller.turn(GRANT, |cx| { cx.bind_original_source_epoch(epoch)?; cx.with_original_retirement(|cx| output.close_batch_step(cx)) }).unwrap() { break; }
        }
        assert!(output.is_empty());
        caller.retire(GRANT);
        Run { wire, turns, work, receipt: total }
    }

    fn decode(row: &serde_json::Value) -> TurnResult { serde_json::from_value(row["input"].clone()).unwrap() }

    #[test]
    fn a_send_message_payload_is_one_base64_text_and_an_array_of_numbers_is_refused() {
        let wire = serde_json::json!({ "sendMessage": { "target": { "shell": { "instance": "7" } }, "payload": "AQID/w==", "origin": null } });
        let effect: Effect = serde_json::from_value(wire.clone()).expect("base64 text");
        assert!(matches!(&effect, Effect::SendMessage { payload, .. } if payload == &[1, 2, 3, 255]));
        assert_eq!(serde_json::to_value(&effect).expect("wire"), wire);
        let mut array = wire;
        array["sendMessage"]["payload"] = serde_json::json!([1, 2, 3, 255]);
        assert!(serde_json::from_value::<Effect>(array).is_err());
    }

    #[test]
    fn scoped_backbone_origin_is_decimal_text_in_the_direct_writer() {
        let sample = Effect::SendMessage { target: MessageEndpoint::Backbone { uri: "actor://same".into() }, payload: vec![1, 2], origin: Some(semio_framework_kernel::BackboneEffectOrigin { operation: u64::MAX, admission_generation: 9_007_199_254_740_993, disposition: semio_framework_kernel::BackboneEffectDisposition::Message }) };
        let mut bytes = Vec::new();
        effect(&mut Fill(&mut bytes), &sample).unwrap();
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(), serde_json::to_value(&sample).unwrap());
    }

    #[test]
    fn the_inline_wire_equals_the_fixture_the_generic_encoder_and_serde_for_every_row() {
        let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
        for row in cases() {
            let (name, expected) = (row["name"].as_str().unwrap(), row["expected"].as_str().unwrap().as_bytes());
            let turn = decode(&row);
            assert_eq!(encode(&turn).as_deref(), row["inline"].as_bool().unwrap().then_some(expected), "{name}: inline encoder");
            if row["serde"].as_bool().unwrap() { assert_eq!(serde_json::to_vec(&Ok::<_, ()>(&turn)).unwrap(), expected, "{name}: serde_json"); }
            assert_eq!(drive(OriginalTurnOutput::empty_generic(), decode(&row), GRANT).wire, expected, "{name}: generic encoder");
            assert_eq!(drive(OriginalTurnOutput::empty(), decode(&row), GRANT).wire, expected, "{name}: resident turn output");
        }
    }

    #[test]
    fn an_inline_turn_pays_one_unit_per_byte_in_one_exact_allocation_and_beats_the_generic_phases() {
        let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
        for row in cases().iter().filter(|row| row["inline"].as_bool().unwrap()) {
            let name = row["name"].as_str().unwrap();
            let length = row["expected"].as_str().unwrap().len();
            let inline = drive(OriginalTurnOutput::empty(), decode(row), GRANT);
            let generic = drive(OriginalTurnOutput::empty_generic(), decode(row), GRANT);
            assert_eq!((inline.turns, inline.work), (1, length as u64 + 2), "{name}");
            assert_eq!(inline.receipt.retained_capacity_bytes, length, "{name}: one exact allocation");
            let (spent, paid) = (&inline.receipt, &generic.receipt);
            assert!(spent.copied_items < paid.copied_items && spent.copied_bytes < paid.copied_bytes && spent.retained_capacity_bytes < paid.retained_capacity_bytes, "{name}: inline {spent:?} against generic {paid:?}");
        }
    }

    #[test]
    fn an_unfunded_turn_spends_nothing_and_the_next_funded_turn_writes_the_wire() {
        let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
        let row = cases().into_iter().find(|row| row["name"] == "document-load-failed-effect").unwrap();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(71), Generation(3), GRANT, clock, 1_000_000, 1_000_000);
        let (mut output, mut incoming, mut epoch) = (OriginalTurnOutput::empty(), Some(decode(&row)), 0);
        for _ in 0..256 {
            epoch += 1;
            if caller.turn(GRANT, |cx| { cx.bind_original_source_epoch(epoch)?; output.capture_step(cx, |_| Ok::<_, OriginalTurnFailure>(incoming.take().unwrap())) }).unwrap() { break; }
        }
        for starved in [RetainedCloneGrant { maximum_items: 0, ..GRANT }, RetainedCloneGrant { maximum_depth: 0, ..GRANT }] {
            epoch += 1;
            assert!(!caller.turn(starved, |cx| { cx.bind_original_source_epoch(epoch)?; output.encode_step(cx) }).unwrap());
            assert_eq!(caller.receipt(), RetainedCloneProgress::default());
            assert!(output.encoded().is_none());
        }
        epoch += 1;
        assert!(caller.turn(GRANT, |cx| { cx.bind_original_source_epoch(epoch)?; output.encode_step(cx) }).unwrap());
        assert_eq!(output.encoded().unwrap(), row["expected"].as_str().unwrap().as_bytes());
        caller.cancel().cancel_now();
        for _ in 0..10_000 {
            epoch += 1;
            if caller.turn(GRANT, |cx| { cx.bind_original_source_epoch(epoch)?; cx.with_original_retirement(|cx| output.close_batch_step(cx)) }).unwrap() { break; }
        }
        assert!(output.is_empty());
        caller.retire(GRANT);
    }
}
