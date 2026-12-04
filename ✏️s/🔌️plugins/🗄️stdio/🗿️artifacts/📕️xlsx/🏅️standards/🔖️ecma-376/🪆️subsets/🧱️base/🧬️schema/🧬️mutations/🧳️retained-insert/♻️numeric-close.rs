//! ♻️ Controlled retirement of a returned scalar numeric decision.
use super::{ScalarNumericDecisionReturn, ScalarNumericStage, ScalarNumericStageReturn};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{OriginalEffectReply, OriginalEffectReplyComplete, RetainedCloneClose, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

type Reply<'a> = OriginalEffectReply<'a, RetainedCloneStep, OriginalRetirementFailure>;
type Done<'a> = OriginalEffectReplyComplete<'a, RetainedCloneStep, OriginalRetirementFailure>;

/// ♻️ Owns returned scalar staging until every buffer and native XML node has retired.
pub struct ScalarNumericClose {
    state: Option<ScalarNumericDecisionReturn>,
    stage: Option<ScalarNumericStageReturn>,
    retirement: RetainedCloneClose,
}

impl ScalarNumericClose {
    /// 📏️ Quotes the paid transfer of the exact returned decision custody.
    pub fn receive_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<ScalarNumericDecisionReturn>>() + size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📥️ Moves the actual returned decision into a vacant close owner.
    pub fn receive(state: &mut Option<ScalarNumericDecisionReturn>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if state.is_none() || output.is_some() { return Err(ValueError::invariant("scalar close custody is unavailable")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar close receive exceeded Work")); }
        *output = Some(Self { state: state.take(), stage: None, retirement: RetainedCloneClose::default() });
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    /// ✅️ Reports that no staged ownership or native retirement action remains.
    pub fn terminal_is_empty(&self) -> bool { self.state.is_none() && self.stage.is_none() && self.retirement.is_empty() }

    /// 👶️ Exposes the actual child original-birth requirement.
    pub fn requires_original_birth(&self) -> bool { self.retirement.requires_original_birth() }
    /// 🧵️ Forwards the exact native node birth through its original loan.
    pub fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: semio_framework_value::RetainedCloneGrant) -> semio_framework_value::OriginalRetirementPoll { self.retirement.step_original_birth(original, grant) }

    /// 🎛️ Exposes the actual child original-control requirement.
    pub fn requires_original_control(&self) -> bool { self.retirement.requires_original_control() }

    fn has_node(&self) -> bool {
        self.state.as_ref().is_some_and(|s| s.inputs.node.is_some() || s.row.as_ref().is_some_and(|r| r.row.is_some()))
            || self.stage.as_ref().is_some_and(|s| s.node.is_some())
    }

    /// 📏️ Quotes the next native node, row input, staging, backing or final custody action.
    pub fn next_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.terminal_is_empty() { return Ok((RetirementDemand::default(), 0)); }
        if !self.retirement.is_empty() || self.has_node() {
            return Ok((self.retirement.next_owner_demands::<XmlNode>(self.has_node(), &None, body)?, self.retirement.next_owner_work::<XmlNode>(self.has_node(), &None, body)?));
        }
        let state = self.state.as_ref().ok_or_else(|| ValueError::invariant("scalar close decision custody is absent"))?;
        if let Some(input) = state.row.as_ref().and_then(|row| row.input.as_ref()) {
            let demand = input.close_demand();
            if demand.copy_bytes != 0 || demand.release_bytes != 0 { return Ok((demand, 1)); }
        }
        if self.stage.is_none() { return Ok((ScalarNumericStage::return_demand(), 1)); }
        if let Some(demand) = self.stage.as_ref().expect("checked stage").close_non_node_demand()? { return Ok((demand, 1)); }
        if let Some(demand) = state.close_non_node_demand()? { return Ok((demand, 1)); }
        Ok((RetirementDemand { copy_bytes: size_of::<Option<ScalarNumericDecisionReturn>>() + size_of::<Option<ScalarNumericStageReturn>>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📨️ Relays the actual native node reply, including the same original loan during recovery.
    pub fn close_into<'a>(&mut self, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'a>, recover: bool) -> Result<Done<'a>, ValueError> {
        if !self.retirement.is_empty() {
            return match (original, recover) {
                (Some(loan), false) => self.retirement.step_original_into(loan, body, effect, reply.progress()),
                (Some(loan), true) => self.retirement.recover_step_original_into(loan, body, effect, reply.progress()),
                (None, false) => self.retirement.step_into(body, effect, reply.progress()),
                (None, true) => self.retirement.recover_step_into(body, effect, reply.progress()),
            };
        }
        if recover || original.is_some() { return Err(ValueError::invariant("scalar close has no active native node reply")); }
        let (demand, work) = self.next_demand(body)?;
        if self.terminal_is_empty() { return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default())))); }
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
        if self.has_node() {
            let slot = if self.state.as_ref().is_some_and(|s| s.inputs.node.is_some()) {
                &mut self.state.as_mut().expect("checked scalar state").inputs.node
            } else if self.state.as_ref().and_then(|s| s.row.as_ref()).is_some_and(|r| r.row.is_some()) {
                &mut self.state.as_mut().expect("checked scalar state").row.as_mut().expect("checked scalar row").row
            } else {
                &mut self.stage.as_mut().expect("checked scalar stage").node
            };
            let turn = self.retirement.begin_granted(slot, effect);
            let result = turn.result.and_then(|step| step.ok_or_else(|| ValueError::invariant("scalar node retirement did not start"))).map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into);
            return Ok(reply.complete(result));
        }
        let state = self.state.as_mut().expect("checked scalar state");
        if let Some(input) = state.row.as_mut().and_then(|row| row.input.as_mut()) {
            let demand = input.close_demand();
            if demand.copy_bytes != 0 || demand.release_bytes != 0 { return Ok(reply.complete(input.close(effect).map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into))); }
        }
        if self.stage.is_none() { return Ok(reply.complete(state.stage.take_state(&mut self.stage, effect).map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into))); }
        let stage = self.stage.as_mut().expect("checked scalar stage");
        if stage.close_non_node_demand()?.is_some() { return Ok(reply.complete(stage.close_non_node(effect).map_err(Into::into))); }
        if state.close_non_node_demand()?.is_some() { return Ok(reply.complete(state.close_non_node(effect).map_err(Into::into))); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar close final transfer exceeded Work")); }
        drop(self.stage.take()); drop(self.state.take());
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress(demand)))))
    }
}

impl Drop for ScalarNumericClose {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "scalar numeric close abandoned original custody"); }
}

fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }
}
