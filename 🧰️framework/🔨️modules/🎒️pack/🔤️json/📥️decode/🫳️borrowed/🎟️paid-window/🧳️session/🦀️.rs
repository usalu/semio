//! 🧳️ Paid source-window lifecycle, original output handoff and controlled cancellation.
use crate::{JsonError, JsonPaidGrammarReceiver, JsonPaidReadWindow, JsonPaidReceiveStep, JsonParsedValue, JsonReadSource};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Window, FillWindow, History, FillHistory, Execute, ClearHistory, ClearWindow, Ready, Fault, Published, Retired }

/// ⛽️ Maximum numeric-turn grant including retained transition and diagnostic reserve.
pub const JSON_PAID_MAX_SESSION_NUMBER_WORK: u64 = crate::JSON_PAID_MAX_NUMERIC_WORK + 2;

/// 🚦 An original retained receipt, a budget yield, or an output ready for paid handoff.
pub enum JsonPaidSessionStep { Progress(RetainedCloneProgress), Fault(RetainedCloneProgress), Yielded, Ready }

/// 📐️ A physical grant and work needed to enter the next paid session action.
/// `minimum_work` is only a lower bound when `exact_work` is absent; the grammar has not published that nested-work quote.
pub struct JsonPaidSessionDemand { pub retained: RetirementDemand, pub minimum_work: u64, pub exact_work: Option<u64> }

fn quoted(retained: RetirementDemand, exact_work: Option<u64>) -> Result<JsonPaidSessionDemand, ValueError> {
    let minimum_work = exact_work.unwrap_or(2).checked_add(1).ok_or_else(|| ValueError::invariant("JSON session work quote overflow"))?;
    let error_copy = size_of::<Option<JsonError>>() + size_of::<Phase>();
    let retained = RetirementDemand { copy_bytes: retained.copy_bytes.checked_add(error_copy).ok_or_else(|| ValueError::invariant("JSON diagnostic quote overflow"))?, depth: retained.depth.max(1), ..retained };
    Ok(JsonPaidSessionDemand { retained, minimum_work, exact_work })
}
fn quote_fill<const N: usize, S: JsonReadSource + ?Sized>(window: &JsonPaidReadWindow<N>, source: &S) -> Result<JsonPaidSessionDemand, ValueError> {
    let (demand, minimum, exact) = window.fill_demand(source)?.ok_or_else(|| ValueError::invariant("JSON window lost its source quote"))?;
    let mut quote = quoted(demand, Some(minimum))?;
    quote.exact_work = exact.then_some(minimum);
    Ok(quote)
}
fn phase_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Phase>(), depth: 1, ..Default::default() } }

/// 🧳️ Owns the grammar, source windows and completed output until explicit handoff or retirement.
pub struct JsonPaidGrammarSession<V: JsonParsedValue> {
    receiver: Option<JsonPaidGrammarReceiver<V>>,
    current: Option<JsonPaidReadWindow<12>>,
    history: Option<JsonPaidReadWindow<1200>>,
    output: Option<V>,
    fault: Option<JsonError>,
    phase: Phase,
}

fn permits(effect: &RetainedAllocationEffect<'_>, bytes: usize, work: u64) -> Result<bool, ValueError> {
    Ok(effect.grant().maximum_items != 0 && effect.remaining_work_units()? >= work && effect.funds(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, work)?)
}
fn receipt(bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }
fn augmented(mut progress: RetainedCloneProgress, bytes: usize) -> Result<RetainedCloneProgress, ValueError> {
    progress.copied_items = progress.copied_items.max(1);
    progress.copied_bytes = progress.copied_bytes.checked_add(bytes).ok_or_else(|| ValueError::invariant("JSON session receipt overflow"))?;
    Ok(progress)
}

