//! ♻️ Controlled retirement of a retained original projection.
use super::RetainedOwnedProjection;
use crate::{retained_clone::{OriginalEffectCallbackMode, OriginalEffectInvocationIdentity, OriginalEffectReply, OriginalEffectReplyComplete, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}, OriginalRetirementCloseLoan, OriginalRetirementFailure, RetainedAllocationEffect, RetainedWorkPoll, RetirementDemand, ValueError};
use crate::retirement::{RetireOwned, RetirementCursor, RetirementStep};
use std::mem::{ManuallyDrop, size_of};

/// ♻️ Retains the projection and any unsettled original reply until paid closure.
pub struct ProjectionRetirement<T: ?Sized + Sync + 'static> {
    owner: ManuallyDrop<RetainedOwnedProjection<T>>,
    reply: ManuallyDrop<Option<Result<RetainedCloneStep, OriginalRetirementFailure>>>,
    invocation: Option<(OriginalEffectInvocationIdentity, bool, u128)>,
}
impl<T: ?Sized + Sync + 'static> ProjectionRetirement<T> {
    fn close_borrowed<'r>(&mut self, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetirementStep, OriginalRetirementFailure>, recover: bool) -> Result<OriginalEffectReplyComplete<'r, RetirementStep, OriginalRetirementFailure>, ValueError> {
        if self.reply.is_some() && self.invocation.is_none() { return Err(ValueError::invariant("projection reply lost its invocation")); }
        let invocation = effect.invocation().ok_or_else(|| ValueError::invariant("projection close lacks its original invocation"))?;
        let mode = if recover { OriginalEffectCallbackMode::Recover } else { OriginalEffectCallbackMode::Receive };
        if invocation.mode() != mode { return Err(ValueError::invariant("projection close changed invocation mode")); }
        let identity = invocation.identity();
        let is_original = original.is_some();
        let start = match self.invocation {
            Some((selected, was_original, start)) if recover && selected == identity && was_original == is_original => start,
            Some(_) => return Err(ValueError::invariant("projection close changed original action")),
            None if recover => return Err(ValueError::invariant("projection close has no pending action")),
            None => { let start = effect.performed_work(); self.invocation = Some((identity, is_original, start)); start }
        };
        if self.reply.is_none() {
            let inner = OriginalEffectReply::borrow(&mut *self.reply)?;
            let done = match (original, recover) {
                (None, false) => self.owner.close_into(body, effect, inner)?,
                (None, true) => self.owner.recover_close_into(body, effect, inner)?,
                (Some(original), false) => self.owner.close_original_into(original, body, effect, inner)?,
                (Some(original), true) => self.owner.recover_close_original_into(original, body, effect, inner)?,
            };
            drop(done);
        }
        if self.reply.is_none() { return Ok(reply.pending()); }
        let work = effect.performed_work().checked_sub(start).ok_or_else(|| ValueError::invariant("projection close work regressed"))?;
        let result = self.reply.take().expect("projection reply selected");
        self.invocation = None;
        Ok(reply.complete(result.map(|step| match step {
            RetainedCloneStep::Complete(progress) if progress == RetainedCloneProgress::default() => RetirementStep::Complete(work),
            RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress) => RetirementStep::Progress(progress, work),
        })))
    }
}
impl<T: ?Sized + Sync + 'static> RetirementCursor for ProjectionRetirement<T> {
    fn close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetirementStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetirementStep, OriginalRetirementFailure>, ValueError> { self.close_borrowed(None, body, effect, reply, false) }
    fn recover_close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetirementStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetirementStep, OriginalRetirementFailure>, ValueError> { self.close_borrowed(None, body, effect, reply, true) }
    fn close_original_into<'r>(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetirementStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetirementStep, OriginalRetirementFailure>, ValueError> { self.close_borrowed(Some(original), body, effect, reply, false) }
    fn recover_close_original_into<'r>(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetirementStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetirementStep, OriginalRetirementFailure>, ValueError> { self.close_borrowed(Some(original), body, effect, reply, true) }
    fn requires_original_birth(&self) -> bool { self.invocation.is_none() && self.owner.requires_original_birth() }
    fn requires_original_control(&self) -> bool { self.invocation.map(|(_, original, _)| original).unwrap_or_else(|| self.owner.requires_original_control()) }
    fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> RetirementStep {
        if self.invocation.is_some() { return RetirementStep::Failure(ValueError::invariant("projection action must settle before original birth").into(), 0); }
        match self.owner.close_original_birth_step(original, grant) {
            RetainedWorkPoll::Pending { work } => RetirementStep::Pending(work),
            RetainedWorkPoll::Complete(turn) => match turn.result {
                Err(error) => RetirementStep::Failure(error, turn.work),
                Ok(RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress)) => RetirementStep::Progress(progress, turn.work),
            }
        }
    }
    fn next_computational_work(&self, body: usize) -> Result<u64, ValueError> { self.owner.close_work_demand(body) }
    fn next_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.owner.close_demand(body) }
    fn terminal_is_empty(&self) -> bool { self.owner.terminal_is_empty() && self.reply.is_none() && self.invocation.is_none() }
    fn next_work_byte_demand(&self) -> Result<usize, ValueError> { self.owner.next_close_copy_byte_demand() }
    fn next_selected_work_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.owner.close_demand(body)?.copy_bytes) }
    fn allows_admitted_narrow_work(&self) -> bool { !self.owner.terminal_is_empty() }
    fn next_birth_bytes(&self, body: usize) -> Option<usize> { self.owner.next_close_capacity_byte_demand(body).ok() }
    fn next_close_byte_demand(&self) -> Option<usize> { self.owner.next_close_release_byte_demand().ok() }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { self.owner.next_close_depth_demand() }
    fn terminal_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
}
impl<T: ?Sized + Sync + 'static> Drop for ProjectionRetirement<T> {
    fn drop(&mut self) {
        let empty = self.terminal_is_empty();
        assert!(std::thread::panicking() || empty, "projection retirement retains its original reply or alias");
        if empty { unsafe { ManuallyDrop::drop(&mut self.owner); ManuallyDrop::drop(&mut self.reply); } }
    }
}
impl<T: ?Sized + Sync + 'static> RetireOwned for RetainedOwnedProjection<T> {
    type RetirementCursor = ProjectionRetirement<T>;
    fn retirement_seed(self) -> Self::RetirementCursor { ProjectionRetirement { owner: ManuallyDrop::new(self), reply: ManuallyDrop::new(None), invocation: None } }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<ProjectionRetirement<T>>()) }
    fn controlled_retirement_supported() -> bool { true }
}
