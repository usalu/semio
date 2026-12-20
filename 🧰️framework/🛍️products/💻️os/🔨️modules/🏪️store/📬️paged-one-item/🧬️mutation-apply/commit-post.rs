//! 🧾 Drives one physical commit, its authenticated Post and the original frame handoff.
use super::*;
use semio_framework_value::{OriginalReceivingPrimary,native_decoding::NativeReceivingEffectState};use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;

#[derive(Clone, Copy)]
enum Step { Commit, Acknowledge, Transfer }

#[derive(Clone, Copy)]
pub(super) struct CommitPost {
    body: usize,
    physical: (RetirementDemand, u64),
    acknowledgement: (RetirementDemand, u64),
    recorded: Option<RetainedCloneProgress>,
}

impl CommitPost {
    pub(super) fn birth_demand() -> RetirementDemand { scalar(size_of::<Option<Self>>()) }

    pub(super) fn new(body: usize, physical: RetirementDemand, physical_work: u64, mut ack: RetirementDemand, work: u64) -> Result<Self, ValueError> {
        ack.copy_bytes = ack.copy_bytes.checked_add(size_of::<Option<RetainedCloneProgress>>()).ok_or_else(|| fault("typed Post quote overflow"))?;
        let work = work.checked_add(1).ok_or_else(|| fault("typed Post work overflow"))?;
        Ok(Self { body, physical: (physical, physical_work), acknowledgement: (ack, work), recorded: None })
    }
}

pub(super) enum CommitPostControl<'turn, 'operation, 'source> {
    Live(&'turn mut NativeDecodeControl<'source>, RetainedCloneGrant),
    Closing(&'turn mut NativeRetirementDecodeControl<'operation, 'source>),
}

fn keep_failure(failure: semio_framework_value::native_decoding::NativeReceivingEffectFailure<OriginalRetirementFailure>) -> OriginalReceivingPrimary {
    let mut receiving = failure.receiving;
    receiving.retirement_failure = failure.child;
    if receiving.work_refusal.is_none() { receiving.work_refusal = failure.work_refusal; }
    if receiving.primary.is_none() { receiving.primary = failure.producer_refusal; }
    receiving
}

impl<S: SnapshotProjection, M: RetainedMutation<S>> MutationApplyEdit<S, M> {
    fn commit_post_step(&self, post: CommitPost) -> Step {
        let raw = &self.semantic_effect;
        if raw.transfer_ready() { return Step::Transfer; }
        if raw.settled_receipt_binding().is_none() { return Step::Commit; }
        if self.original_close_effect.has_pending_recovery()
            || post.recorded.is_none() && self.plan.as_ref().is_some_and(|plan| plan.commit_post_pending())
        {
            return Step::Acknowledge;
        }
        Step::Transfer
    }

    pub(super) fn commit_post_demand(&self, post: CommitPost) -> Result<RetirementDemand, ValueError> {
        Ok(match self.commit_post_step(post) {
            Step::Commit => post.physical.0,
            Step::Acknowledge => post.acknowledgement.0,
            Step::Transfer => {
                let mut demand = NativeReceivingEffect::<OriginalRetirementFailure>::retained_outcome_transfer_demand()?;
                demand.copy_bytes = demand.copy_bytes.checked_add(CommitPost::birth_demand().copy_bytes).ok_or_else(|| fault("tracked Post transfer extent overflow"))?;
                demand
            }
        })
    }

    pub(super) fn advance_commit_post(
        &mut self, before: RetainedCloneRef<'_, S>, post: PagedOneItemPost<'_, S>, mut control: CommitPostControl<'_, '_, '_>,
    ) -> Result<RetainedCloneProgress, OriginalReceivingPrimary> {
        let selected = self.commit_post.ok_or_else(|| fault("tracked commit Post missing"))?;
        let step = self.commit_post_step(selected);
        let demand = self.commit_post_demand(selected)?;
        let raw = &mut self.semantic_effect;
        if matches!(step, Step::Transfer) {
            if !raw.transfer_ready() {
                let binding = raw.settled_receipt_binding().ok_or_else(|| fault("tracked commit lost its settled Post"))?;
                prepare_transfer(&mut control, raw, binding)?;
            }
            let owner = &mut self.commit_post;
            let mut transfer = |effect: &mut RetainedAllocationEffect<'_>| {
                perform(effect, 1)?;
                let mut value = None;
                let mut reply: Option<Result<RetainedCloneStep, ValueError>> = None;
                drop(raw.transfer_into(&mut value, effect, OriginalEffectReply::borrow(&mut reply)?)?);
                let mut progress = reply.ok_or_else(|| fault("original Post transfer did not record its reply"))??.progress();
                if value.is_some() {
                    progress.copied_bytes += CommitPost::birth_demand().copy_bytes;
                    *owner = None;
                }
                Ok::<_, ValueError>((progress, value))
            };
            let turn = match control {
                CommitPostControl::Live(native, grant) => once(&mut self.last_work, native, grant, 2, |_, effect| transfer(effect))?,
                CommitPostControl::Closing(native) => native.with_original_effect_reported(demand, 2, transfer)?
                    .map(|(value, work)| { self.last_work = self.last_work.saturating_add(u64::try_from(work).unwrap_or(u64::MAX)); value }),
            };
            let Some(turn) = turn else { return Ok(Default::default()); };
            let (progress, value) = turn?;
            if let Some(value) = value {
                self.last_work = self.last_work.saturating_add(u64::try_from(value.work).unwrap_or(u64::MAX));
                value.result.map_err(keep_failure)?;
            }
            return Ok(progress);
        }

