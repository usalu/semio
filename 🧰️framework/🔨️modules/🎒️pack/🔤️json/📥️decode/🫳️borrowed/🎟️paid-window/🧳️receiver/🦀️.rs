//! 🧳️ Source-bound paid JSON grammar receiver with original cursor retirement.
use crate::{paid_json_token_demand, paid_number_history_lookahead, paid_number_lookahead, paid_token_lookahead, step_paid_json_number, step_paid_json_token, JsonError, JsonGrammarCursor, JsonMemberPolicy, JsonPaidNumberTurn, JsonPaidReadWindow, JsonPaidTokenTurn, JsonParsedValue, JsonReadLimits, JsonReadSource};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::mem::size_of;

struct NoReadDemandView { length: usize, observed: std::cell::Cell<bool> }
impl JsonReadSource for NoReadDemandView {
    fn byte_len(&self) -> usize { self.length }
    fn byte_at(&self, _: usize) -> Option<u8> { self.observed.set(true); None }
}

/// 🚦 A paid grammar turn, required decimal history, work yield, or original parsed value.
pub enum JsonPaidReceiveStep<V> {
    Progress(RetainedCloneProgress),
    NeedsHistory { position: usize, length: usize },
    Yielded,
    Complete(V, RetainedCloneProgress),
}

/// 🧳️ Retains the real grammar cursor while caller-owned paid windows prove its source accesses.
/// The original source must remain at the same address with immutable contents until retirement.
pub struct JsonPaidGrammarReceiver<V: JsonParsedValue> {
    parser: JsonGrammarCursor<V>,
    source: usize,
    source_length: usize,
    source_turn: Option<semio_framework_value::retained_clone::OriginalSourceTurnIdentity>,
}

