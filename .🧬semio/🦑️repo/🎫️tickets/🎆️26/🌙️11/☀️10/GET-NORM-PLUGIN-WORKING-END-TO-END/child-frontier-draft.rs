use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError};
use semio_framework_value_native_decoding::native_decoding::{NativeReceivingConstructionBinding, OriginalEffectReply, OriginalEffectReplyComplete};
use semio_framework_value_native_outcome::OriginalConstructionAcceptedProof;
use semio_framework_value_retirement::retirement::OriginalRetirementFailure;
use std::mem::size_of;

#[derive(Default)]
struct ChildFrontier {
    binding: Option<NativeReceivingConstructionBinding>,
    next: u64,
    outstanding: Option<(u64, NativeReceivingConstructionBinding)>,
    entered: bool,
    entry_binding: Option<NativeReceivingConstructionBinding>,
    invocation: Option<NativeReceivingInvocation>,
}

impl ChildFrontier {
    fn arm_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<NativeReceivingConstructionBinding>>(), depth: 1, ..Default::default() }
    }

    fn arm<'a>(&mut self, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'a, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'a, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        if self.binding.is_some() || self.outstanding.is_some() || self.entered {
            return Ok(reply.complete(Err(ValueError::invariant("frontier already occupied").into())));
        }
        let binding = NativeReceivingConstructionBinding::from_effect(effect)?;
        let demand = Self::arm_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 {
            return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
        }
        if !effect.performed(1)? { return Err(ValueError::invariant("frontier arm exceeded Work")); }
        self.binding = Some(binding);
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
    }

    fn accepted(&self, proof: &OriginalConstructionAcceptedProof<'_>) -> bool {
        self.binding.is_some_and(|binding| binding.action() == proof.action_identity() && binding.work() == proof.work_binding() && binding.work_action() == proof.work_action())
    }

    fn reserve_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<(u64, NativeReceivingConstructionBinding)>>(), depth: 1, ..Default::default() }
    }

    fn reserve<'a>(&mut self, proof: &OriginalConstructionAcceptedProof<'_>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'a, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'a, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        let binding = self.binding.ok_or_else(|| ValueError::invariant("frontier is not armed"))?;
        if !self.accepted(proof) || !binding.work().matches_effect(effect) || self.outstanding.is_some() || self.entered {
            return Ok(reply.complete(Err(ValueError::invariant("frontier reservation changed").into())));
        }
        let reservation = NativeReceivingConstructionBinding::from_effect(effect)?;
        let demand = Self::reserve_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 {
            return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
        }
        if !effect.performed(1)? { return Err(ValueError::invariant("frontier reserve exceeded Work")); }
        self.outstanding = Some((self.next, reservation));
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
    }

    fn entry_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<bool>() + size_of::<Option<NativeReceivingConstructionBinding>>() + 2 * size_of::<Option<NativeReceivingInvocation>>(), depth: 1, ..Default::default() }
    }

    fn enter<'a>(&mut self, invocation: &mut Option<NativeReceivingInvocation>, proof: &OriginalConstructionAcceptedProof<'_>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'a, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'a, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        let (_, binding) = self.outstanding.ok_or_else(|| ValueError::invariant("frontier has no reservation"))?;
        if self.entered || invocation.is_none() || self.invocation.is_some() || self.entry_binding.is_some() || binding.action() != proof.action_identity() || binding.work() != proof.work_binding() || binding.work_action() != proof.work_action() || !binding.work().matches_effect(effect) {
            return Ok(reply.complete(Err(ValueError::invariant("frontier entry changed").into())));
        }
        let entry_binding = NativeReceivingConstructionBinding::from_effect(effect)?;
        let demand = Self::entry_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 {
            return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
        }
        if !effect.performed(1)? { return Err(ValueError::invariant("frontier entry exceeded Work")); }
        self.invocation = invocation.take();
        self.entry_binding = Some(entry_binding);
        self.entered = true;
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
    }
}