        let state = self.commit_post.as_mut().expect("selected Post owner");
        let plan = self.plan.as_mut().ok_or_else(|| fault("tracked commit lost its typed plan"))?;
        let diff = self.source.as_ref().ok_or_else(|| fault("tracked commit lost its original diff"))?.try_borrow()?;
        let authority = self.authority.as_mut().ok_or_else(|| fault("retained edit authority is absent"))?;
        let (target, handback) = post.mutable_with_handback()?;
        let body = state.body;
        if matches!(step, Step::Commit) {
            let (demand, maximum) = state.physical;
            let ready = &mut self.commit_ready;
            let outcome = match &mut control {
                CommitPostControl::Live(native, _) => native.receive_original_effect_preserving_receipt_with(demand, maximum, raw, authority, |control, effect, owner, action, _| {
                    owner.drive(&mut Call { body, maximum, turn: effect.work_source_turn(), control: Some(control), original: None, action: Action::Commit { plan, diff, before, post: target, handback, ready } }, effect, action)
                }),
                CommitPostControl::Closing(native) => native.receive_original_effect_preserving_receipt_with(demand, maximum, raw, authority, |control, effect, owner, action, _| {
                    if !owner.has_pending_action() {
                        return owner.drive(&mut Call { body, maximum, turn: effect.work_source_turn(), control: None, original: None, action: Action::CancelUnstartedCommit }, effect, action);
                    }
                    if plan.commit_requires_original_control() {
                        control.with_original_close(|loan| owner.drive(&mut Call { body, maximum, turn: effect.work_source_turn(), control: None, original: Some(loan), action: Action::CommitOriginalClose { plan, diff, before, post: target, handback } }, effect, action))
                    } else {
                        owner.drive(&mut Call { body, maximum, turn: effect.work_source_turn(), control: None, original: None, action: Action::Commit { plan, diff, before, post: target, handback, ready } }, effect, action)
                    }
                }),
            }?;
            return match outcome {
                NativeReceivingEffectState::Pending { work } => {
                    self.last_work = self.last_work.saturating_add(u64::try_from(work).unwrap_or(u64::MAX));
                    Ok(Default::default())
                }
                NativeReceivingEffectState::Ready { work } => {
                    self.last_work = self.last_work.saturating_add(u64::try_from(work).unwrap_or(u64::MAX));
                    Ok(raw.construction_progress().or_else(|| raw.settled_progress()).unwrap_or_default())
                }
            };
        }

        let binding = raw.settled_receipt_binding().ok_or_else(|| fault("tracked commit lost its settled Post"))?;
        let (demand, maximum) = state.acknowledgement;
        let receiving = &mut self.original_close_effect;
        let recorded = &mut state.recorded;
        let mut acknowledge = |effect: &mut RetainedAllocationEffect<'_>, owner: &mut OriginalEffectAuthority<ApplyProducer<S,M>>, action: &mut Option<OriginalEffectAction<RetainedCloneStep,OriginalRetirementFailure>>, proof: &semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>| {
            owner.drive(&mut Call { body, maximum, turn: effect.work_source_turn(), control: None, original: None, action: Action::AcknowledgePost { plan, diff, before, post: target, proof, recorded } }, effect, action)
        };
        let poll = match &mut control {
            CommitPostControl::Live(native, _) => native.receive_settled_receipt_effect(raw, binding, demand, maximum, receiving, authority, |_, effect, owner, action, proof| acknowledge(effect, owner, action, proof)),
            CommitPostControl::Closing(native) => native.receive_settled_receipt_effect(raw, binding, demand, maximum, receiving, authority, |_, effect, owner, action, proof| acknowledge(effect, owner, action, proof)),
        }?;
        framed(&mut self.last_work, poll, keep_failure)
    }
}

fn prepare_transfer(
    control: &mut CommitPostControl<'_, '_, '_>, frame: &mut NativeReceivingEffect<OriginalRetirementFailure>,
    binding: semio_framework_value::native_decoding::NativeReceivingConstructionBinding,
) -> Result<(), ValueError> {
    match control {
        CommitPostControl::Live(native, _) => frame.prepare_settled_receipt_transfer(*native, binding),
        CommitPostControl::Closing(native) => native.prepare_settled_receipt_transfer(frame, binding),
    }
}
