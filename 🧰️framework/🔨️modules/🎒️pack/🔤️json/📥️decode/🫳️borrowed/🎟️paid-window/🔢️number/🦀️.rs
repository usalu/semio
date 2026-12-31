//! 🔢 Paid numeric grammar turns over bounded current and historical source windows.
use crate::{JsonError, JsonGrammarCursor, JsonPaidReadWindow, JsonParsedValue, JsonReadSource};
use semio_framework_value::{RetainedAllocationEffect, ValueError};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::cell::Cell;

/// ⛽️ Maximum numeric replay work for the grammar’s bounded 1,200-byte history.
pub const JSON_PAID_MAX_NUMERIC_WORK: u64 = 2402;

/// 🚦 One numeric turn, an unfinished history span, or a work-budget yield.
pub enum JsonPaidNumberTurn<V> { Advanced(Option<V>), NeedsHistory { position: usize, length: usize }, Yielded }

/// 📐️ Quotes the byte at the numeric cursor or its true source EOF.
pub fn paid_number_lookahead<S: JsonReadSource + ?Sized, V: JsonParsedValue>(parser: &JsonGrammarCursor<V>, source: &S) -> Result<(usize, usize), ValueError> {
    if parser.phase() != "number" { return Err(ValueError::invariant("JSON grammar is not at a numeric frontier")); }
    let position = parser.position();
    let remaining = source.byte_len().checked_sub(position).ok_or_else(|| ValueError::invariant("JSON number passed source end"))?;
    Ok((position, remaining.min(1)))
}

/// 📏️ Quotes the actual decimal history required by the next numeric step.
pub fn paid_number_history_lookahead<S: JsonReadSource + ?Sized, V: JsonParsedValue>(
    parser: &JsonGrammarCursor<V>, source: &S, current: &JsonPaidReadWindow<12>,
) -> Result<Option<(usize, usize)>, ValueError> {
    let (position, length) = paid_number_lookahead(parser, source)?;
    current.validate_source(source)?;
    if !current.covers(position, length) { return Err(ValueError::invariant("JSON number lacks its paid current byte")); }
    parser.paid_number_history(current.probe(position)?).map(|(_, history)| history)
}

struct PaidNumberView<'a> {
    current: &'a JsonPaidReadWindow<12>,
    history: &'a [&'a JsonPaidReadWindow<12>],
    history_start: usize,
    history_length: usize,
    source_length: usize,
    uncovered: Cell<bool>,
}
impl JsonReadSource for PaidNumberView<'_> {
    fn byte_len(&self) -> usize { self.source_length }
    fn byte_at(&self, index: usize) -> Option<u8> {
        let window = if index >= self.history_start && index - self.history_start < self.history_length {
            self.history.get((index - self.history_start) / 12).copied()
        } else { Some(self.current) };
        match window.and_then(|window| window.probe(index).ok()) {
            Some(byte) => byte,
            None => { self.uncovered.set(true); None }
        }
    }
}

