//! 📥️ Original Source receipt and cancellation retirement for the AddSolid payload.
use super::*;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::mem::size_of;

type Payload = add_solid::AddSolid;
type OwnedPayload = add_solid::ring::SourceOwned<Payload>;
type Preparation = add_solid::preparation::AddSolidPreparation;

/// 🧳️ Retains the received payload or its actual controlled retirement frontier.
pub(super) struct AddSolidIngress {
    payload: Option<OwnedPayload>,
    retirement: Option<ControlledRetirement<Payload>>,
    closing: bool,
}

impl AddSolidIngress {
    /// 🌱️ Creates an empty inline owner before any command fields move.
    pub(super) fn new() -> Self { Self { payload: None, retirement: None, closing: false } }

    fn source_turn(cx: &mut StepContext<'_>, run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError>) -> Result<Option<RetainedCloneStep>, OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let Some((turn, observed)) = cx.with_original_source_effect(grant, |_, effect| run(effect))? else { return Ok(None); };
        let mismatch = turn.work != observed;
        let turn = RetainedWorkOutcome { result: turn.result, work: observed };
        let step = semio_framework_job::receive_original_retained_work(cx, turn)?;
        if mismatch { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "solid ingress misreported original Work").with_retained_progress(step.progress()).into()); }
        Ok(Some(step))
    }

    /// 📥️ Moves the actual command only once, leaving it untouched on a refused grant.
    pub(super) fn receive(&mut self, command: &mut Payload, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || self.retirement.is_some() { return Err(ValueError::invariant("solid ingress is closing").into()); }
        if self.payload.is_some() { return Ok(true); }
        let step = Self::source_turn(cx, |effect| add_solid::receive_original_payload(command, &mut self.payload, effect))?;
        Ok(matches!(step, Some(RetainedCloneStep::Complete(_))))
    }

    /// 📤️ Transfers the received payload into the resident preparation under the same Source.
    pub(super) fn prepare(&mut self, output: &mut Option<Preparation>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || self.payload.is_none() || output.is_some() { return Err(ValueError::invariant("solid ingress cannot prepare").into()); }
        let step = Self::source_turn(cx, |effect| Preparation::admit_into(&mut self.payload, output, effect))?;
        Ok(matches!(step, Some(RetainedCloneStep::Complete(_))))
    }

    /// ♻️ Stops new input transfer before original retirement.
    pub(super) fn begin_close(&mut self) { self.closing = true; }
    /// 🪫️ Reports whether both the payload and retirement cursor are gone.
    pub(super) fn terminal_is_empty(&self) -> bool { self.payload.is_none() && self.retirement.is_none() }

    /// 📏️ Quotes the actual selected payload or controlled-retirement frontier.
    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.payload.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<Payload>>() + size_of::<Option<ControlledRetirement<Payload>>>(), depth: 1, ..Default::default() }); }
        if self.retirement.as_ref().is_some_and(|owner| owner.terminal_is_empty()) { return Ok(RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<Payload>>>(), depth: 1, ..Default::default() }); }
        let vacant: Option<Payload> = None;
        semio_plugin::app::plugin_typed_owner_demand(&vacant, &self.retirement, body)
    }

    /// ♻️ Retires one actual payload or controlled cursor step in the job's original Source effect.
    pub(super) fn close_original_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Err(ValueError::invariant("solid ingress must begin close").into()); }
        if let Some(payload) = self.payload.as_mut() {
            let step = payload.retire_into(&mut self.retirement, effect).result?;
            if matches!(step, RetainedCloneStep::Complete(_)) { self.payload = None; }
            return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
        }
        if self.retirement.is_none() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let demand = self.close_demand(effect.grant().maximum_copy_bytes)?;
        if self.retirement.as_ref().is_some_and(|owner| owner.terminal_is_empty()) {
            if !effect.funds(demand, 1)? { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
            if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "solid retirement frame return exceeded its Work").into()); }
            self.retirement = None;
            return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } });
        }
        let owner = self.retirement.as_mut().expect("selected retirement");
        if owner.requires_original_birth() { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "solid payload retirement requires its original birth loan").into()); }
        match owner.step(effect.grant().maximum_copy_bytes, effect) {
            semio_framework_value::RetainedWorkPoll::Pending { .. } => Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }),
            semio_framework_value::RetainedWorkPoll::Complete(turn) => Ok(InteractiveJobCloseStep::Pending { progress: turn.result.map_err(OriginalTurnFailure::from)?.progress() }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::retained_clone::RetainedCloneGrant;

    #[test]
    fn add_solid_ingress_refusal_and_cancel_retire_the_original_payload() {
        let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 128 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(840), Generation(1), grant, || Some(1), 100000, 100000);
        let cancel = caller.admit_alias(grant);
        let mut payload = Payload { name: None, outline: None, holes: None, x: 2.0, y: 3.0, width: 4.0, depth: 5.0, height: 6.0, material_id: String::new(), base_z: None, layers: None, mesh_size: None, axis: None };
        let mut owner = AddSolidIngress::new();
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
        assert!(!caller.turn(denied, |cx| owner.receive(&mut payload, cx)).unwrap());
        assert_eq!((payload.x, payload.width), (2.0, 4.0)); assert!(owner.payload.is_none());
        assert!(caller.turn(grant, |cx| owner.receive(&mut payload, cx)).unwrap());
        assert_eq!((payload.x, payload.width), (0.0, 0.0)); assert_eq!(owner.payload.as_ref().and_then(OwnedPayload::get).unwrap().width, 4.0);
        cancel.cancel_now(); owner.begin_close();
        for _ in 0..512 {
            if owner.terminal_is_empty() { break; }
            caller.turn(grant, |cx| cx.with_original_retirement(|cx| {
                let Some((step, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| owner.close_original_step(effect))? else { return Ok(()); };
                let step = step?; cx.consume_work(work);
                let progress = match step { InteractiveJobCloseStep::Pending { progress } | InteractiveJobCloseStep::Complete { progress } => progress, InteractiveJobCloseStep::Blocked => return Err(ValueError::invariant("solid ingress retirement blocked").into()) };
                cx.consume_retained(progress)?; Ok(())
            })).unwrap();
        }
        assert!(owner.terminal_is_empty()); caller.return_alias(cancel, grant); caller.retire(grant);
    }
}
