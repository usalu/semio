//! 📨️ Funds native Text invocation headers and quoted JSON before publishing.

use super::TextReadBinding;
use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedUtf8Buffer, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose};
use semio_plugin::ExtensionInvocation;
use std::mem::size_of;

const PREFIXES: [&str; 5] = [r#"","windowKindId":""#, r#"","generation":""#, r#"","revision":""#, r#"","handle":""#, r#"","cancellationId":""#];
const END: &str = "\"}";
const READ_START: &str = r#"{"kind":"readText","windowId":""#;
const CANCEL_START: &str = r#"{"kind":"readTextCancel","windowId":""#;
const DRAW_PLUGIN_ID: &str = "flow-extension-draw";
const FIELDS: usize = 6;
type Identity = [(usize, usize); FIELDS];

#[derive(Default, semio_framework_value::RetireOwned)]
struct Parts {
    extension: Option<String>,
    capability: Option<String>,
    action: Option<String>,
    request: Option<String>,
}

impl Parts {
    fn slot(&mut self, field: usize) -> &mut Option<String> {
        match field { 0 => &mut self.extension, 1 => &mut self.capability, 2 => &mut self.action, _ => &mut self.request }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Bind, Count, Start, Reserve, Write, Take, Done }

/// ✍️ Makes an original invocation one owned buffer and one escaped scalar at a time.
pub struct TextReadInvocationWork {
    identity: Option<Identity>,
    parts: Option<Parts>,
    buffer: Option<RetainedUtf8Buffer>,
    close: RetainedCloneClose,
    phase: Phase,
    cancel: bool,
    field: usize,
    piece: usize,
    byte: usize,
    length: usize,
}

fn escaped(value: char) -> ([u8; 6], usize) {
    let mut output = [0; 6];
    let length = match value {
        '"' | '\\' => { output[0] = b'\\'; output[1] = value as u8; 2 }
        value if value < ' ' => {
            const HEX: &[u8; 16] = b"0123456789abcdef";
            let byte = value as usize;
            output = [b'\\', b'u', b'0', b'0', HEX[byte >> 4], HEX[byte & 15]];
            6
        }
        value => value.encode_utf8(&mut output).len(),
    };
    (output, length)
}

impl TextReadInvocationWork {
    pub fn new(cancel: bool) -> Self {
        Self { identity: None, parts: Some(Parts::default()), buffer: None, close: Default::default(), phase: Phase::Bind, cancel, field: 0, piece: 0, byte: 0, length: 0 }
    }

    fn identity(binding: TextReadBinding<'_>) -> Identity {
        binding.fields().map(|value| (value.as_ptr() as usize, value.len()))
    }

    fn start(&self) -> &'static str { if self.cancel { CANCEL_START } else { READ_START } }

    fn capability(&self) -> &'static str { if self.cancel { "readTextCancel" } else { "readText" } }

    fn label(&self) -> &'static str {
        match self.field { 0 => DRAW_PLUGIN_ID, 1 => self.capability(), _ => "flowDrawTextResolve" }
    }

    fn current_piece<R>(&self, binding: TextReadBinding<'_>, use_piece: impl FnOnce(&str, usize) -> R) -> R {
        Self::at_piece(self.field, self.piece, self.byte, self.cancel, binding, use_piece)
    }

    fn at_piece<R>(
        field: usize, piece: usize, byte: usize, cancel: bool, binding: TextReadBinding<'_>, use_piece: impl FnOnce(&str, usize) -> R,
    ) -> R {
        if field < 3 {
            let label = match field { 0 => DRAW_PLUGIN_ID, 1 if cancel => "readTextCancel", 1 => "readText", _ => "flowDrawTextResolve" };
            return use_piece(label, 0);
        }
        if piece == 2 * FIELDS { return use_piece(END, 0); }
        if piece % 2 == 0 {
            let prefix = if piece == 0 { if cancel { CANCEL_START } else { READ_START } } else { PREFIXES[piece / 2 - 1] };
            return use_piece(prefix, 0);
        }
        let value = binding.fields()[piece / 2];
        let Some(scalar) = value[byte..].chars().next() else { return use_piece("", 0); };
        let (encoded, length) = escaped(scalar);
        use_piece(std::str::from_utf8(&encoded[..length]).expect("escaped JSON scalar is UTF-8"), scalar.len_utf8())
    }

    /// 📏️ Quotes the next physical transition and its bounded original work.
    pub fn demands(&self, binding: TextReadBinding<'_>) -> Result<(RetirementDemand, u64), ValueError> {
        if self.identity.is_some_and(|identity| identity != Self::identity(binding)) {
            return Err(ValueError::invariant("Text invocation changed its original request binding"));
        }
        let scalar = |copy_bytes| RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        let coordinates = 3 * size_of::<usize>() + size_of::<Phase>();
        match self.phase {
            Phase::Bind => Ok((scalar(size_of::<Option<Identity>>() + coordinates), 1)),
            Phase::Count => Ok((scalar(coordinates), 8)),
            Phase::Start => Ok((scalar(size_of::<Option<RetainedUtf8Buffer>>() + coordinates), 1)),
            Phase::Reserve => Ok((self.buffer.as_ref().unwrap().reserve_demand(), 1)),
            Phase::Write => self.current_piece(binding, |piece, _| {
                let mut demand = self.buffer.as_ref().unwrap().append_demand(piece, 0)?;
                demand.copy_bytes = demand.copy_bytes.saturating_sub(piece.chars().next().map_or(0, char::len_utf8)) + piece.len() + coordinates;
                Ok((demand, piece.len() as u64 + 8))
            }),
            Phase::Take if self.field < 4 => {
                let mut demand = self.buffer.as_ref().unwrap().take_demand()?;
                demand.copy_bytes += size_of::<Option<String>>() + size_of::<Option<RetainedUtf8Buffer>>() + coordinates;
                Ok((demand, 1))
            }
            Phase::Take => Ok((scalar(size_of::<Parts>() + size_of::<ExtensionInvocation>() + coordinates), 1)),
            Phase::Done => Ok((Default::default(), 0)),
        }
    }

    /// ⏱️ Advances one original allocation, escaped scalar or native ownership transfer.
    pub fn step(&mut self, binding: TextReadBinding<'_>, cx: &mut StepContext<'_>) -> Result<Option<ExtensionInvocation>, OriginalTurnFailure> {
        let (demand, work) = self.demands(binding)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "Text invocation was cancelled").into()); }
        if cx.should_yield() || cx.fuel_remaining() < work || !cx.retained_work_can_enter(demand) || self.phase == Phase::Done { return Ok(None); }
        let grant = cx.retained_grant();
        if self.phase == Phase::Reserve {
            let buffer = self.buffer.as_mut().unwrap();
            let Some((result, performed)) = cx.with_original_effect(grant, |_, effect| {
                if !effect.performed(work)? { return Ok(RetainedCloneProgress::default()); }
                let result = buffer.reserve(effect.grant());
                let progress = result.as_ref().copied().unwrap_or_else(|error| error.retained_progress());
                if progress.retained_capacity_bytes != 0 { *effect.actual() = Some(progress.retained_capacity_bytes); }
                result
            })? else { return Ok(None); };
            cx.consume_work(performed);
            let progress = result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
            cx.consume_retained(progress)?;
            if progress != Default::default() { self.phase = Phase::Write; }
            return Ok(None);
        }
        cx.consume_fuel(work);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        match self.phase {
            Phase::Bind => {
                self.identity = Some(Self::identity(binding));
                self.length = self.start().len() + PREFIXES.iter().map(|prefix| prefix.len()).sum::<usize>() + END.len();
                self.phase = Phase::Count;
            }
            Phase::Count => {
                if self.piece == FIELDS {
                    self.piece = 0;
                    self.byte = 0;
                    self.phase = Phase::Start;
                } else if let Some(value) = binding.fields()[self.piece][self.byte..].chars().next() {
                    self.length = self.length.checked_add(escaped(value).1).ok_or_else(|| ValueError::invariant("Text invocation JSON exceeds its addressable extent"))?;
                    self.byte += value.len_utf8();
                } else {
                    self.piece += 1;
                    self.byte = 0;
                }
            }
            Phase::Start => {
                let capacity = if self.field < 3 { self.label().len() } else { self.length };
                self.buffer = Some(RetainedUtf8Buffer::new(capacity));
                self.piece = 0;
                self.byte = 0;
                self.phase = Phase::Reserve;
            }
            Phase::Write => {
                let buffer = self.buffer.as_mut().unwrap();
                let original_bytes = Self::at_piece(self.field, self.piece, self.byte, self.cancel, binding, |piece, original_bytes| {
                    let child = buffer.append_demand(piece, 0)?;
                    let maximum_copy_bytes = child.copy_bytes.saturating_sub(piece.chars().next().map_or(0, char::len_utf8)) + piece.len();
                    let appended = buffer.append(piece, 0, semio_framework_value::RetainedCloneGrant { maximum_copy_bytes, ..grant })?;
                    if appended.end_byte != piece.len() { return Err(ValueError::invariant("Text invocation wrote a partial escaped scalar")); }
                    Ok(original_bytes)
                })?;
                if self.field < 3 || self.piece == 2 * FIELDS {
                    self.phase = Phase::Take;
                } else if original_bytes == 0 {
                    self.piece += 1;
                    self.byte = 0;
                } else {
                    self.byte += original_bytes;
                }
            }
            Phase::Take if self.field < 4 => {
                let (value, _) = self.buffer.as_mut().unwrap().take(grant)?.ok_or_else(|| ValueError::invariant("funded Text invocation string transfer was refused"))?;
                *self.parts.as_mut().unwrap().slot(self.field) = Some(value);
                self.buffer = None;
                self.field += 1;
                self.phase = if self.field < 4 { Phase::Start } else { Phase::Take };
            }
            Phase::Take => {
                let parts = self.parts.take().unwrap();
                self.phase = Phase::Done;
                return Ok(Some(ExtensionInvocation {
                    extension_id: parts.extension.unwrap(), capability: parts.capability.unwrap(),
                    request_json: parts.request.unwrap(), response_action: Some(parts.action.unwrap()),
                }));
            }
            Phase::Done | Phase::Reserve => unreachable!(),
        }
        Ok(None)
    }

    pub fn terminal_is_empty(&self) -> bool { self.buffer.is_none() && self.parts.is_none() && self.close.is_empty() }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(buffer) = &self.buffer {
            if buffer.terminal_is_empty() {
                return Ok(RetirementDemand { copy_bytes: size_of::<Option<RetainedUtf8Buffer>>(), depth: 1, ..Default::default() });
            }
            return buffer.close_demand(body);
        }
        self.close.next_owner_demands::<Parts>(self.parts.is_some(), &None, body)
    }

    /// ♻️ Returns a partially built buffer and all previously constructed original strings.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        if self.buffer.as_ref().is_some_and(RetainedUtf8Buffer::terminal_is_empty) {
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) {
                return Ok(InteractiveJobCloseStep::Blocked);
            }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            cx.consume_fuel(1);
            cx.consume_retained(progress)?;
            self.buffer = None;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        let step = close_original_effect_step(cx, demand, |effect| {
            if let Some(buffer) = self.buffer.as_mut() {
                buffer.begin_close();
                return buffer.close_step(effect);
            }
            if !self.close.is_empty() { return self.close.step_granted(body, effect); }
            let turn = self.close.begin_granted(&mut self.parts, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                work: turn.work,
                result: turn.result.map(|value| value.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
            })
        })?;
        Ok(match step {
            InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked,
            _ if self.terminal_is_empty() => InteractiveJobCloseStep::Complete { progress: step.progress() },
            _ => InteractiveJobCloseStep::Pending { progress: step.progress() },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escaped_request_pieces_round_trip_under_independent_json_parser() {
        let binding = TextReadBinding {
            window_id: "preview-\"\\\u{1}東京", window_kind_id: "generation2d-preview", generation: "7",
            revision: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            handle: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", cancellation_id: "41",
        };
        for cancel in [false, true] {
            let mut work = TextReadInvocationWork::new(cancel);
            assert_eq!(work.label(), "flow-extension-draw");
            work.current_piece(binding, |plugin, _| assert_eq!(plugin, "flow-extension-draw"));
            work.field = 3;
            let mut wire = String::new();
            for piece in 0..=2 * FIELDS {
                work.piece = piece;
                work.byte = 0;
                loop {
                    let advance = work.current_piece(binding, |text, offset| {
                        wire.push_str(text);
                        offset
                    });
                    if advance == 0 { break; }
                    work.byte += advance;
                }
            }
            let parsed: serde_json::Value = serde_json::from_str(&wire).unwrap();
            assert_eq!(parsed["kind"], if cancel { "readTextCancel" } else { "readText" });
            for (key, value) in super::super::BINDING_KEYS.into_iter().zip(binding.fields()) {
                assert_eq!(parsed[key], value);
            }
            let expected = work.start().len() + PREFIXES.iter().map(|prefix| prefix.len()).sum::<usize>() + END.len()
                + binding.fields().into_iter().flat_map(str::chars).map(|value| escaped(value).1).sum::<usize>();
            assert_eq!(wire.len(), expected);
        }
    }
}
