//! ♻️ Native Source recipient for complete Curve receiver custody.
use semio_framework_job::{OriginalNativeRetirement, OriginalSourceBinding, OriginalTurnFailure, StepContext, close_original_source_effect_step, receive_original_retained_work};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, factory_ticket_demands, retirement::controlled::controlled_retirement_birth_demand};
use semio_plugin::JsonMemberProjection;
use crate::{curve_receiver::CurveLinearReceiver, curve_receiver_close::CurveReceiverCloseDriver};

/// 🧳️ Owns a Curve receiver, its close driver and the returned parsed projection on one native root.
pub struct CurveReceiverRecipient {
    receiver: CurveLinearReceiver,
    driver: CurveReceiverCloseDriver,
    binding: OriginalSourceBinding,
    body: usize,
    projection: Option<JsonMemberProjection>,
    retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
    closing: bool,
}
impl CurveReceiverRecipient {
    /// 🌱️ Moves matching funded owners into one Source-bound recipient without cloning them.
    pub fn admit(receiver: &mut Option<CurveLinearReceiver>, driver: &mut Option<CurveReceiverCloseDriver>, binding: OriginalSourceBinding, body: usize, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() || body == 0 { return Err(ValueError::invariant("Curve recipient admission needs an empty output and nonzero body").into()); }
        let source = receiver.as_ref().ok_or_else(|| ValueError::invariant("Curve recipient lacks receiver"))?;
        if !source.matches_source(cx, binding) || !driver.as_ref().is_some_and(|driver| driver.matches_receiver(source)) { return Err(ValueError::invariant("Curve recipient changed its receiver or Source").into()); }
        let bytes = std::mem::size_of::<Self>() + std::mem::size_of_val(receiver) + std::mem::size_of_val(driver) + std::mem::size_of_val(output);
        let work = u64::try_from(bytes).ok().and_then(|n| n.checked_add(1)).ok_or_else(|| ValueError::invariant("Curve recipient birth overflow"))?;
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        let issued = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() < work || issued.maximum_items == 0 { return Ok(false); }
        let Some((turn, spent)) = cx.with_original_source_effect(issued, |_, effect| {
            if !effect.funds(demand, work)? || effect.remaining_work_units()? < work { return Ok::<_, ValueError>(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(work)? { return Err(ValueError::invariant("Curve recipient birth exceeded work")); }
            *output = Some(Self { receiver: receiver.take().expect("validated Curve receiver"), driver: driver.take().expect("validated Curve close driver"), binding, body, projection: None, retirement: None, closing: false });
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result: turn, work: spent })?;
        Ok(output.is_some())
    }
    /// 🔎️ Borrows the live receiver only before the native root begins retirement.
    pub fn receiver_mut(&mut self) -> Result<&mut CurveLinearReceiver, ValueError> {
        if self.closing { Err(ValueError::invariant("Curve recipient is closing")) } else { Ok(&mut self.receiver) }
    }
}
impl OriginalNativeRetirement for CurveReceiverRecipient {
    fn close_on_source(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(ValueError::invariant("Curve recipient changed its original Source").into()); }
        if !self.closing {
            if !cx.charge_retirement_retained_item(std::mem::size_of::<bool>(), 0, 0)? { return Ok(false); }
            self.closing = true;
            return Ok(false);
        }
        if !self.receiver.terminal_is_empty() {
            self.driver.close_step(&mut self.receiver, cx, self.binding, self.body, &mut self.projection)?;
            return Ok(false);
        }
        if !self.driver.terminal_is_empty() {
            let issued = cx.retained_grant();
            let Some((turn, work)) = cx.with_original_source_effect(issued, |_, effect| self.driver.finish(&mut self.receiver, effect))? else { return Ok(false); };
            let progress = turn.result?.unwrap_or_default();
            receive_original_retained_work::<ValueError>(cx, RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(progress)), work })?;
            return Ok(false);
        }
        if let Some(ticket) = self.retirement.as_ref() {
            let demand = factory_ticket_demands(ticket, self.body)?;
            close_original_source_effect_step(cx, demand, |effect| semio_framework_value::close_factory_ticket(&mut self.retirement, self.body, effect))?;
        } else if let Some(projection) = self.projection.as_ref() {
            let demand = controlled_retirement_birth_demand(projection)?;
            close_original_source_effect_step(cx, demand, |effect| {
                let turn = semio_framework_value::admit_owned_retirement(&mut self.projection, effect);
                let result = turn.result.map(|born| RetainedCloneStep::Progress(born.map_or_else(Default::default, |(ticket, progress)| { self.retirement = Some(ticket); progress })));
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: turn.work })
            })?;
        }
        Ok(self.terminal_is_empty())
    }
    fn terminal_is_empty(&self) -> bool { self.closing && self.receiver.terminal_is_empty() && self.driver.terminal_is_empty() && self.projection.is_none() && self.retirement.is_none() }
    fn close_requires_execution(&self) -> bool { true }
}
