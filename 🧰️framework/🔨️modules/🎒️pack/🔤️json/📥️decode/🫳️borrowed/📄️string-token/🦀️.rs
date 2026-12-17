//! 📄️ Bounded original-source decoding of one JSON string token.
use super::{json_character, JsonError, JsonReadLimits, JsonReadSource};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::{
    cell::{Cell, RefCell},
    mem::size_of,
};

const MAX_TURN: usize = 256;
const MIN_PLAIN: usize = 16;
const MAX_PLAIN: usize = 64;
/// 🧾️ Reports the caller slice prefix and the exact physical metadata committed in this turn.
pub struct JsonStringTokenStep {
    pub written: usize,
    pub needed_output: usize,
    pub needed_copy: usize,
    pub needed_work: u64,
    pub progress: RetainedCloneProgress,
    pub complete: bool,
}
/// 🧵️ Retains only fixed cursor state; decoded bytes always go to a caller-owned slice.
pub struct JsonStringTokenCursor {
    position: usize,
    source_len: usize,
    decoded: usize,
    maximum_decoded: usize,
    started: bool,
    complete: bool,
    last_written: usize,
    last_progress: RetainedCloneProgress,
}
struct Metered<'s, 'e, 'w, S: JsonReadSource + ?Sized> {
    source: &'s S,
    effect: RefCell<&'e mut RetainedAllocationEffect<'w>>,
    stalled: Cell<bool>,
    spent: Cell<u64>,
    required: Cell<u64>,
    failure: RefCell<Option<ValueError>>,
    prefetched: Option<(usize, u8)>,
}
impl<S: JsonReadSource + ?Sized> JsonReadSource for Metered<'_, '_, '_, S> {
    fn byte_len(&self) -> usize {
        self.source.byte_len()
    }
    fn byte_at(&self, index: usize) -> Option<u8> {
        if let Some((at, byte)) = self.prefetched {
            if at == index { return Some(byte); }
        }
        let work = match self.source.byte_work_demand(index) {
            Ok(work) if work > 0 => work,
            Ok(_) => {
                *self.failure.borrow_mut() = Some(ValueError::invariant("JSON source quoted zero lookup work"));
                return None;
            }
            Err(error) => {
                *self.failure.borrow_mut() = Some(error);
                return None;
            }
        };
        let mut effect = self.effect.borrow_mut();
        match effect.remaining_work_units() {
            Ok(left) if left >= work => {}
            Ok(_) => {
                self.stalled.set(true);
                self.required.set(self.spent.get().saturating_add(work).saturating_add(1));
                return None;
            }
            Err(error) => {
                *self.failure.borrow_mut() = Some(error);
                return None;
            }
        }
        match effect.performed(work) {
            Ok(true) => {
                self.spent.set(self.spent.get().saturating_add(work));
                self.source.byte_at(index)
            }
            Ok(false) => {
                self.stalled.set(true);
                self.required.set(self.spent.get().saturating_add(work).saturating_add(1));
                None
            }
            Err(error) => {
                *self.failure.borrow_mut() = Some(error);
                None
            }
        }
    }
}
impl JsonStringTokenCursor {
    /// 🌱️ Binds the token's opening byte and bounds without retaining a source reference.
    /// The caller must keep the same immutable source and enforce the enclosing grammar's item and duplicate-member policy.
    pub fn new(opening: usize, source_len: usize, limits: JsonReadLimits, depth: usize, maximum_decoded: usize) -> Result<Self, JsonError> {
        if source_len as u128 > u128::from(limits.maximum_bytes) {
            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "JSON complete source exceeds caller byte limit").into());
        }
        if depth > limits.maximum_depth.min(super::super::MAX_DEPTH as usize) {
            return Err(JsonError::MaxDepthExceeded(depth.min(u32::MAX as usize) as u32));
        }
        if opening >= source_len {
            return Err(JsonError::UnexpectedEof);
        }
        Ok(Self { position: opening, source_len, decoded: 0, maximum_decoded: maximum_decoded.min(limits.maximum_allocation_bytes), started: false, complete: false, last_written: 0, last_progress: Default::default() })
    }
    pub fn position(&self) -> usize {
        self.position
    }
    pub fn decoded_bytes(&self) -> usize {
        self.decoded
    }
    pub fn is_complete(&self) -> bool {
        self.complete
    }
    /// 🧾️ Failure leaves already written output and its receipt available through these accessors.
    pub fn last_turn_written(&self) -> usize {
        self.last_written
    }
    pub fn last_turn_progress(&self) -> RetainedCloneProgress {
        self.last_progress
    }
    pub fn next_demand(&self) -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<usize>() + 2 * size_of::<bool>() + 1, depth: 1, ..Default::default() }
    }
    /// ▶️ Decodes bounded scalar transitions into a borrowed output; zero credit preserves state.
    pub fn advance<S: JsonReadSource + ?Sized>(&mut self, source: &S, output: &mut [u8], maximum_units: usize, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<JsonStringTokenStep, JsonError> {
        self.last_written = 0;
        self.last_progress = Default::default();
        let boundary = effect.performed_boundary();
        let mut needed = 0;
        let mut needed_copy = 0;
        let mut needed_work = 0;
        let result = (|| {
            if source.byte_len() != self.source_len {
                return Err(ValueError::invariant("JSON token source extent changed").into());
            }
            let mut units = maximum_units.min(MAX_TURN);
            while units != 0 {
                units -= 1;
                if self.complete {
                    break;
                }
                let grant = effect.grant();
                let remaining_items = grant.maximum_items.saturating_sub(self.last_progress.copied_items);
                let remaining_copy = grant.maximum_copy_bytes.saturating_sub(self.last_progress.copied_bytes);
                let metadata = 2 * size_of::<usize>() + 2 * size_of::<bool>();
                if remaining_items == 0 || grant.maximum_depth == 0 || remaining_copy < metadata + 1 || effect.remaining_work_units()? < 1 {
                    break;
                }
                if !self.started {
                    if !effect.performed(1)? {
                        break;
                    }
                    control.checkpoint()?;
                    let (byte, stalled, required, failure) = {
                        let source = Metered { source, effect: RefCell::new(&mut *effect), stalled: Cell::new(false), spent: Cell::new(0), required: Cell::new(0), failure: RefCell::new(None), prefetched: None };
                        let byte = source.byte_at(self.position);
                        let stalled = source.stalled.get();
                        let required = source.required.get();
                        let failure = source.failure.into_inner();
                        (byte, stalled, required, failure)
                    };
                    if let Some(error) = failure {
                        return Err(error.into());
                    }
                    if stalled {
                        needed_work = required;
                        break;
                    }
                    match byte {
                        Some(b'"') => {}
                        Some(found) => return Err(JsonError::UnexpectedByte { found, offset: self.position }),
                        None => return Err(JsonError::UnexpectedEof),
                    }
                    self.position += 1;
                    self.started = true;
                    self.last_progress.copied_items += 1;
                    self.last_progress.copied_bytes += size_of::<usize>() + size_of::<bool>();
                    continue;
                }
                if output.len() == self.last_written {
                    needed = 1;
                    break;
                }
                if !effect.performed(1)? {
                    break;
                }
                control.checkpoint()?;

                let mut prefetched = None;
                let maximum = (units + 1).min(MAX_PLAIN).min(output.len() - self.last_written)
                    .min(self.source_len.saturating_sub(self.position)).min(remaining_copy - metadata).min(self.maximum_decoded - self.decoded);
                if maximum >= MIN_PLAIN {
                    if let Some(lookup) = source.byte_span_work_demand(self.position)? {
                        if lookup == 0 { return Err(ValueError::invariant("JSON source quoted zero span lookup work").into()); }
                        let remaining = effect.remaining_work_units()?;
                        let maximum = maximum.min(usize::try_from(remaining.saturating_sub(lookup)).unwrap_or(usize::MAX));
                        if maximum >= MIN_PLAIN && effect.performed(lookup)? {
                            let span = source.byte_span_at(self.position)
                                .filter(|span| !span.is_empty())
                                .ok_or_else(|| ValueError::invariant("JSON source span disappeared after lookup admission"))?;
                            let span = &span[..maximum.min(span.len())];
                            let count = span.iter().position(|byte| !(0x20..0x80).contains(byte) || matches!(byte, b'"' | b'\\')).unwrap_or(span.len());
                            if count == 0 {
                                prefetched = Some((self.position, span[0]));
                            } else {
                                let examined = count + usize::from(count < span.len());
                                if !effect.performed(examined as u64)? {
                                    return Err(ValueError::invariant("JSON span exceeded its original work admission").into());
                                }
                                output[self.last_written..self.last_written + count].copy_from_slice(&span[..count]);
                                self.last_written += count;
                                self.position += count;
                                self.decoded += count;
                                self.last_progress.copied_items += 1;
                                self.last_progress.copied_bytes += metadata + count;
                                units -= count - 1;
                                continue;
                            }
                        }
                    }
                }
                let mut position = self.position;
                let (character, stalled, required, failure) = {
                    let source = Metered { source, effect: RefCell::new(&mut *effect), stalled: Cell::new(false), spent: Cell::new(0), required: Cell::new(0), failure: RefCell::new(None), prefetched };
                    let result = json_character(&source, &mut position);
                    let stalled = source.stalled.get();
                    let required = source.required.get();
                    let failure = source.failure.into_inner();
                    (result, stalled, required, failure)
                };
                if let Some(error) = failure {
                    return Err(error.into());
                }
                if stalled {
                    needed_work = required;
                    break;
                }
                let Some(character) = character? else {
                    self.position = position;
                    self.complete = true;
                    self.last_progress.copied_items += 1;
                    self.last_progress.copied_bytes += size_of::<usize>() + size_of::<bool>();
                    break;
                };
                let mut bytes = [0u8; 4];
                let text = character.encode_utf8(&mut bytes);
                let count = text.len();
                if self.decoded.checked_add(count).is_none_or(|bytes| bytes > self.maximum_decoded) {
                    return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "JSON string exceeds decoded byte limit").into());
                }
                if output.len() - self.last_written < count || remaining_copy < metadata + count {
                    if output.len() - self.last_written < count {
                        needed = count;
                    }
                    if remaining_copy < metadata + count {
                        needed_copy = metadata + count;
                    }
                    break;
                }
                output[self.last_written..self.last_written + count].copy_from_slice(text.as_bytes());
                self.last_written += count;
                self.position = position;
                self.decoded += count;
                self.last_progress.copied_items += 1;
                self.last_progress.copied_bytes += metadata + count;
            }
            Ok(JsonStringTokenStep { written: self.last_written, needed_output: needed, needed_copy, needed_work, progress: self.last_progress, complete: self.complete })
        })();
        let work = effect.performed_since(boundary).expect("JSON token retains its original Work receipt");
        RetainedWorkOutcome { result, work }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::{effect_fixture::with_effect, RetainedCloneGrant};

    #[test]
    fn token_payload_matches_serde_over_bounded_turns() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let grant = RetainedCloneGrant {
            maximum_items: 64,
            maximum_copy_bytes: 4096,
            maximum_depth: 8,
            ..Default::default()
        };
        for row in rows {
            let source = row["wire"].as_str().unwrap();
            let expected = row["text"].as_str().unwrap();
            assert_eq!(serde_json::from_str::<String>(source).unwrap(), expected);
            let limits = JsonReadLimits {
                maximum_bytes: source.len() as u64,
                maximum_allocation_bytes: source.len(),
                maximum_depth: 4,
                maximum_items: 1,
            };
            let mut cursor = JsonStringTokenCursor::new(0, source.len(), limits, 1, source.len()).unwrap();
            let mut accept = |_| true;
            let mut control = NativeDecodeControl::new_retained(&mut accept);
            let mut actual = Vec::new();
            for _ in 0..=source.len() {
                let mut output = [0; 32];
                let turn = with_effect(grant, 128, &mut None, |effect| {
                    cursor.advance(&source, &mut output, 32, &mut control, effect)
                });
                assert!(turn.work <= 128);
                let step = turn.result.unwrap();
                assert!(step.progress.fits(grant));
                actual.extend_from_slice(&output[..step.written]);
                if step.complete {
                    break;
                }
            }
            assert!(cursor.is_complete());
            assert_eq!(cursor.position(), source.len());
            assert_eq!(actual, expected.as_bytes());
        }
    }
}
