//! 🎟️ Paid JSON decoding and one-way handoff for an original captured payload.

pub use semio_framework_pack_json::{JsonError, JsonPaidSessionDemand, JsonPaidSessionStep, JsonReadLimits};
use semio_framework_pack_json::{JsonMemberPolicy, JsonPaidGrammarReceiver, JsonPaidGrammarSession, JsonReadSource, Value};
use semio_framework_value::{native_decoding::NativeDecodeControl, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retirement::RetireOwned};
use super::CapturedPayloadJsonSource;
use std::mem::size_of;

type Receiver = JsonPaidGrammarReceiver<Value>;
type Session = JsonPaidGrammarSession<Value>;
type Step = RetainedWorkOutcome<JsonPaidSessionStep, JsonError>;
type Handoff<T> = RetainedWorkOutcome<Option<(T, RetainedCloneProgress)>, ValueError>;

pub struct CapturedJsonSession {
    session: Option<Session>,
    receiver: Option<Receiver>,
    source: Box<CapturedPayloadJsonSource>,
    limits: JsonReadLimits,
}

impl CapturedJsonSession {
    /// 📏️ Quotes the fixed session and stable source owner before any retained mutation.
    pub fn admission_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<CapturedPayloadJsonSource>(), capacity_bytes: size_of::<CapturedPayloadJsonSource>(), depth: 1, ..Default::default() }
    }

    /// 🌱️ Transfers the original source only after its fixed owner and allocation are funded.
    pub fn admit(source: &mut Option<CapturedPayloadJsonSource>, limits: JsonReadLimits, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Handoff<Self> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            let demand = Self::admission_demand();
            let work = u64::try_from(demand.copy_bytes).ok().and_then(|bytes| bytes.checked_add(1)).ok_or_else(|| ValueError::invariant("captured JSON session admission work overflow"))?;
            if effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
            let length = source.as_ref().ok_or_else(|| ValueError::invariant("JSON session has no captured source"))?.byte_len();
            if length as u128 > u128::from(limits.maximum_bytes) {
                return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "captured JSON exceeds its caller limit"));
            }
            control.checkpoint()?;
            if !effect.performed(work)? { return Err(ValueError::invariant("captured JSON session exceeded its admission work")); }
            let source = Box::new(source.take().ok_or_else(|| ValueError::invariant("captured JSON source was already transferred"))?);
            let session = Self { session: None, receiver: None, source, limits };
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() };
            Ok(Some((session, progress)))
        })();
        match effect.performed_since(boundary) {
            Ok(work) => RetainedWorkOutcome { result, work },
            Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 },
        }
    }

    /// 🔍️ Quotes the next receiver, grammar or source step without reading payload bytes.
    pub fn next_demand(&self) -> Result<Option<JsonPaidSessionDemand>, JsonError> {
        if let Some(session) = self.session.as_ref() {
            return session.next_demand(&*self.source);
        }
        let (retained, work) = if self.receiver.is_some() {
            (Session::constructor_demand(), Session::constructor_work()?)
        } else {
            (Receiver::constructor_demand(), Receiver::constructor_work()?)
        };
        Ok(Some(JsonPaidSessionDemand { retained, minimum_work: work, exact_work: Some(work) }))
    }

    /// 🧭️ Advances one paid receiver or grammar turn.
    pub fn advance(&mut self, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Step {
        if let Some(session) = self.session.as_mut() {
            return session.advance(&*self.source, control, effect);
        }
        if self.receiver.is_some() {
            let turn = Session::admit(&mut self.receiver, control, effect);
            return settle_admission(turn, &mut self.session);
        }
        let turn = Receiver::admit(&*self.source, JsonMemberPolicy::Reject, self.limits, control, effect);
        settle_admission(turn, &mut self.receiver)
    }

    /// 📤️ Quotes the ready output transfer from this exact paid session.
    pub fn handoff_demand(&self) -> Option<(RetirementDemand, u64)> {
        self.session.as_ref()?.handoff_demand()
    }

    /// 🎁️ Hands off the completed JSON value under the caller's retained grant.
    pub fn take_output(&mut self, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Handoff<Value> {
        self.session.as_mut().map_or_else(
            || RetainedWorkOutcome { result: Err(ValueError::invariant("captured JSON session is not ready")), work: 0 },
            |session| session.take_output(control, effect),
        )
    }

    /// 🚨️ Reads the diagnostic retained by the original grammar session.
    pub fn fault(&self) -> Option<&JsonError> { self.session.as_ref()?.fault() }

    /// 📬️ Transfers the retained diagnostic through the same paid handoff as its value.
    pub fn take_fault(&mut self, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Handoff<JsonError> {
        self.session.as_mut().map_or_else(
            || RetainedWorkOutcome { result: Err(ValueError::invariant("captured JSON session has no fault")), work: 0 },
            |session| session.take_fault(control, effect),
        )
    }
}

fn settle_admission<T>(turn: Handoff<T>, owner: &mut Option<T>) -> Step {
    let result = turn.result.map(|admitted| match admitted {
        Some((next, progress)) => {
            *owner = Some(next);
            JsonPaidSessionStep::Progress(progress)
        }
        None => JsonPaidSessionStep::Yielded,
    }).map_err(Into::into);
    RetainedWorkOutcome { result, work: turn.work }
}

impl RetireOwned for CapturedJsonSession {
    type RetirementCursor = semio_framework_value::retirement_fields_type!(Option<Session>, Option<Receiver>, Box<CapturedPayloadJsonSource>);
    fn retirement_seed(self) -> Self::RetirementCursor {
        semio_framework_value::retirement_fields_seed!(self.session, self.receiver, self.source)
    }

    fn controlled_retirement_supported() -> bool {
        Session::controlled_retirement_supported() && Receiver::controlled_retirement_supported() && CapturedPayloadJsonSource::controlled_retirement_supported()
    }
}
