//! 🔗️ Opens and aliases the exact captured UTF-8 allocation in funded Source turns.

use super::{GeometryWireOwner, invalid};
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, OriginalTurnPrimary, StepContext, receive_original_receiving_work, receive_original_retained_work};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{OriginalEffectAction, OriginalEffectAuthority, OriginalEffectCallbackMode, OriginalEffectReply, OriginalEffectReplyComplete, OriginalProjectionProducer, OriginalSourceMode, retained_clone_grant_admits};

type ProjectionAuthority = OriginalEffectAuthority<OriginalProjectionProducer<Vec<u8>, Vec<u8>>>;
pub(super) type ProjectionAction = OriginalEffectAction<RetainedCloneStep, ValueError>;
pub(super) type ProjectionReply = Result<RetainedCloneStep, ValueError>;

impl GeometryWireOwner {
    /// 🌱️ Admits the captured original and stages its alias without copying the UTF-8 buffer.
    pub fn prepare_media_source(&mut self, cx: &mut StepContext<'_>, source: OriginalSourceBinding, body: usize) -> Result<bool, OriginalTurnFailure> {
        if !source.matches(cx) || self.closing || self.receiver.is_some() {
            return Err(invalid("geometry Source admission changed owner").into());
        }
        if self.wire.is_some() { return Ok(true); }
        let mode = OriginalSourceMode::Original;
        if let Some(mut demand) = self.source.demand(mode, body)? {
            let drive = self.source.projection_drive_required_for(mode)?;
            let mut work = self.source.work_demand(mode, body)?;
            if drive {
                let handoff = ProjectionAuthority::reply_handoff_demand()?;
                demand.copy_bytes = demand.copy_bytes.checked_add(handoff.copy_bytes).ok_or_else(|| invalid("geometry Source copy quote overflow"))?;
                demand.depth = demand.depth.max(handoff.depth);
                work = work.checked_add(2).ok_or_else(|| invalid("geometry Source work quote overflow"))?;
            }
            let grant = cx.retained_grant();
            if cx.should_yield() || cx.fuel_remaining() < work || !retained_clone_grant_admits(grant, demand) {
                return Ok(false);
            }
            let Some((result, spent)) = cx.with_original_source_effect(grant, |_, effect| {
                if effect.remaining_work_units().map_err(OriginalTurnPrimary::Value)? < work {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                if drive { return self.drive_source_projection(effect).map_err(OriginalTurnPrimary::Value); }
                let mut answer = None;
                let reply = OriginalEffectReply::borrow(&mut answer).map_err(OriginalTurnPrimary::Value)?;
                drop(self.source.prepare_into(mode, body, effect, reply).map_err(OriginalTurnPrimary::Value)?);
                answer.ok_or_else(|| OriginalTurnPrimary::Value(invalid("geometry Source admission reply absent")))?.map_err(OriginalTurnPrimary::Retirement)
            })? else { return Ok(false); };
            receive_original_receiving_work(cx, RetainedWorkOutcome { result, work: spent })?;
            return Ok(false);
        }

        let take_alias = !self.alias.terminal_is_empty();
        let demand = if take_alias { self.take_alias_demand()? } else { self.alias_demand()? };
        let grant = cx.retained_grant();
        if cx.should_yield() || !retained_clone_grant_admits(grant, demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
            let mut answer = None;
            let reply = OriginalEffectReply::borrow(&mut answer)?;
            drop(if take_alias { self.take_alias_into(effect, reply)? } else { self.alias_into(effect, reply)? });
            answer.ok_or_else(|| invalid("geometry alias admission reply absent"))?
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(self.wire.is_some())
    }

    fn drive_source_projection(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let frame = self.source.projection_frame(effect)?;
        let mut context = frame.context()?;
        let authority = frame.authority()?;
        if !authority.drive(&mut context, effect, &mut self.source_action)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        let Some(paid) = authority.transfer_reply_into(&context, &mut self.source_action, &mut self.source_reply, effect).result? else {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        };
        if !effect.performed(1)? { return Err(invalid("geometry Source reply release exceeded its Work")); }
        let copy = paid.copied_bytes + ProjectionAuthority::reply_release_demand()?.copy_bytes;
        match self.source_reply.take().ok_or_else(|| invalid("geometry Source projection reply absent"))? {
            Ok(step) => {
                let mut progress = step.progress();
                progress.copied_bytes += copy;
                Ok(RetainedCloneStep::Progress(progress))
            }
            Err(error) => {
                let mut progress = error.retained_progress();
                progress.copied_bytes += copy;
                Err(error.with_retained_progress(progress))
            }
        }
    }
}

type RestoreReply<'a> = OriginalEffectReply<'a, RetainedCloneStep, OriginalRetirementFailure>;
type RestoreComplete<'a> = OriginalEffectReplyComplete<'a, RetainedCloneStep, OriginalRetirementFailure>;

/// 🧭️ The next source handback turn and its required ownership authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometrySourceReturnStep {
    Pending,
    OriginalBirth { demand: RetirementDemand, work: u64 },
    NativeEffect { demand: RetirementDemand, work: u64 },
    Returned,
}

impl GeometryWireOwner {
    /// 📤️ Advances Source return only after closing the decoder and all of its aliases.
    pub fn return_media_source(
        &mut self, cx: &mut StepContext<'_>, source: OriginalSourceBinding, body: usize, output: &mut Option<Vec<u8>>,
    ) -> Result<GeometrySourceReturnStep, OriginalTurnFailure> {
        if !self.closing || !source.matches(cx) || self.receiver.is_some() || self.wire.is_some() || !self.alias.terminal_is_empty() {
            return Err(invalid("geometry Source handback retains a reader or changed its owner").into());
        }
        if self.terminal_is_empty() { return Ok(GeometrySourceReturnStep::Returned); }
        if output.is_some() { return Err(invalid("geometry Source handback output is occupied").into()); }
        let mode = OriginalSourceMode::Unique;
        let drive = self.source.projection_drive_required_for(mode)?;
        let failure = self.source.failure().is_some();
        let mut demand = if failure { Some(self.source.failure_demand()) } else { self.source.demand(mode, body)? };
        let work = if drive {
            let handoff = ProjectionAuthority::reply_handoff_demand()?;
            let quote = demand.as_mut().ok_or_else(|| invalid("geometry Source projection lost its quote"))?;
            quote.copy_bytes = quote.copy_bytes.checked_add(handoff.copy_bytes).ok_or_else(|| invalid("geometry handback copy quote overflow"))?;
            quote.depth = quote.depth.max(handoff.depth);
            self.source.work_demand(mode, body)?.checked_add(2).ok_or_else(|| invalid("geometry handback work quote overflow"))?
        } else if failure || demand.is_none() {
            1
        } else {
            self.source.work_demand(mode, body)?
        };
        let frontier = if let Some(demand) = demand {
            if self.source.requires_original_birth() { return Ok(GeometrySourceReturnStep::OriginalBirth { demand, work }); }
            if self.source.requires_original_control() { return Ok(GeometrySourceReturnStep::NativeEffect { demand, work }); }
            demand
        } else { self.source.return_demand() };

        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || cx.fuel_remaining() < work || !retained_clone_grant_admits(grant, frontier) {
            return Ok(GeometrySourceReturnStep::Pending);
        }
        let Some((result, spent)) = cx.with_original_source_effect(grant, |_, effect| {
            if effect.remaining_work_units().map_err(OriginalTurnPrimary::Value)? < work {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            if drive { return self.drive_source_projection(effect).map_err(OriginalTurnPrimary::Value); }
            if failure {
                let mut stored_failure = None;
                let mut answer = None;
                let reply = OriginalEffectReply::borrow(&mut answer).map_err(OriginalTurnPrimary::Value)?;
                drop(self.source.take_failure_into(&mut stored_failure, effect, reply).map_err(OriginalTurnPrimary::Value)?);
                let step = answer.ok_or_else(|| OriginalTurnPrimary::Value(invalid("geometry Source failure reply absent")))?.map_err(OriginalTurnPrimary::Value)?;
                if let Some(error) = stored_failure {
                    return Err(OriginalTurnPrimary::Value(error.with_retained_progress(step.progress())));
                }
                return Ok(step);
            }
            if demand.is_none() {
                let mut answer = None;
                let reply = OriginalEffectReply::borrow(&mut answer).map_err(OriginalTurnPrimary::Value)?;
                drop(self.source.return_into(output, effect, reply).map_err(OriginalTurnPrimary::Value)?);
                return answer.ok_or_else(|| OriginalTurnPrimary::Value(invalid("geometry Source return reply absent")))?.map_err(OriginalTurnPrimary::Value);
            }
            let mut answer = None;
            let reply = OriginalEffectReply::borrow(&mut answer).map_err(OriginalTurnPrimary::Value)?;
            drop(self.source.prepare_into(mode, body, effect, reply).map_err(OriginalTurnPrimary::Value)?);
            answer.ok_or_else(|| OriginalTurnPrimary::Value(invalid("geometry Source handback requires its resident recovery path")))?.map_err(OriginalTurnPrimary::Retirement)
        })? else { return Ok(GeometrySourceReturnStep::Pending); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work: spent })?;
        Ok(if self.terminal_is_empty() { GeometrySourceReturnStep::Returned } else { GeometrySourceReturnStep::Pending })
    }

    /// 🌱️ Births original failure storage on the same native loan before a controlled handback.
    pub fn return_source_original_birth(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> Result<OriginalRetirementPoll, ValueError> {
        let source = self.source_for_return()?;
        if !source.requires_original_birth() { return Err(invalid("geometry Source handback has no original birth selected")); }
        Ok(source.original_birth_step(original, grant))
    }

    /// 🪙️ Advances native handback on the original loan, Work action and resident reply.
    pub fn return_source_original_into<'a>(
        &mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: RestoreReply<'a>,
    ) -> Result<RestoreComplete<'a>, ValueError> {
        let mode = OriginalSourceMode::Unique;
        let source = self.source_for_return()?;
        if !source.requires_original_control() { return Err(invalid("geometry Source handback has no native effect selected")); }
        let invocation = effect.invocation().ok_or_else(|| invalid("geometry Source handback has no original invocation"))?;
        match invocation.mode() {
            OriginalEffectCallbackMode::Receive => source.prepare_original_into(mode, body, original, effect, reply),
            OriginalEffectCallbackMode::Recover => source.recover_prepare_original_into(mode, body, original, effect, reply),
            OriginalEffectCallbackMode::Recorded => Err(invalid("geometry Source handback reply is already recorded")),
        }
    }
}
