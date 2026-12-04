//! 🪜️ Drives staged central commit turns before the tracked physical Post is selected.
use semio_framework_value::{OriginalRetirementFailure, RetainedCloneRef, ValueError, native_decoding::{NativeDecodeControl, NativeReceivingEffect, NativeReceivingEffectPoll}, retained_clone::OriginalEffectAuthority};
use semio_os_kernel::RetainedDiffOwner;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::XlsxSnapshot};
use semio_framework_value_snapshot_projection::snapshot_projection::post::PagedOneItemPostMode;
use super::{post_fixture::PostFixture, commit_producer::{CommitAction, CommitCall, CommitProducer}, source_bank::Bank};

pub struct NativeCommit { frame: NativeReceivingEffect<OriginalRetirementFailure>, producer: OriginalEffectAuthority<CommitProducer>, work: u64, pub ready: bool }
impl Default for NativeCommit { fn default() -> Self { Self { frame: NativeReceivingEffect::default(), producer: OriginalEffectAuthority::new(CommitProducer), work: 0, ready: false } } }
impl NativeCommit {
    pub fn pending(&self) -> bool { self.frame.has_pending_recovery() }

    pub fn finish(self) {
        assert!(!self.frame.has_pending_recovery(), "fixture native effect still owns a pending reply");
        if let Err(_resident) = self.producer.into_producer() { panic!("fixture producer still owns a native action"); }
    }

    pub fn advance(&mut self, bank: &mut Bank, native: &mut NativeDecodeControl<'_>, owner: &mut RetainedDiffOwner<XlsxSnapshot, XlsxDiff>, diff: RetainedCloneRef<'_, XlsxDiff>, original: RetainedCloneRef<'_, XlsxSnapshot>, post: &mut PostFixture<XlsxSnapshot>, body: usize) -> Result<NativeReceivingEffectPoll<OriginalRetirementFailure>, ValueError> {
        let pending = self.frame.has_pending_recovery();
        if !pending && owner.commit_post_demand().is_some() { return Err(ValueError::invariant("physical commit requires the tracked Post driver")); }
        let demand = if pending { self.frame.pending_demand().ok_or_else(|| ValueError::invariant("pending commit lost its quote"))? } else { owner.commit_demand(diff, original, post, body)? };
        if !pending { self.work = owner.commit_work_demand(diff, original, post, body)?; }
        let work = self.work;
        let (post, handback) = post.access(PagedOneItemPostMode::Mutable)?.mutable_with_handback()?;
        bank.run(native, |control| control.receive_original_effect(demand, work, &mut self.frame, &mut self.producer, |control, effect, producer, action| producer.drive(&mut CommitCall { source: effect.work_source_turn(), body, maximum: work, action: CommitAction::Commit { owner, diff, original, post, handback, control, ready: &mut self.ready } }, effect, action)))
    }
}
