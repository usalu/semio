//! 🎟️ Paid JSON parsing over one retained ToolRun capture.
use super::CapturedPayloadJsonSource;
pub use semio_framework_pack_json::{JsonError, JsonPaidSessionDemand, JsonPaidSessionStep, JsonReadLimits};
use semio_framework_pack_json::{JsonMemberPolicy, JsonPaidGrammarReceiver, JsonPaidGrammarSession};
use semio_framework_value::{DslValue, NativeDecodeControl, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use std::mem::size_of;

type Receiver = JsonPaidGrammarReceiver<DslValue>;
type Session = JsonPaidGrammarSession<DslValue>;

/// 🧳️ Holds the exact source address until its receiver and session have retired.
#[derive(semio_framework_value::RetireOwned)]
pub struct CapturedJsonSession {
    session: Option<Session>,
    receiver: Option<Receiver>,
    source: Box<CapturedPayloadJsonSource>,
    maximum_bytes: u64,
    maximum_allocation_bytes: usize,
    maximum_depth: usize,
    maximum_items: u64,
}

fn owner_demand<T>(extra: usize) -> Result<RetirementDemand, ValueError> {
    Ok(RetirementDemand { copy_bytes: size_of::<T>().checked_add(extra).ok_or_else(|| ValueError::invariant("JSON capture owner quote overflow"))?, depth: 1, ..Default::default() })
}
fn combined_work(work: u64) -> Result<u64, ValueError> { work.checked_add(1).ok_or_else(|| ValueError::invariant("JSON capture work quote overflow")) }
fn added(mut progress: RetainedCloneProgress, extra: usize) -> Result<RetainedCloneProgress, ValueError> {
    progress.copied_bytes = progress.copied_bytes.checked_add(extra).ok_or_else(|| ValueError::invariant("JSON capture receipt overflow"))?;
    Ok(progress)
}
fn demand(retained: RetirementDemand, work: u64) -> JsonPaidSessionDemand { JsonPaidSessionDemand { retained, minimum_work: work, exact_work: Some(work) } }

impl CapturedJsonSession {
    /// 📏️ Quotes the inline owner move; source allocation was funded by capture admission.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() } }
    /// ⏱️ Quotes the inline owner initialization.
    pub fn birth_work() -> Result<u64, ValueError> { u64::try_from(size_of::<Self>()).ok().and_then(|v| v.checked_add(1)).ok_or_else(|| ValueError::invariant("JSON capture birth work overflow")) }
    /// 🎟️ Takes the original boxed capture only after its full owner and work are funded.
    pub fn admit(source: &mut Option<Box<CapturedPayloadJsonSource>>, limits: JsonReadLimits, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if source.is_none() { return Err(ValueError::invariant("JSON capture source is absent")); }
            let work = Self::birth_work()?; let demand = Self::birth_demand();
            if effect.grant().maximum_items == 0 || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
            control.checkpoint()?;
            if !effect.performed(work)? { return Err(ValueError::invariant("JSON capture birth exceeded work")); }
            let owner = Self { session: None, receiver: None, source: source.take().expect("checked source"), maximum_bytes: limits.maximum_bytes, maximum_allocation_bytes: limits.maximum_allocation_bytes, maximum_depth: limits.maximum_depth, maximum_items: limits.maximum_items };
            Ok(Some((owner, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 } }
    }
    /// 📐️ Quotes the next receiver, session or grammar operation without reading a source byte.
    pub fn next_demand(&self) -> Result<Option<JsonPaidSessionDemand>, JsonError> {
        if let Some(session) = &self.session { return session.next_demand(&*self.source); }
        if self.receiver.is_some() {
            let extra = size_of::<Option<Session>>() + size_of::<Option<Receiver>>();
            return Ok(Some(demand(owner_demand::<Session>(extra)?, combined_work(Session::constructor_work()?)?)));
        }
        let extra = size_of::<Option<Receiver>>();
        Ok(Some(demand(owner_demand::<Receiver>(extra)?, combined_work(Receiver::constructor_work()?)?)))
    }
    /// ▶️ Executes at most one funded owner or grammar step using the same stable source.
    pub fn advance(&mut self, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<JsonPaidSessionStep, JsonError> {
        if let Some(session) = &mut self.session { return session.advance(&*self.source, control, effect); }
        let boundary = effect.performed_boundary();
        let result = (|| {
            let quote = self.next_demand()?.expect("unborn session has a demand");
            let work = quote.exact_work.expect("owner birth has exact work");
            if effect.grant().maximum_items == 0 || effect.remaining_work_units()? < work || !effect.funds(quote.retained, work)? { return Ok(JsonPaidSessionStep::Yielded); }
            let extra = if self.receiver.is_some() { size_of::<Option<Session>>() + size_of::<Option<Receiver>>() } else { size_of::<Option<Receiver>>() };
            let mut grant = effect.grant(); grant.maximum_copy_bytes -= extra;
            if self.receiver.is_none() {
                let limits = JsonReadLimits { maximum_bytes: self.maximum_bytes, maximum_allocation_bytes: self.maximum_allocation_bytes, maximum_depth: self.maximum_depth, maximum_items: self.maximum_items };
                let turn = { let mut nested = effect.nested_within(grant, work - 1); Receiver::admit(&*self.source, JsonMemberPolicy::Reject, limits, control, &mut nested) };
                let Some((receiver, progress)) = turn.result? else { return Ok(JsonPaidSessionStep::Yielded) };
                if !effect.performed(1)? { return Err(ValueError::invariant("JSON receiver handoff exceeded work").into()); }
                self.receiver = Some(receiver);
                return Ok(JsonPaidSessionStep::Progress(added(progress, extra)?));
            }
            let turn = { let mut nested = effect.nested_within(grant, work - 1); Session::admit(&mut self.receiver, control, &mut nested) };
            let Some((session, progress)) = turn.result? else { return Ok(JsonPaidSessionStep::Yielded) };
            if !effect.performed(1)? { return Err(ValueError::invariant("JSON session handoff exceeded work").into()); }
            self.session = Some(session);
            Ok(JsonPaidSessionStep::Progress(added(progress, extra)?))
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 } }
    }
    /// 📤️ Quotes the completed value or diagnostic handoff.
    pub fn handoff_demand(&self) -> Option<(RetirementDemand, u64)> { self.session.as_ref()?.handoff_demand() }
    /// 📦️ Hands the original parsed value to its caller; the remaining session must still be retired.
    pub fn take_output(&mut self, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(DslValue, RetainedCloneProgress)>, ValueError> {
        match &mut self.session { Some(session) => session.take_output(control, effect), None => RetainedWorkOutcome { result: Err(ValueError::invariant("JSON session is not ready")), work: 0 } }
    }
    /// ⚠️ Hands the retained parse fault to its caller; the remaining session must still be retired.
    pub fn take_fault(&mut self, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(JsonError, RetainedCloneProgress)>, ValueError> {
        match &mut self.session { Some(session) => session.take_fault(control, effect), None => RetainedWorkOutcome { result: Err(ValueError::invariant("JSON session is not ready")), work: 0 } }
    }
}