impl<V: JsonParsedValue> JsonPaidGrammarReceiver<V> {
    /// 📏️ Quotes the fixed inline receiver before its original grammar is created.
    pub fn constructor_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() }
    }

    /// 🧮️ Quotes the receiver's bounded inline initialization work.
    pub fn constructor_work() -> Result<u64, ValueError> {
        u64::try_from(size_of::<Self>()).ok().and_then(|bytes| bytes.checked_add(1)).ok_or_else(|| ValueError::invariant("JSON receiver initialization work overflow"))
    }

    /// 🎟️ Binds the exact immutable source without fetching a byte.
    pub fn admit<S: JsonReadSource + ?Sized>(
        source: &S, policy: JsonMemberPolicy, limits: JsonReadLimits, control: &mut NativeDecodeControl<'_>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if source.byte_len() as u128 > u128::from(limits.maximum_bytes) { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "JSON source exceeds its caller limit")); }
            let demand = Self::constructor_demand();
            let work = Self::constructor_work()?;
            if effect.grant().maximum_items == 0 || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
            control.checkpoint()?;
            if !effect.performed(work)? { return Err(ValueError::invariant("JSON receiver exceeded its initialization work")); }
            let mut parser = JsonGrammarCursor::new(policy);
            parser.limits = limits;
            let receiver = Self { parser, source: source as *const S as *const () as usize, source_length: source.byte_len(), source_turn: effect.work_source_turn() };
            Ok(Some((receiver, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 } }
    }

    pub(crate) fn validate<S: JsonReadSource + ?Sized>(&self, source: &S) -> Result<(), ValueError> {
        if self.source != source as *const S as *const () as usize || self.source_length != source.byte_len() {
            return Err(ValueError::invariant("JSON receiver changed its original source"));
        }
        Ok(())
    }

    /// 🪪️ The original Source that funded this receiver, when present.
    pub fn source_turn(&self)->Option<semio_framework_value::retained_clone::OriginalSourceTurnIdentity>{self.source_turn}

    /// 🛂️ The duplicate-member policy of the original grammar.
    pub fn member_policy(&self)->JsonMemberPolicy{self.parser.policy}

    /// 🔖️ The current real grammar phase.
    pub fn phase(&self) -> &'static str { self.parser.phase() }

    /// 📍️ The current real grammar source position.
    pub fn position(&self) -> usize { self.parser.position() }

    /// 📐️ Quotes the next validation, token or numeric-current source window without reading it.
    pub fn next_window<S: JsonReadSource + ?Sized>(&self, source: &S) -> Result<(usize, usize), ValueError> {
        self.validate(source)?;
        if self.parser.is_complete() { return Err(ValueError::invariant("JSON receiver already returned its original value")); }
        if self.parser.phase() == "number" { paid_number_lookahead(&self.parser, source) }
        else { paid_token_lookahead(&self.parser, source)?.ok_or_else(|| ValueError::invariant("JSON receiver lost its token frontier")) }
    }

    /// 🔢️ Quotes the existing grammar decimal history from its paid current byte.
    pub fn number_history_need<S: JsonReadSource + ?Sized>(&self, source: &S, current: &JsonPaidReadWindow<12>) -> Result<Option<(usize, usize)>, ValueError> {
        self.validate(source)?;
        paid_number_history_lookahead(&self.parser, source, current)
    }

    pub(crate) fn normal_step_progress(&self) -> RetainedCloneProgress { self.parser.normal_step_progress() }

    pub(crate) fn next_demand<S: JsonReadSource + ?Sized>(&self, source: &S, current: &JsonPaidReadWindow<12>) -> Result<RetirementDemand, JsonError> {
        self.validate(source)?;
        current.validate_source(source)?;
        if self.parser.validated_position() < source.byte_len() || self.parser.phase() == "number" {
            let view = NoReadDemandView { length: source.byte_len(), observed: std::cell::Cell::new(false) };
            let result = self.parser.normal_step_demands(&view);
            if view.observed.get() { return Err(ValueError::invariant("JSON grammar demand needs unpaid source lookahead").into()); }
            result
        } else { paid_json_token_demand(&self.parser, source, current) }
    }

    pub(crate) fn nonnumeric_work(&self) -> Result<u64, ValueError> {
        self.parser.paid_nonnumeric_work().ok_or_else(|| ValueError::invariant("JSON receiver is not at an active nonnumeric frontier"))
    }

    pub(crate) fn numeric_work<S: JsonReadSource + ?Sized>(&self, source: &S, current: &JsonPaidReadWindow<12>) -> Result<u64, ValueError> {
        self.validate(source)?;
        let history = paid_number_history_lookahead(&self.parser, source, current)?;
        let (position, _) = paid_number_lookahead(&self.parser, source)?;
        let (replays, _) = self.parser.paid_number_history(current.probe(position)?)?;
        let length = history.map_or(0, |(_, length)| length);
        if length > 1200 { return Err(ValueError::invariant("JSON number history exceeded its bounded source range")); }
        u64::try_from(length).ok().and_then(|length| length.checked_mul(2)).and_then(|length| length.checked_add(1 + u64::from(replays))).ok_or_else(|| ValueError::invariant("JSON number work overflow"))
    }

    /// ▶️ Executes one original grammar turn against caller-retained, already paid windows.
    pub fn step<S: JsonReadSource + ?Sized>(
        &mut self, source: &S, current: &JsonPaidReadWindow<12>, history: &[&JsonPaidReadWindow<12>],
        control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<JsonPaidReceiveStep<V>, JsonError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            self.validate(source)?;
            if self.parser.is_complete() { return Err(ValueError::invariant("JSON receiver already returned its original value").into()); }
            let value = if self.parser.phase() == "number" {
                match step_paid_json_number(&mut self.parser, source, current, history, control, effect)? {
                    JsonPaidNumberTurn::Advanced(value) => value,
                    JsonPaidNumberTurn::NeedsHistory { position, length } => return Ok(JsonPaidReceiveStep::NeedsHistory { position, length }),
                    JsonPaidNumberTurn::Yielded => return Ok(JsonPaidReceiveStep::Yielded),
                }
            } else {
                if !history.is_empty() { return Err(ValueError::invariant("JSON token frontier received unrelated history").into()); }
                match step_paid_json_token(&mut self.parser, source, current, control, effect)? {
                    JsonPaidTokenTurn::Advanced(value) => value,
                    JsonPaidTokenTurn::NumberHistory => return Err(ValueError::invariant("JSON token frontier changed before execution").into()),
                }
            };
            let progress = self.parser.normal_step_progress();
            match value {
                Some(value) => Ok(JsonPaidReceiveStep::Complete(value, progress)),
                None if self.parser.last_turn_work() == 0 && progress == RetainedCloneProgress::default() => Ok(JsonPaidReceiveStep::Yielded),
                None => Ok(JsonPaidReceiveStep::Progress(progress)),
            }
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 } }
    }
    /// ▶️ Executes one original turn using one retained bounded decimal-history window.
    pub(crate) fn step_packed<S: JsonReadSource + ?Sized>(
        &mut self, source: &S, current: &JsonPaidReadWindow<12>, history: Option<&JsonPaidReadWindow<1200>>,
        control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<JsonPaidReceiveStep<V>, JsonError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            self.validate(source)?;
            if self.parser.is_complete() { return Err(ValueError::invariant("JSON receiver already returned its original value").into()); }
            let value = if self.parser.phase() == "number" {
                match crate::paid_number::step_paid_json_number_packed(&mut self.parser, source, current, history, control, effect)? {
                    JsonPaidNumberTurn::Advanced(value) => value,
                    JsonPaidNumberTurn::NeedsHistory { position, length } => return Ok(JsonPaidReceiveStep::NeedsHistory { position, length }),
                    JsonPaidNumberTurn::Yielded => return Ok(JsonPaidReceiveStep::Yielded),
                }
            } else {
                if history.is_some() { return Err(ValueError::invariant("JSON token frontier received unrelated history").into()); }
                match step_paid_json_token(&mut self.parser, source, current, control, effect)? {
                    JsonPaidTokenTurn::Advanced(value) => value,
                    JsonPaidTokenTurn::NumberHistory => return Err(ValueError::invariant("JSON token frontier changed before execution").into()),
                }
            };
            let progress = self.parser.normal_step_progress();
            match value {
                Some(value) => Ok(JsonPaidReceiveStep::Complete(value, progress)),
                None if self.parser.last_turn_work() == 0 && progress == RetainedCloneProgress::default() => Ok(JsonPaidReceiveStep::Yielded),
                None => Ok(JsonPaidReceiveStep::Progress(progress)),
            }
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 } }
    }

}

impl<V: JsonParsedValue> RetireOwned for JsonPaidGrammarReceiver<V> {
    type RetirementCursor = <JsonGrammarCursor<V> as RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor { self.parser.retirement_seed() }
    fn retirement_birth_bytes(&self) -> Option<usize> { self.parser.retirement_birth_bytes() }
    fn controlled_retirement_supported() -> bool { JsonGrammarCursor::<V>::controlled_retirement_supported() }
}
