//! 🎟️ One resumable generic JSON token turn over a retained, paid source window.
use crate::{JsonError, JsonGrammarCursor, JsonPaidReadWindow, JsonParsedValue, JsonReadSource};
use semio_framework_value::{RetainedAllocationEffect, ValueError};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::cell::Cell;

/// 🚦 A bounded grammar turn or the distinct numeric-history frontier.
pub enum JsonPaidTokenTurn<V> { Advanced(Option<V>), NumberHistory }

/// 📐️ Quotes the source interval needed by the next validation or token turn.
pub fn paid_token_lookahead<S: JsonReadSource + ?Sized, V: JsonParsedValue>(parser: &JsonGrammarCursor<V>, source: &S) -> Result<Option<(usize, usize)>, ValueError> {
    if parser.phase() == "number" { return Ok(None); }
    let length = source.byte_len();
    let validating = parser.validated_position() < length;
    let position = if validating { parser.validated_position() } else { parser.paid_quote_position() };
    let remaining = length.checked_sub(position).ok_or_else(|| ValueError::invariant("JSON token frontier passed source end"))?;
    Ok(Some((position, remaining.min(if validating { 4 } else { 12 }))))
}

struct PaidTokenView<'a> { window: &'a JsonPaidReadWindow<12>, length: usize, uncovered: Cell<bool> }
impl JsonReadSource for PaidTokenView<'_> {
    fn byte_len(&self) -> usize { self.length }
    fn byte_at(&self, index: usize) -> Option<u8> {
        match self.window.probe(index) { Ok(byte) => byte, Err(_) => { self.uncovered.set(true); None } }
    }
}

/// 🎟️ Quotes the real grammar using only its completed paid token window.
pub fn paid_json_token_demand<S: JsonReadSource + ?Sized, V: JsonParsedValue>(
    parser: &JsonGrammarCursor<V>, source: &S, window: &JsonPaidReadWindow<12>,
) -> Result<semio_framework_value::RetirementDemand, JsonError> {
    window.validate_source(source)?;
    let position = parser.paid_quote_position();
    let remaining = source.byte_len().checked_sub(position).ok_or_else(|| ValueError::invariant("JSON grammar quotation passed source end"))?;
    if !window.covers(position, remaining.min(12)) { return Err(ValueError::invariant("JSON grammar quotation lacks paid token lookahead").into()); }
    let view = PaidTokenView { window, length: source.byte_len(), uncovered: Cell::new(false) };
    let result = parser.normal_step_demands(&view);
    if view.uncovered.get() { return Err(ValueError::invariant("JSON grammar quotation exceeded paid token lookahead").into()); }
    result
}

/// ▶️ Executes at most one grammar turn against immutable source bytes already paid into the retained window.
pub fn step_paid_json_token<S: JsonReadSource + ?Sized, V: JsonParsedValue>(
    parser: &mut JsonGrammarCursor<V>, source: &S, window: &JsonPaidReadWindow<12>,
    control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>,
) -> Result<JsonPaidTokenTurn<V>, JsonError> {
    let Some((position, length)) = paid_token_lookahead(parser, source)? else { return Ok(JsonPaidTokenTurn::NumberHistory); };
    if effect.performed_work() != 0 { return Err(ValueError::invariant("JSON token turn requires its own original effect").into()); }
    window.validate_source(source)?;
    if !window.covers(position, length) { return Err(ValueError::invariant("JSON token turn lacks its paid source window").into()); }
    if parser.validated_position() == source.byte_len() { paid_json_token_demand(parser, source, window)?; }
    let view = PaidTokenView { window, length: source.byte_len(), uncovered: Cell::new(false) };
    let units = usize::from(effect.remaining_work_units()? != 0);
    let previous = parser.bulk_byte_limit();
    parser.bound_bulk_bytes(1);
    let grant = effect.grant();
    let result = { let mut nested = effect.nested_within(grant, 1); parser.step_source(&view, units, control, &mut nested, false) };
    parser.bound_bulk_bytes(previous);
    if view.uncovered.get() { return Err(ValueError::invariant("JSON token turn exceeded its paid source window").into()); }
    result.map(JsonPaidTokenTurn::Advanced)
}
