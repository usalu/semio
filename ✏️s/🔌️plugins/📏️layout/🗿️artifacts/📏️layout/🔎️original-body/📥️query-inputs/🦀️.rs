//! 📥️ Exact protected query inputs stay with the bounded job until paid retirement.
use super::{ActorId, OwnedSlot, RetirementDemand, ValueError};
use semio_framework_job::{close_original_effect_step, OriginalTurnFailure, StepContext};

pub(super) struct LayoutQueryInputs {
    request: OwnedSlot<Vec<u8>>,
    actor: OwnedSlot<ActorId>,
}

impl LayoutQueryInputs {
    pub(super) fn take(request: &mut Option<Vec<u8>>, actor: &mut Option<ActorId>) -> Self {
        let mut inputs = Self { request: OwnedSlot::default(), actor: OwnedSlot::default() };
        *inputs.request.value = request.take();
        *inputs.actor.value = actor.take();
        inputs
    }

    pub(super) fn request(&self) -> Option<&[u8]> {
        self.request.value.as_deref()
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.request.terminal_is_empty() && self.actor.terminal_is_empty()
    }

    pub(super) fn retirement_demands(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.request.terminal_is_empty() {
            self.actor.close_demands(copy)
        } else {
            self.request.close_demands(copy)
        }
    }

    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.terminal_is_empty() {
            return Ok(true);
        }
        let demand = self.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
        close_original_effect_step(cx, demand, |effect| {
            let poll = if self.request.terminal_is_empty() { self.actor.close_step(effect) } else { self.request.close_step(effect) };
            poll.map(semio_framework_value::RetainedCloneStep::Progress)
        })?;
        Ok(self.terminal_is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;

    #[test]
    fn exact_inputs_stay_owned_until_funded_close() {
        let wire = include_bytes!("../replay-admission.json");
        let fixture: serde_json::Value = serde_json::from_slice(wire).unwrap();
        let mut request = Some(wire.to_vec());
        let mut actor = Some(ActorId(fixture["actor"].as_str().unwrap().into()));
        let request_address = request.as_ref().unwrap().as_ptr();
        let actor_address = actor.as_ref().unwrap().0.as_ptr();
        let mut inputs = LayoutQueryInputs::take(&mut request, &mut actor);
        assert!(request.is_none() && actor.is_none());
        assert_eq!(inputs.request(), Some(wire.as_slice()));
        assert_eq!(inputs.request().unwrap().as_ptr(), request_address);
        assert_eq!(inputs.actor.value.as_ref().unwrap().0.as_ptr(), actor_address);

        let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(1451), Generation(1), grant, || Some(1), 100000, 1000000);
        for epoch in 1..64 {
            if caller
                .turn(grant, |cx| {
                    cx.bind_original_source_epoch(epoch)?;
                    inputs.close_step(cx)
                })
                .unwrap()
            {
                break;
            }
        }
        assert!(inputs.terminal_is_empty());
        caller.retire(grant);
    }
}
