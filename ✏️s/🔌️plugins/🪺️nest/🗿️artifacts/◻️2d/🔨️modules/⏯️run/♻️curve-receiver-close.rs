//! ♻️ Paid original native close actions for the captured Curve receiver.
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, OriginalTurnPrimary, OriginalNativeDecodeSource, StepContext};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::native_decoding::{NativeReceivingEffect, NativeReceivingEffectPoll, NativeReceivingFailure, NativeRetirementDecodeControl, OriginalSourceTurnIdentity};
use semio_framework_value::retained_clone::{OriginalEffectAuthority, OriginalEffectProducer, OriginalEffectReply, OriginalEffectReplyComplete};
use semio_plugin::JsonMemberProjection;
use crate::curve_receiver::{CurveLinearReceiver, CurveSourceReturn};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target { Receiver, Source }
#[derive(Clone, Copy)]
struct Quote { target: Target, body: usize, demand: RetirementDemand, work: u64, control: bool }
struct Producer { source: OriginalSourceTurnIdentity }
struct Context<'a, 'b> { receiver: &'a mut CurveLinearReceiver, loan: Option<&'a mut OriginalRetirementCloseLoan<'b>>, quote: Quote, source: OriginalSourceTurnIdentity }
impl OriginalEffectProducer for Producer {
    type Output = RetainedCloneStep;
    type Failure = OriginalRetirementFailure;
    type Context<'a, 'b> = Context<'a, 'b> where 'b: 'a;
    fn validate_context<'a, 'b>(&self, context: &Self::Context<'a, 'b>) -> Result<(), ValueError> where 'b: 'a { if self.source == context.source { Ok(()) } else { Err(ValueError::invariant("Curve close changed its Source")) } }
    fn source_turn<'a, 'b>(&self, context: &Self::Context<'a, 'b>) -> Option<OriginalSourceTurnIdentity> where 'b: 'a { Some(context.source) }
    fn receive<'r, 'a, 'b>(&mut self, context: &mut Self::Context<'a, 'b>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'r, Self::Output, Self::Failure>, ValueError> where 'b: 'a {
        match context.quote.target { Target::Receiver => context.receiver.receiver_close(context.loan.as_deref_mut(), context.quote.body, effect, reply), Target::Source => context.receiver.source_close(context.loan.as_deref_mut().ok_or_else(|| ValueError::invariant("Curve source close requires original loan"))?, context.quote.body, effect, reply) }
    }
    fn recover<'r, 'a, 'b>(&mut self, context: &mut Self::Context<'a, 'b>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'r, Self::Output, Self::Failure>, ValueError> where 'b: 'a { self.receive(context, effect, reply) }
}

/// 🧳️ Holds the exact native close action until its result has settled on the same Source.
pub struct CurveReceiverCloseDriver { authority: Option<OriginalEffectAuthority<Producer>>, frame: NativeReceivingEffect<OriginalRetirementFailure>, receiver_id: u64, quote: Option<Quote>, outcome: Option<OriginalNativeDecodeSource> }
impl CurveReceiverCloseDriver {
    pub(crate) fn matches_receiver(&self, receiver: &CurveLinearReceiver) -> bool { self.receiver_id == receiver.identity() }
    /// 📏️ Quotes the fixed close driver and producer authority.
    pub fn admission_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
    /// 🌱️ Admits the native driver on the original funded Source.
    pub fn admit(receiver: &CurveLinearReceiver, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, semio_framework_value::RetainedCloneProgress)>, ValueError> {
        let before = effect.performed_work();
        let result = (|| { let source = effect.work_source_turn().ok_or_else(|| ValueError::invariant("Curve close driver needs original Source"))?; if source != receiver.source_turn() { return Err(ValueError::invariant("Curve close driver changed original Source")); } let demand = Self::admission_demand(); let work = demand.copy_bytes as u64 + 1; if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? || effect.remaining_work_units()? < work { return Ok(None); } if !effect.performed(work)? { return Err(ValueError::invariant("Curve close driver birth exceeded Work")); } Ok(Some((Self { authority: Some(OriginalEffectAuthority::new(Producer { source })), frame: NativeReceivingEffect::default(), receiver_id: receiver.identity(), quote: None, outcome: None }, semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))) })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(before) }
    }
    fn drive(authority: &mut Option<OriginalEffectAuthority<Producer>>, frame: &mut NativeReceivingEffect<OriginalRetirementFailure>, slot: &mut Option<Quote>, receiver: &mut CurveLinearReceiver, native: &mut NativeRetirementDecodeControl<'_, '_>, quote: Quote) -> Result<NativeReceivingEffectPoll<OriginalRetirementFailure>, ValueError> {
        let quote = *slot.get_or_insert(quote);
        let source = native.original_work_source_turn()?.ok_or_else(|| ValueError::invariant("Curve close lost original Source"))?;
        let authority = authority.as_mut().ok_or_else(|| ValueError::invariant("Curve close authority returned"))?;
        let poll = native.receive_original_effect(quote.demand, quote.work, frame, authority, |native, effect, authority, action| {
            if quote.control { native.with_original_close(|loan| { let mut context = Context { receiver, loan: Some(loan), quote, source }; authority.drive(&mut context, effect, action) }) }
            else { let mut context = Context { receiver, loan: None, quote, source }; authority.drive(&mut context, effect, action) }
        })?;
        if matches!(poll, NativeReceivingEffectPoll::Complete(_)) { *slot = None; }
        Ok(poll)
    }
    /// 🛑️ Advances cancellation, native close, and exact parsed-source handback.
    pub fn close_step(&mut self, receiver: &mut CurveLinearReceiver, cx: &mut StepContext<'_>, binding: OriginalSourceBinding, body: usize, output: &mut Option<JsonMemberProjection>) -> Result<bool, OriginalTurnFailure> {
        if self.receiver_id != receiver.identity() || !receiver.matches_source(cx, binding) { return Err(ValueError::invariant("Curve close changed original command").into()); }
        receiver.begin_close();
        if self.outcome.is_some() {
            let bytes = std::mem::size_of_val(&self.outcome).checked_mul(2).ok_or_else(|| ValueError::invariant("Curve close outcome quote overflow"))?;
            let work = u64::try_from(bytes).ok().and_then(|n| n.checked_add(1)).ok_or_else(|| ValueError::invariant("Curve close outcome work overflow"))?;
            let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
            if cx.retirement_should_yield() { return Ok(false); }
            if cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) {
                if cx.original_source_total_grant().maximum_depth == 0 || !progress.fits(cx.original_source_total_grant()) { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "Curve close outcome exceeds remaining Source grant").into()); }
                return Ok(false);
            }
            if cx.fuel_remaining() < work { return Ok(false); }
            cx.retained_progress().checked_add(progress)?;
            let outcome = self.outcome.take().expect("retained Curve close outcome");
            cx.consume_fuel(work);
            let receipt = cx.consume_retained(progress);
            if outcome.is_refused() { let mut failure = OriginalTurnFailure::from(OriginalTurnPrimary::NativeDecoderSource(outcome)); failure.effects = progress; failure.receipt_refusal = receipt.err(); return Err(failure); }
            receipt?;
            let call = outcome.call.map_err(|_| ValueError::invariant("Curve close outcome lost its call"))?;
            match call.into_poll() { RetainedWorkPoll::Pending { work } => cx.consume_work(work), RetainedWorkPoll::Complete(turn) => { cx.consume_work(turn.work); turn.result.map_err(OriginalTurnPrimary::NativeDecoder)?; } }
            return Ok(false);
        }
        let grant = cx.retained_grant();
        if self.quote.is_none() && receiver.recovery_pending() {
            let work = cx.fuel_remaining().saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK);
            if cx.retirement_should_yield() || work == 0 { return Ok(false); }
            cx.with_native_retirement_receiving_value(&mut self.outcome, (grant, work), |native, _, _| Ok(receiver.recover(native).into()))?;
            return Ok(false);
        }
        let source_frontier = if self.quote.is_none() && receiver.receiver_closed() { Some(receiver.return_source(cx, binding, body, output)?) } else { None };
        if matches!(source_frontier, Some(CurveSourceReturn::Returned)) { return Ok(receiver.terminal_is_empty()); }
        let (birth, quote) = if let Some(quote) = self.quote { (false, quote) } else if !receiver.receiver_closed() { (receiver.receiver_requires_birth(), Quote { target: Target::Receiver, body, demand: receiver.receiver_close_demand(body)?, work: receiver.receiver_close_work(body)?, control: receiver.receiver_requires_control() }) } else { match source_frontier.unwrap() { CurveSourceReturn::Pending => return Ok(false), CurveSourceReturn::OriginalBirth { demand, work } => (true, Quote { target: Target::Source, body, demand, work, control: true }), CurveSourceReturn::NativeEffect { demand, work } => (false, Quote { target: Target::Source, body, demand, work, control: true }), CurveSourceReturn::Returned => unreachable!() } };
        if cx.retirement_should_yield() { return Ok(false); }
        let work = quote.work.checked_add(semio_framework_value::ORIGINAL_INVOCATION_WORK).ok_or_else(|| ValueError::invariant("Curve close work quote overflow"))?;
        let (issued, _) = StepContext::native_retirement_quote(quote.demand, work);
        let Self { authority, frame, quote: slot, outcome, .. } = self;
        cx.with_native_retirement_receiving_value(outcome, (issued, work), |native, issued, _| {
            if birth { let poll = native.with_original_close(|loan| match quote.target { Target::Receiver => Ok(receiver.receiver_birth(loan, issued)), Target::Source => receiver.source_birth(loan, issued) })?; return Ok(poll.map_err(NativeReceivingFailure::from).into()); }
            let poll = Self::drive(authority, frame, slot, receiver, native, quote)?;
            let poll = match poll { NativeReceivingEffectPoll::Pending { work } => RetainedWorkPoll::Pending { work }, NativeReceivingEffectPoll::Complete(turn) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(NativeReceivingFailure::from), work: turn.work }) };
            Ok(poll.into())
        })?;
        Ok(false)
    }
    /// 📏️ Quotes returning the idle producer authority.
    pub fn return_demand() -> Result<RetirementDemand, ValueError> { OriginalEffectAuthority::<Producer>::producer_transfer_demand() }
    /// 📤️ Returns the idle producer under the original paid effect before the shell is retired.
    pub fn finish(&mut self, receiver: &mut CurveLinearReceiver, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<semio_framework_value::RetainedCloneProgress>, ValueError> {
        let before = effect.performed_work();
        let result = (|| { if self.receiver_id != receiver.identity() || !receiver.terminal_is_empty() || self.quote.is_some() || !self.frame.has_no_retained_custody() || self.outcome.is_some() { return Err(ValueError::invariant("Curve close still owns an action")); } let source = effect.work_source_turn().ok_or_else(|| ValueError::invariant("Curve close return needs original Source"))?; let quote = Quote { target: Target::Receiver, body: 0, demand: RetirementDemand::default(), work: 0, control: false }; let context = Context { receiver, loan: None, quote, source }; let mut output = None; let turn = OriginalEffectAuthority::transfer_producer(&mut self.authority, &context, &mut output, effect); let progress = turn.result?; drop(output); Ok(progress) })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(before) }
    }
    /// ✅️ Reports the driver has returned its producer.
    pub fn terminal_is_empty(&self) -> bool { self.authority.is_none() && self.quote.is_none() && self.frame.has_no_retained_custody() && self.outcome.is_none() }
}
