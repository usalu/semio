//! 🧾️ Retains the XLSX commit and its authenticated Post acknowledgement in native actions.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneRef, ValueError, native_decoding::{NativeDecodeControl, OriginalConstructionPostProof}, retained_clone::{OriginalEffectProducer, OriginalEffectReply, OriginalEffectReplyComplete, OriginalSourceTurnIdentity, RetainedCloneProgress, RetainedCloneStep}};
use semio_framework_value_snapshot_projection::snapshot_projection::post::OriginalPostHandback;
use semio_os_kernel::RetainedDiffOwner;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::XlsxSnapshot};

pub enum CommitAction<'turn, 'source> {
    Commit { owner: &'turn mut RetainedDiffOwner<XlsxSnapshot, XlsxDiff>, diff: RetainedCloneRef<'turn, XlsxDiff>, original: RetainedCloneRef<'turn, XlsxSnapshot>, post: &'turn mut XlsxSnapshot, handback: Option<OriginalPostHandback<'turn>>, control: &'turn mut NativeDecodeControl<'source>, ready: &'turn mut bool },
    Acknowledge { owner: &'turn mut RetainedDiffOwner<XlsxSnapshot, XlsxDiff>, diff: RetainedCloneRef<'turn, XlsxDiff>, original: RetainedCloneRef<'turn, XlsxSnapshot>, post: &'turn mut XlsxSnapshot, proof: &'turn OriginalConstructionPostProof<'turn>, recorded: &'turn mut Option<RetainedCloneProgress> },
}

pub struct CommitCall<'turn, 'source> { pub source: Option<OriginalSourceTurnIdentity>, pub body: usize, pub maximum: u64, pub action: CommitAction<'turn, 'source> }
pub struct CommitProducer;

impl CommitProducer {
    fn forward<'reply>(call: &mut CommitCall<'_, '_>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, RetainedCloneStep, OriginalRetirementFailure>, recover: bool) -> Result<OriginalEffectReplyComplete<'reply, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        match &mut call.action {
            CommitAction::Commit { owner, diff, original, post, handback, control, ready } => {
                let mut result = None;
                let child = OriginalEffectReply::borrow(&mut result)?;
                if owner.commit_requires_original_control() {
                    control.with_retirement::<_, ValueError>(effect.grant(), |retirement| retirement.with_original_close(|loan| {
                        drop(owner.commit_handback_into(*diff, *original, post, *handback, Some(loan), call.body, call.maximum, effect, child, recover)?);
                        Ok(())
                    }))?;
                } else {
                    drop(owner.commit_handback_into(*diff, *original, post, *handback, None, call.body, call.maximum, effect, child, recover)?);
                }
                Ok(match result {
                    None => reply.pending(),
                    Some(Err(error)) => reply.complete(Err(error)),
                    Some(Ok(step)) => { let progress = step.progress(); if matches!(step, RetainedCloneStep::Complete(_)) { **ready = true; } reply.complete(Ok(RetainedCloneStep::Progress(progress))) }
                })
            }
            CommitAction::Acknowledge { owner, diff, original, post, proof, recorded } => {
                if let Some(progress) = **recorded { if !recover { return Err(ValueError::invariant("commit Post already acknowledged")); } return Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress)))); }
                if !recover && !effect.performed(1)? { return Err(ValueError::invariant("commit Post acknowledgement lacks Work")); }
                let result = owner.acknowledge_commit_post(*diff, *original, post, proof, effect, recover).and_then(|mut progress| {
                    let waiting = progress == RetainedCloneProgress::default();
                    if waiting != owner.commit_post_pending() { return Err(ValueError::invariant("commit Post acknowledgement changed custody")); }
                    if !waiting { progress.copied_bytes = progress.copied_bytes.checked_add(std::mem::size_of::<Option<RetainedCloneProgress>>()).ok_or_else(|| ValueError::invariant("commit Post acknowledgement overflow"))?; **recorded = Some(progress); }
                    Ok(RetainedCloneStep::Complete(progress))
                });
                Ok(reply.complete(result.map_err(Into::into)))
            }
        }
    }
}

impl OriginalEffectProducer for CommitProducer {
    type Output = RetainedCloneStep; type Failure = OriginalRetirementFailure;
    type Context<'turn, 'source> = CommitCall<'turn, 'source> where 'source: 'turn;
    fn validate_context<'turn, 'source>(&self, _: &Self::Context<'turn, 'source>) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
    fn source_turn<'turn, 'source>(&self, call: &Self::Context<'turn, 'source>) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { call.source }
    fn receive<'reply, 'turn, 'source>(&mut self, call: &mut Self::Context<'turn, 'source>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'reply, Self::Output, Self::Failure>, ValueError> where 'source: 'turn { Self::forward(call, effect, reply, false) }
    fn recover<'reply, 'turn, 'source>(&mut self, call: &mut Self::Context<'turn, 'source>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'reply, Self::Output, Self::Failure>, ValueError> where 'source: 'turn { Self::forward(call, effect, reply, true) }
}