/// ▶️ Executes one funded numeric step after all required original-history windows are retained.
pub fn step_paid_json_number<S: JsonReadSource + ?Sized, V: JsonParsedValue>(
    parser: &mut JsonGrammarCursor<V>, source: &S, current: &JsonPaidReadWindow<12>,
    history: &[&JsonPaidReadWindow<12>], control: &mut NativeDecodeControl<'_>,
    effect: &mut RetainedAllocationEffect<'_>,
) -> Result<JsonPaidNumberTurn<V>, JsonError> {
    if effect.performed_work() != 0 { return Err(ValueError::invariant("JSON number turn requires its own original effect").into()); }
    let need = paid_number_history_lookahead(parser, source, current)?;
    let (position, _) = paid_number_lookahead(parser, source)?;
    let (replays, _) = parser.paid_number_history(current.probe(position)?)?;
    let (history_start, history_length) = need.unwrap_or((0, 0));
    if history_length > 1200 { return Err(ValueError::invariant("JSON number history exceeded its bounded source range").into()); }
    let end = history_start.checked_add(history_length).ok_or_else(|| ValueError::invariant("JSON number history overflow"))?;
    let mut position = history_start;
    for window in history {
        window.validate_source(source)?;
        if !window.ready() { return Ok(JsonPaidNumberTurn::NeedsHistory { position: history_start, length: history_length }); }
        let length = end.saturating_sub(position).min(12);
        if length == 0 || !window.covers(position, length) { return Err(ValueError::invariant("JSON number history windows are incomplete or out of order").into()); }
        position += length;
    }
    if position != end { return Ok(JsonPaidNumberTurn::NeedsHistory { position: history_start, length: history_length }); }
    let work = u64::try_from(history_length).ok().and_then(|length| length.checked_mul(2)).and_then(|length| length.checked_add(1))
        .and_then(|work| work.checked_add(u64::from(replays)))
        .ok_or_else(|| ValueError::invariant("JSON number work overflow"))?;
    if effect.remaining_work_units()? < work { return Ok(JsonPaidNumberTurn::Yielded); }
    let view = PaidNumberView { current, history, history_start, history_length, source_length: source.byte_len(), uncovered: Cell::new(false) };
    let previous = parser.bulk_byte_limit();
    parser.bound_bulk_bytes(1);
    let result = parser.step_source_funded(&view, 1, control, effect, false, work);
    parser.bound_bulk_bytes(previous);
    if view.uncovered.get() { return Err(ValueError::invariant("JSON number exceeded its paid source windows").into()); }
    result.map(JsonPaidNumberTurn::Advanced)
}

struct PaidPackedNumberView<'a> {
    current: &'a JsonPaidReadWindow<12>,
    history: Option<&'a JsonPaidReadWindow<1200>>,
    source_length: usize,
    uncovered: Cell<bool>,
}
impl JsonReadSource for PaidPackedNumberView<'_> {
    fn byte_len(&self) -> usize { self.source_length }
    fn byte_at(&self, index: usize) -> Option<u8> {
        let value = if self.history.is_some_and(|window| window.covers(index, 1)) {
            self.history.unwrap().probe(index)
        } else { self.current.probe(index) };
        match value { Ok(byte) => byte, Err(_) => { self.uncovered.set(true); None } }
    }
}

pub(crate) fn step_paid_json_number_packed<S: JsonReadSource + ?Sized, V: JsonParsedValue>(
    parser: &mut JsonGrammarCursor<V>, source: &S, current: &JsonPaidReadWindow<12>,
    history: Option<&JsonPaidReadWindow<1200>>, control: &mut NativeDecodeControl<'_>,
    effect: &mut RetainedAllocationEffect<'_>,
) -> Result<JsonPaidNumberTurn<V>, JsonError> {
    if effect.performed_work() != 0 { return Err(ValueError::invariant("JSON number turn requires its own original effect").into()); }
    let need = paid_number_history_lookahead(parser, source, current)?;
    let (position, _) = paid_number_lookahead(parser, source)?;
    let (replays, _) = parser.paid_number_history(current.probe(position)?)?;
    let (_, history_length) = need.unwrap_or((0, 0));
    if history_length > 1200 { return Err(ValueError::invariant("JSON number history exceeded its bounded source range").into()); }
    if let Some(window) = history { window.validate_source(source)?; }
    match (need, history) {
        (Some((position, length)), Some(window)) if window.covers(position, length) => {}
        (Some((position, length)), _) => return Ok(JsonPaidNumberTurn::NeedsHistory { position, length }),
        (None, Some(_)) => return Err(ValueError::invariant("JSON number received unrelated history").into()),
        (None, None) => {}
    }
    let work = u64::try_from(history_length).ok().and_then(|length| length.checked_mul(2)).and_then(|length| length.checked_add(1 + u64::from(replays)))
        .ok_or_else(|| ValueError::invariant("JSON number work overflow"))?;
    if effect.remaining_work_units()? < work { return Ok(JsonPaidNumberTurn::Yielded); }
    let view = PaidPackedNumberView { current, history, source_length: source.byte_len(), uncovered: Cell::new(false) };
    let previous = parser.bulk_byte_limit();
    parser.bound_bulk_bytes(1);
    let result = parser.step_source_funded(&view, 1, control, effect, false, work);
    parser.bound_bulk_bytes(previous);
    if view.uncovered.get() { return Err(ValueError::invariant("JSON number exceeded its paid source windows").into()); }
    result.map(JsonPaidNumberTurn::Advanced)
}
