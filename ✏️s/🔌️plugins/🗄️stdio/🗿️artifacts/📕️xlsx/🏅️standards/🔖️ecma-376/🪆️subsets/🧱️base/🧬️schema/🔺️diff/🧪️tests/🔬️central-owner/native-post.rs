//! 🧷️ Keeps the physical XLSX commit receipt until its authenticated Post handoff.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use semio_framework_value::{OriginalRetirementFailure, OriginalRetirementPoll, RetainedCloneRef, RetainedWorkOutcome, RetirementDemand, ValueError, native_decoding::{NativeDecodeControl, NativeReceivingEffect, NativeReceivingEffectOutcome, NativeReceivingEffectPoll, NativeReceivingEffectState}, retained_clone::{OriginalEffectAuthority, OriginalEffectReply, RetainedCloneGrant, RetainedCloneProgress}};
use semio_os_kernel::RetainedDiffOwner;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::XlsxSnapshot};
use semio_framework_value_snapshot_projection::snapshot_projection::post::PagedOneItemPostMode;
use super::{post_fixture::PostFixture, commit_producer::{CommitAction, CommitCall, CommitProducer}, source_bank::Bank};

pub struct NativeCommitPost {
    frame: NativeReceivingEffect<OriginalRetirementFailure>,
    acknowledgement: NativeReceivingEffect<OriginalRetirementFailure>,
    transfer: NativeReceivingEffect<ValueError>,
    producer: OriginalEffectAuthority<CommitProducer>,
    physical: (RetirementDemand, u64),
    acknowledge: (RetirementDemand, u64),
    recorded: Option<RetainedCloneProgress>,
    pub ready: bool,
    pub outcome: Option<NativeReceivingEffectOutcome<OriginalRetirementFailure>>,
    pub acknowledgement_outcome: Option<NativeReceivingEffectOutcome<OriginalRetirementFailure>>,
    pub transfer_outcome: Option<NativeReceivingEffectOutcome<ValueError>>,
    body: usize,
}

impl NativeCommitPost {
    pub fn finish(self) {
        assert!(!self.acknowledgement.has_pending_recovery() && !self.transfer.has_pending_recovery(), "fixture Post settlement is still resident");
        assert!(!self.frame.has_pending_recovery(), "fixture native effect still owns a pending reply");
        if let Err(_resident) = self.producer.into_producer() { panic!("fixture producer still owns a native action"); }
    }

    pub fn advance_birth(bank: &mut Bank, native: &mut NativeDecodeControl<'_>, owner: &mut RetainedDiffOwner<XlsxSnapshot, XlsxDiff>, grant: RetainedCloneGrant) -> Result<OriginalRetirementPoll, ValueError> {
        bank.run(native, |control| control.with_retirement::<_, ValueError>(grant, |retirement| retirement.with_original_close(|loan| Ok(owner.commit_original_birth_step(loan, grant)))))
    }

    pub fn new(owner: &RetainedDiffOwner<XlsxSnapshot, XlsxDiff>, diff: RetainedCloneRef<'_, XlsxDiff>, original: RetainedCloneRef<'_, XlsxSnapshot>, post: &XlsxSnapshot, body: usize) -> Result<Self, ValueError> {
        let physical = (owner.commit_demand(diff, original, post, body)?, owner.commit_work_demand(diff, original, post, body)?);
        let (mut demand, work) = owner.commit_post_demand().ok_or_else(|| ValueError::invariant("commit does not quote a tracked Post"))?;
        demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<Option<RetainedCloneProgress>>()).ok_or_else(|| ValueError::invariant("Post acknowledgement quote overflow"))?;
        let work = work.checked_add(1).ok_or_else(|| ValueError::invariant("Post acknowledgement Work overflow"))?;
        Ok(Self { frame: NativeReceivingEffect::default(), acknowledgement: NativeReceivingEffect::default(), transfer: NativeReceivingEffect::default(), producer: OriginalEffectAuthority::new(CommitProducer), physical, acknowledge: (demand, work), recorded: None, ready: false, outcome: None, acknowledgement_outcome: None, transfer_outcome: None, body })
    }

    pub fn advance(&mut self, bank: &mut Bank, native: &mut NativeDecodeControl<'_>, owner: &mut RetainedDiffOwner<XlsxSnapshot, XlsxDiff>, diff: RetainedCloneRef<'_, XlsxDiff>, original: RetainedCloneRef<'_, XlsxSnapshot>, post: &mut PostFixture<XlsxSnapshot>) -> Result<bool, ValueError> {
        if self.acknowledgement_outcome.is_some() || self.transfer_outcome.is_some() { return Err(ValueError::invariant("native Post failure remains owned")); }
        if self.outcome.is_some() && !self.transfer.has_pending_recovery() { return Ok(true); }
        let (post, handback) = post.access(PagedOneItemPostMode::Mutable)?.mutable_with_handback()?;
        if let Some(binding) = self.frame.settled_receipt_binding() {
            if self.acknowledgement.has_pending_recovery() || self.recorded.is_none() && owner.commit_post_pending() {
                let (demand, maximum) = self.acknowledge;
                let poll = bank.run(native, |control| control.receive_settled_receipt_effect(&self.frame, binding, demand, maximum, &mut self.acknowledgement, &mut self.producer, |_, effect, producer, action, proof| {
                    producer.drive(&mut CommitCall { source: effect.work_source_turn(), body: self.body, maximum, action: CommitAction::Acknowledge { owner, diff, original, post, proof, recorded: &mut self.recorded } }, effect, action)
                }))?;
                if let NativeReceivingEffectPoll::Complete(turn) = poll { if turn.result.is_err() { self.acknowledgement_outcome = Some(turn); return Err(ValueError::invariant("native Post acknowledgement refused")); } }
                return Ok(false);
            }
            bank.run(native, |control| self.frame.prepare_settled_receipt_transfer(control, binding))?;
        }
        if self.transfer.has_pending_recovery() || self.frame.transfer_ready() {
            let demand = if self.transfer.has_pending_recovery() { self.transfer.pending_demand().ok_or_else(|| ValueError::invariant("pending Post transfer lost its quote"))? } else { self.frame.transfer_demand()? };
            let poll = bank.run(native, |control| control.receive_effect(demand, 1, &mut self.transfer, |_, effect| {
                let before = effect.performed_work();
                let mut reply = None;
                let result = (|| { drop(self.frame.transfer_into(&mut self.outcome, effect, OriginalEffectReply::borrow(&mut reply)?)?); reply.ok_or_else(|| ValueError::invariant("commit receipt transfer pending"))? })();
                RetainedWorkOutcome { result, work: effect.performed_work() - before }
            }))?;
            if let NativeReceivingEffectPoll::Complete(turn) = poll { if turn.result.is_err() { self.transfer_outcome = Some(turn); return Err(ValueError::invariant("native Post transfer refused")); } }
            return Ok(self.outcome.is_some() && !self.transfer.has_pending_recovery());
        }
        let (demand, maximum) = self.physical;
        let state = bank.run(native, |control| control.receive_original_effect_preserving_receipt_with(demand, maximum, &mut self.frame, &mut self.producer, |control, effect, producer, action, _| {
            producer.drive(&mut CommitCall { source: effect.work_source_turn(), body: self.body, maximum, action: CommitAction::Commit { owner, diff, original, post, handback, control, ready: &mut self.ready } }, effect, action)
        }))?;
        if matches!(state, NativeReceivingEffectState::Ready { .. }) && self.frame.settled_receipt_binding().is_none() { return Err(ValueError::invariant("native commit lost its settled Post")); }
        Ok(false)
    }
}