impl<V: JsonParsedValue> JsonPaidGrammarSession<V> {
    /// 📏️ Quotes the inline owner and its original receiver move.
    pub fn constructor_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() } }
    /// 🧮️ Quotes the bounded initialization work.
    pub fn constructor_work() -> Result<u64, ValueError> { u64::try_from(size_of::<Self>()).ok().and_then(|size| size.checked_add(1)).ok_or_else(|| ValueError::invariant("JSON session birth work overflow")) }

    /// 🎟️ Moves the original receiver only after its complete inline owner is funded.
    pub fn admit(original: &mut Option<JsonPaidGrammarReceiver<V>>, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if original.is_none() { return Err(ValueError::invariant("JSON session has no original receiver")); }
            let work = Self::constructor_work()?;
            if !permits(effect, Self::constructor_demand().copy_bytes, work)? { return Ok(None); }
            control.checkpoint()?;
            if !effect.performed(work)? { return Err(ValueError::invariant("JSON session birth exceeded its original work")); }
            let session = Self { receiver: original.take(), current: None, history: None, output: None, fault: None, phase: Phase::Window };
            Ok(Some((session, receipt(Self::constructor_demand().copy_bytes))))
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 } }
    }

    /// 🔖️ The retained window or publication phase.
    pub fn phase(&self) -> &'static str { match self.phase { Phase::Window => "window", Phase::FillWindow => "fill-window", Phase::History => "history", Phase::FillHistory => "fill-history", Phase::Execute => "execute", Phase::ClearHistory => "retire-history", Phase::ClearWindow => "retire-window", Phase::Ready => "ready", Phase::Fault => "fault", Phase::Published => "published", Phase::Retired => "retired" } }


    /// 🪪️ The original Source of the retained grammar receiver.
    pub fn source_turn(&self)->Option<semio_framework_value::retained_clone::OriginalSourceTurnIdentity>{self.receiver.as_ref().and_then(JsonPaidGrammarReceiver::source_turn)}

    /// 🛂️ The original grammar duplicate-member policy, while its receiver is retained.
    pub fn member_policy(&self)->Option<crate::JsonMemberPolicy>{self.receiver.as_ref().map(JsonPaidGrammarReceiver::member_policy)}

    /// 🧷️ Checks the source retained by this session without reading its bytes.
    pub fn validate_source<S: JsonReadSource + ?Sized>(&self, source: &S) -> Result<(), ValueError> {
        self.receiver.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its receiver"))?.validate(source)
    }

    /// 📐️ Quotes the next physical frontier without observing any original source byte.
    pub fn next_demand<S: JsonReadSource + ?Sized>(&self, source: &S) -> Result<Option<JsonPaidSessionDemand>, JsonError> {
        if !matches!(self.phase, Phase::Ready | Phase::Fault | Phase::Published | Phase::Retired) { self.receiver.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its receiver"))?.validate(source)?; }
        let phase = phase_demand();
        let demand = match self.phase {
            Phase::Window => {
                self.receiver.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its receiver"))?.next_window(source)?;
                let copy_bytes = JsonPaidReadWindow::<12>::constructor_demand().copy_bytes.checked_add(size_of::<Option<JsonPaidReadWindow<12>>>() + size_of::<Phase>()).ok_or_else(|| ValueError::invariant("JSON window quote overflow"))?;
                quoted(RetirementDemand { copy_bytes, depth: 1, ..Default::default() }, Some(14))?
            }
            Phase::FillWindow => {
                let window = self.current.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its current window"))?;
                if window.ready() { quoted(phase, Some(1))? }
                else { quote_fill(window, source)? }
            }
            Phase::History => {
                let receiver = self.receiver.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its receiver"))?;
                let need = if receiver.phase() == "number" {
                    receiver.number_history_need(source, self.current.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its current window"))?)?
                } else { None };
                if need.is_some() {
                    let copy_bytes = JsonPaidReadWindow::<1200>::constructor_demand().copy_bytes.checked_add(size_of::<Option<JsonPaidReadWindow<1200>>>() + size_of::<Phase>()).ok_or_else(|| ValueError::invariant("JSON history quote overflow"))?;
                    quoted(RetirementDemand { copy_bytes, depth: 1, ..Default::default() }, Some(1202))?
                } else { quoted(phase, Some(1))? }
            }
            Phase::FillHistory => {
                let window = self.history.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its history"))?;
                if window.ready() { quoted(phase, Some(1))? }
                else { quote_fill(window, source)? }
            }
            Phase::Execute => {
                let receiver = self.receiver.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its receiver"))?;
                let current = self.current.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its current window"))?;
                let mut retained = receiver.next_demand(source, current)?;
                retained.copy_bytes = retained.copy_bytes.checked_add(size_of::<Option<V>>() + size_of::<Phase>()).ok_or_else(|| ValueError::invariant("JSON execute quote overflow"))?;
                let grammar_work = if receiver.phase() == "number" { receiver.numeric_work(source, current)? } else { receiver.nonnumeric_work()? };
                let work = Some(grammar_work.checked_add(1).ok_or_else(|| ValueError::invariant("JSON grammar quote overflow"))?);
                quoted(retained, work)?
            }
            Phase::ClearHistory => quoted(RetirementDemand { copy_bytes: size_of::<Option<JsonPaidReadWindow<1200>>>() + size_of::<Phase>(), depth: 1, ..Default::default() }, Some(1))?,
            Phase::ClearWindow => quoted(RetirementDemand { copy_bytes: size_of::<Option<JsonPaidReadWindow<12>>>() + size_of::<Phase>(), depth: 1, ..Default::default() }, Some(1))?,
            Phase::Ready | Phase::Fault => return Ok(None),
            Phase::Published | Phase::Retired => return Err(ValueError::invariant("JSON session is no longer advanceable").into()),
        };
        Ok(Some(demand))
    }

    /// 📤️ Quotes a ready output or diagnostic handoff.
    pub fn handoff_demand(&self) -> Option<(RetirementDemand, u64)> {
        let copy_bytes = match self.phase {
            Phase::Ready => size_of::<Option<V>>() + size_of::<Phase>(),
            Phase::Fault => size_of::<Option<JsonError>>() + size_of::<Phase>(),
            _ => return None,
        };
        Some((RetirementDemand { copy_bytes, depth: 1, ..Default::default() }, 1))
    }

    fn change(&mut self, next: Phase, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<JsonPaidSessionStep, JsonError> {
        let bytes = size_of::<Phase>();
        if !permits(effect, bytes, 1)? { return Ok(JsonPaidSessionStep::Yielded); }
        control.checkpoint()?;
        if !effect.performed(1)? { return Err(ValueError::invariant("JSON session phase exceeded its original work").into()); }
        self.phase = next;
        Ok(JsonPaidSessionStep::Progress(receipt(bytes)))
    }

    /// ▶️ Advances one admitted window, grammar, handoff or retirement frontier.
    fn advance_inner<S: JsonReadSource + ?Sized>(&mut self, source: &S, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<JsonPaidSessionStep, JsonError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if !matches!(self.phase, Phase::Ready | Phase::Fault | Phase::Published | Phase::Retired) { self.receiver.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its receiver"))?.validate(source)?; }
            match self.phase {
                Phase::Window => {
                    let receiver = self.receiver.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its receiver"))?;
                    let (position, length) = receiver.next_window(source)?;
                    let extra = size_of::<Option<JsonPaidReadWindow<12>>>() + size_of::<Phase>();
                    let bytes = JsonPaidReadWindow::<12>::constructor_demand().copy_bytes.checked_add(extra).ok_or_else(|| ValueError::invariant("JSON window birth receipt overflow"))?;
                    if !permits(effect, bytes, 14)? { return Ok(JsonPaidSessionStep::Yielded); }
                    let mut grant = effect.grant(); grant.maximum_copy_bytes -= extra;
                    let turn = { let mut nested = effect.nested_within(grant, 13); JsonPaidReadWindow::<12>::admit(source, position, length, control, &mut nested) };
                    let Some((window, progress)) = turn.result? else { return Ok(JsonPaidSessionStep::Yielded); };
                    if !effect.performed(1)? { return Err(ValueError::invariant("JSON window handoff exceeded its original work").into()); }
                    self.current = Some(window); self.phase = Phase::FillWindow;
                    Ok(JsonPaidSessionStep::Progress(augmented(progress, extra)?))
                }
                Phase::FillWindow => {
                    let window = self.current.as_mut().ok_or_else(|| ValueError::invariant("JSON session lost its current window"))?;
                    if window.ready() { return self.change(Phase::History, control, effect); }
                    let turn = window.fill(source, control, effect); turn.result?;
                    if turn.work == 0 { Ok(JsonPaidSessionStep::Yielded) } else { Ok(JsonPaidSessionStep::Progress(window.progress())) }
                }
                Phase::History => {
                    let receiver = self.receiver.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its receiver"))?;
                    if receiver.phase() != "number" { return self.change(Phase::Execute, control, effect); }
                    let current = self.current.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its current window"))?;
                    let Some((position, length)) = receiver.number_history_need(source, current)? else { return self.change(Phase::Execute, control, effect); };
                    let extra = size_of::<Option<JsonPaidReadWindow<1200>>>() + size_of::<Phase>();
                    let bytes = JsonPaidReadWindow::<1200>::constructor_demand().copy_bytes.checked_add(extra).ok_or_else(|| ValueError::invariant("JSON history birth receipt overflow"))?;
                    if !permits(effect, bytes, 1202)? { return Ok(JsonPaidSessionStep::Yielded); }
                    let mut grant = effect.grant(); grant.maximum_copy_bytes -= extra;
                    let turn = { let mut nested = effect.nested_within(grant, 1201); JsonPaidReadWindow::<1200>::admit(source, position, length, control, &mut nested) };
                    let Some((window, progress)) = turn.result? else { return Ok(JsonPaidSessionStep::Yielded); };
                    if !effect.performed(1)? { return Err(ValueError::invariant("JSON history handoff exceeded its original work").into()); }
                    self.history = Some(window); self.phase = Phase::FillHistory;
                    Ok(JsonPaidSessionStep::Progress(augmented(progress, extra)?))
                }
                Phase::FillHistory => {
                    let window = self.history.as_mut().ok_or_else(|| ValueError::invariant("JSON session lost its history"))?;
                    if window.ready() { return self.change(Phase::Execute, control, effect); }
                    let turn = window.fill(source, control, effect); turn.result?;
                    if turn.work == 0 { Ok(JsonPaidSessionStep::Yielded) } else { Ok(JsonPaidSessionStep::Progress(window.progress())) }
                }
                Phase::Execute => {
                    let extra = size_of::<Option<V>>() + size_of::<Phase>();
                    if !permits(effect, extra, 2)? { return Ok(JsonPaidSessionStep::Yielded); }
                    let mut grant = effect.grant(); grant.maximum_copy_bytes -= extra;
                    let work = effect.remaining_work_units()?.saturating_sub(1);
                    let receiver = self.receiver.as_mut().ok_or_else(|| ValueError::invariant("JSON session lost its receiver"))?;
                    let current = self.current.as_ref().ok_or_else(|| ValueError::invariant("JSON session lost its current window"))?;
                    let turn = { let mut nested = effect.nested_within(grant, work); receiver.step_packed(source, current, self.history.as_ref(), control, &mut nested) };
                    let (output, progress) = match turn.result? {
                        JsonPaidReceiveStep::Progress(progress) => (None, progress),
                        JsonPaidReceiveStep::Complete(value, progress) => (Some(value), progress),
                        JsonPaidReceiveStep::Yielded => return Ok(JsonPaidSessionStep::Yielded),
                        JsonPaidReceiveStep::NeedsHistory { .. } => return Err(ValueError::invariant("JSON session lost its staged decimal history").into()),
                    };
                    let bytes = size_of::<Phase>() + if output.is_some() { size_of::<Option<V>>() } else { 0 };
                    let progress = match augmented(progress, bytes) {
                        Ok(progress) => progress,
                        Err(error) => { self.output = output; return Err(error.into()); }
                    };
                    match effect.performed(1) {
                        Ok(true) => {}
                        Ok(false) => { self.output = output; return Err(ValueError::invariant("JSON session transition exceeded its original work").with_retained_progress(progress).into()); }
                        Err(error) => { self.output = output; return Err(error.with_retained_progress(progress).into()); }
                    }
                    self.output = output;
                    self.phase = if self.history.is_some() { Phase::ClearHistory } else { Phase::ClearWindow };
                    Ok(JsonPaidSessionStep::Progress(progress))
                }
                Phase::ClearHistory => {
                    let bytes = size_of::<Option<JsonPaidReadWindow<1200>>>() + size_of::<Phase>();
                    if !permits(effect, bytes, 1)? { return Ok(JsonPaidSessionStep::Yielded); }
                    control.checkpoint()?;
                    if !effect.performed(1)? { return Err(ValueError::invariant("JSON history retirement exceeded its original work").into()); }
                    self.history.take().ok_or_else(|| ValueError::invariant("JSON session lost its history retirement owner"))?;
                    self.phase = Phase::ClearWindow;
                    Ok(JsonPaidSessionStep::Progress(receipt(bytes)))
                }
                Phase::ClearWindow => {
                    let bytes = size_of::<Option<JsonPaidReadWindow<12>>>() + size_of::<Phase>();
                    if !permits(effect, bytes, 1)? { return Ok(JsonPaidSessionStep::Yielded); }
                    control.checkpoint()?;
                    if !effect.performed(1)? { return Err(ValueError::invariant("JSON window retirement exceeded its original work").into()); }
                    self.current.take().ok_or_else(|| ValueError::invariant("JSON session lost its window retirement owner"))?;
                    self.phase = if self.output.is_some() { Phase::Ready } else { Phase::Window };
                    Ok(JsonPaidSessionStep::Progress(receipt(bytes)))
                }
                Phase::Ready => Ok(JsonPaidSessionStep::Ready),
                Phase::Fault => Ok(JsonPaidSessionStep::Fault(Default::default())),
                Phase::Published | Phase::Retired => Err(ValueError::invariant("JSON session is no longer advanceable").into()),
            }
        })();
        let result = match result {
            Ok(JsonPaidSessionStep::Progress(progress)) if !progress.fits(effect.grant()) => Err(ValueError::invariant("JSON session exceeded its original receipt").with_retained_progress(progress).into()),
            result => result,
        };
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 } }
    }

    /// ▶️ Advances while retaining any original diagnostic under this session's retirement authority.
    pub fn advance<S: JsonReadSource + ?Sized>(&mut self, source: &S, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<JsonPaidSessionStep, JsonError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if self.phase == Phase::Ready { return Ok(JsonPaidSessionStep::Ready); }
            if self.phase == Phase::Fault { return Ok(JsonPaidSessionStep::Fault(Default::default())); }
            if matches!(self.phase, Phase::Published | Phase::Retired) { return Err(ValueError::invariant("JSON session is no longer advanceable").into()); }
            let extra = size_of::<Option<JsonError>>() + size_of::<Phase>();
            if !permits(effect, extra, 1)? { return Ok(JsonPaidSessionStep::Yielded); }
            let mut grant = effect.grant(); grant.maximum_copy_bytes -= extra;
            let work = effect.remaining_work_units()?.saturating_sub(1);
            let phase = self.phase;
            let turn = { let mut nested = effect.nested_within(grant, work); self.advance_inner(source, control, &mut nested) };
            match turn.result {
                Ok(step) => Ok(step),
                Err(error) => {
                    let progress = match &error {
                        JsonError::Native(error) => error.retained_progress(),
                        _ if phase == Phase::Execute => self.receiver.as_ref().map_or(Default::default(), |receiver| receiver.normal_step_progress()),
                        _ => Default::default(),
                    };
                    let posted = effect.performed(1);
                    self.fault = Some(error);
                    self.phase = Phase::Fault;
                    match posted { Ok(true) => {}, Ok(false) => return Err(ValueError::invariant("JSON diagnostic custody exceeded its original work").into()), Err(error) => return Err(error.into()) }
                    let progress = augmented(progress, extra)?;
                    if !progress.fits(effect.grant()) { return Err(ValueError::invariant("JSON diagnostic custody exceeded its original receipt").with_retained_progress(progress).into()); }
                    Ok(JsonPaidSessionStep::Fault(progress))
                }
            }
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 } }
    }

    /// 🚨️ Borrows the retained original diagnostic.
    pub fn fault(&self) -> Option<&JsonError> { self.fault.as_ref() }

    /// 📤️ Transfers the original retained diagnostic after its handoff is funded.
    pub fn take_fault(&mut self, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(JsonError, RetainedCloneProgress)>, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if self.phase != Phase::Fault { return Err(ValueError::invariant("JSON session diagnostic is not ready")); }
            let bytes = size_of::<Option<JsonError>>() + size_of::<Phase>();
            if !permits(effect, bytes, 1)? { return Ok(None); }
            control.checkpoint()?;
            if !effect.performed(1)? { return Err(ValueError::invariant("JSON diagnostic handoff exceeded its original work")); }
            let error = self.fault.take().ok_or_else(|| ValueError::invariant("JSON session lost its diagnostic"))?;
            self.phase = Phase::Published;
            Ok(Some((error, receipt(bytes))))
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 } }
    }

    /// 📐️ Quotes both retained slots and their phase before a caller-owned output handoff.
    pub fn slot_handoff_demand(&self) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.phase != Phase::Ready { return Ok(None); }
        if self.output.is_none() { return Err(ValueError::invariant("JSON session lost its completed output")); }
        let bytes = size_of::<Option<V>>().checked_mul(2).and_then(|bytes| bytes.checked_add(size_of::<Phase>())).ok_or_else(|| ValueError::invariant("JSON output slot quote overflow"))?;
        Ok(Some((RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 2)))
    }

    /// 📤️ Moves the completed original value into one empty caller-owned slot only after funding.
    pub fn take_output_into(&mut self, output: &mut Option<V>, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if output.is_some() { return Err(ValueError::invariant("JSON output slot is already occupied")); }
            let (demand, work) = self.slot_handoff_demand()?.ok_or_else(|| ValueError::invariant("JSON session output is not ready"))?;
            if self.output.is_none() { return Err(ValueError::invariant("JSON session lost its completed output")); }
            if !permits(effect, demand.copy_bytes, work)? { return Ok(None); }
            control.checkpoint()?;
            if !effect.performed(work)? { return Err(ValueError::invariant("JSON output slot handoff exceeded its original work")); }
            *output = self.output.take();
            self.phase = Phase::Published;
            Ok(Some(receipt(demand.copy_bytes)))
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 } }
    }

    /// 📤️ Transfers the original completed value only after its handoff is paid.
    pub fn take_output(&mut self, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(V, RetainedCloneProgress)>, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if self.phase != Phase::Ready { return Err(ValueError::invariant("JSON session output is not ready")); }
            let bytes = size_of::<Option<V>>() + size_of::<Phase>();
            if !permits(effect, bytes, 1)? { return Ok(None); }
            control.checkpoint()?;
            if !effect.performed(1)? { return Err(ValueError::invariant("JSON output handoff exceeded its original work")); }
            let value = self.output.take().ok_or_else(|| ValueError::invariant("JSON session lost its completed output"))?;
            self.phase = Phase::Published;
            Ok(Some((value, receipt(bytes))))
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 } }
    }
}

impl<V: JsonParsedValue> RetireOwned for JsonPaidGrammarSession<V> {
    type RetirementCursor = semio_framework_value::retirement_fields_type!(Option<JsonPaidGrammarReceiver<V>>, Option<JsonPaidReadWindow<12>>, Option<JsonPaidReadWindow<1200>>, Option<V>, Option<JsonError>);
    fn retirement_seed(mut self) -> Self::RetirementCursor {
        let receiver = self.receiver.take(); let current = self.current.take(); let history = self.history.take(); let output = self.output.take(); let fault = self.fault.take();
        self.phase = Phase::Retired;
        semio_framework_value::retirement_fields_seed!(receiver, current, history, output, fault)
    }
    fn controlled_retirement_supported() -> bool { V::controlled_retirement_supported() }
}
impl<V: JsonParsedValue> Drop for JsonPaidGrammarSession<V> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.phase == Phase::Retired, "JSON session abandoned its original retained owners"); }
}
