//! ♻️ Controlled reclamation of a projected alias inside a retired owner.

use super::RetainedOwnedProjection;
use crate::{
    OriginalRetirementCloseLoan, OriginalRetirementFailure, RetainedAllocationEffect, RetainedWorkPoll,
    RetirementDemand, ValueError,
    retained_clone::{OriginalEffectCallbackMode, OriginalEffectInvocationIdentity, OriginalEffectReply,
        OriginalEffectReplyComplete, RetainedCloneGrant, RetainedCloneStep},
    retirement::{RetireOwned, RetirementCursor, RetirementStep},
};
use std::mem::{ManuallyDrop, size_of};

type AliasReply = Result<RetainedCloneStep, OriginalRetirementFailure>;
type CloseReply<'r> = OriginalEffectReply<'r, RetirementStep, OriginalRetirementFailure>;
type CloseResult<'r> = Result<OriginalEffectReplyComplete<'r, RetirementStep, OriginalRetirementFailure>, ValueError>;

/// 🧷️ Keeps the selected projection and its reply resident until the original action settles.
pub struct ProjectionRetirement<T: ?Sized + Sync> {
    projection: RetainedOwnedProjection<T>,
    reply: ManuallyDrop<Option<AliasReply>>,
    invocation: Option<(OriginalEffectInvocationIdentity, bool, u128)>,
}

impl<T: ?Sized + Sync + 'static> RetireOwned for RetainedOwnedProjection<T> {
    type RetirementCursor = ProjectionRetirement<T>;

    fn retirement_seed(self) -> Self::RetirementCursor {
        ProjectionRetirement { projection: self, reply: ManuallyDrop::new(None), invocation: None }
    }

    fn controlled_retirement_supported() -> bool { true }
}

impl<T: ?Sized + Sync> ProjectionRetirement<T> {
    fn close<'r>(
        &mut self,
        original: Option<&mut OriginalRetirementCloseLoan<'_>>,
        recover: bool,
        body: usize,
        effect: &mut RetainedAllocationEffect<'_>,
        reply: CloseReply<'r>,
    ) -> CloseResult<'r> {
        let invocation = effect.invocation().ok_or_else(|| ValueError::invariant("projection close lacks its original invocation"))?;
        let mode = if recover { OriginalEffectCallbackMode::Recover } else { OriginalEffectCallbackMode::Receive };
        if invocation.mode() != mode {
            return Err(ValueError::invariant("projection close changed invocation mode"));
        }
        let identity = invocation.identity();
        let original_route = original.is_some();
        let start = match self.invocation {
            Some((selected, route, start)) if recover && selected == identity && route == original_route => start,
            Some(_) => return Err(ValueError::invariant("projection close changed original action")),
            None if recover => return Err(ValueError::invariant("projection close has no pending action")),
            None => {
                let start = effect.performed_work();
                self.invocation = Some((identity, original_route, start));
                start
            }
        };
        if self.reply.is_none() {
            let child_reply = OriginalEffectReply::borrow(&mut *self.reply)?;
            let delivered = match (original, recover) {
                (None, false) => self.projection.close_into(body, effect, child_reply)?,
                (None, true) => self.projection.recover_close_into(body, effect, child_reply)?,
                (Some(original), false) => self.projection.close_original_into(original, body, effect, child_reply)?,
                (Some(original), true) => self.projection.recover_close_original_into(original, body, effect, child_reply)?,
            };
            drop(delivered);
        }
        let work = effect.performed_work().checked_sub(start).ok_or_else(|| ValueError::invariant("projection close work regressed"))?;
        let Some(result) = self.reply.take() else { return Ok(reply.pending()) };
        self.invocation = None;
        let result = result.map(|step| match step {
            RetainedCloneStep::Complete(progress) if progress == Default::default() && self.terminal_is_empty() => RetirementStep::Complete(work),
            RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress) => RetirementStep::Progress(progress, work),
        });
        Ok(reply.complete(result))
    }
}

impl<T: ?Sized + Sync> RetirementCursor for ProjectionRetirement<T> {
    fn close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: CloseReply<'r>) -> CloseResult<'r> {
        self.close(None, false, body, effect, reply)
    }

    fn recover_close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: CloseReply<'r>) -> CloseResult<'r> {
        self.close(None, true, body, effect, reply)
    }

    fn close_original_into<'r>(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: CloseReply<'r>) -> CloseResult<'r> {
        self.close(Some(original), false, body, effect, reply)
    }

    fn recover_close_original_into<'r>(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: CloseReply<'r>) -> CloseResult<'r> {
        self.close(Some(original), true, body, effect, reply)
    }

    fn requires_original_birth(&self) -> bool {
        self.invocation.is_none() && self.projection.requires_original_birth()
    }

    fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> RetirementStep {
        if self.invocation.is_some() {
            return RetirementStep::Failure(ValueError::invariant("projection close action must settle before original birth").into(), 0);
        }
        match self.projection.close_original_birth_step(original, grant) {
            RetainedWorkPoll::Pending { work } => RetirementStep::Pending(work),
            RetainedWorkPoll::Complete(turn) => match turn.result {
                Ok(step) => RetirementStep::Progress(step.progress(), turn.work),
                Err(error) => RetirementStep::Failure(error, turn.work),
            },
        }
    }

    fn requires_original_control(&self) -> bool {
        self.invocation.map_or_else(|| self.projection.requires_original_control(), |(_, selected, _)| selected)
    }

    fn next_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.projection.close_demand(body)
    }

    fn next_computational_work(&self, body: usize) -> Result<u64, ValueError> {
        self.projection.close_work_demand(body)
    }

    fn next_work_byte_demand(&self) -> Result<usize, ValueError> {
        self.projection.next_close_copy_byte_demand()
    }

    fn next_selected_work_byte_demand(&self, body: usize) -> Result<usize, ValueError> {
        Ok(self.next_demand(body)?.copy_bytes)
    }

    fn next_depth_demand(&self) -> Result<usize, ValueError> {
        self.projection.next_close_depth_demand()
    }

    fn next_birth_bytes(&self, body: usize) -> Option<usize> {
        self.projection.next_close_capacity_byte_demand(body).ok()
    }

    fn next_close_byte_demand(&self) -> Option<usize> {
        self.projection.next_close_release_byte_demand().ok()
    }

    fn allows_admitted_narrow_work(&self) -> bool { !self.projection.terminal_is_empty() }

    fn terminal_is_empty(&self) -> bool {
        self.projection.terminal_is_empty() && self.reply.is_none() && self.invocation.is_none()
    }

    fn terminal_release_bytes(&self) -> Option<usize> {
        self.terminal_is_empty().then_some(size_of::<Self>())
    }
}

impl<T: ?Sized + Sync> Drop for ProjectionRetirement<T> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "projection retirement retains its original alias or reply");
    }
}
