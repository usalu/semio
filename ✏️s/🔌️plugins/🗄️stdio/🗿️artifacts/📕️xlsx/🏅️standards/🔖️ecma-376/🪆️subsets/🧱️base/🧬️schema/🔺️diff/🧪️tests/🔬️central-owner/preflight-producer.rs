//! 🛰️ Bridges a persistent native action to the original XLSX central preflight reply.
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneRef, ValueError, native_decoding::NativeDecodeControl, retained_clone::{OriginalEffectProducer, OriginalEffectReply, OriginalEffectReplyComplete, OriginalSourceTurnIdentity, RetainedCloneStep}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::XlsxSnapshot};
use semio_os_kernel::{self as protocol, RetainedDiffOwner, RetainedDiffPreflightStep};

pub struct PreflightCall<'turn, 'source> {
    pub owner: &'turn mut RetainedDiffOwner<XlsxSnapshot, XlsxDiff>,
    pub diff: RetainedCloneRef<'turn, XlsxDiff>,
    pub original: RetainedCloneRef<'turn, XlsxSnapshot>,
    pub post: RetainedCloneRef<'turn, XlsxSnapshot>,
    pub control: &'turn mut NativeDecodeControl<'source>,
    pub terminal: &'turn mut Option<RetainedDiffPreflightStep>,
    pub source: Option<OriginalSourceTurnIdentity>,
    pub body: usize,
    pub maximum: u64,
}

pub struct PreflightProducer;

impl PreflightProducer {
    fn forward<'reply>(call: &mut PreflightCall<'_, '_>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, RetainedCloneStep, OriginalRetirementFailure>, recover: bool) -> Result<OriginalEffectReplyComplete<'reply, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        let mut recorded = None;
        let child = OriginalEffectReply::borrow(&mut recorded)?;
        drop(if recover {
            protocol::recover_preflight_retained_diff_into(call.owner, call.diff, call.original, call.post, call.body, call.maximum, effect, call.control, child)
        } else {
            protocol::preflight_retained_diff_into(call.owner, call.diff, call.original, call.post, call.body, call.maximum, effect, call.control, child)
        }?);
        Ok(match recorded {
            None => reply.pending(),
            Some(Err(failure)) => reply.complete(Err(failure)),
            Some(Ok(step)) => {
                let progress = step.progress();
                if !matches!(step, RetainedDiffPreflightStep::Progress(_)) {
                    *call.terminal = Some(step);
                }
                reply.complete(Ok(RetainedCloneStep::Progress(progress)))
            }
        })
    }
}

impl OriginalEffectProducer for PreflightProducer {
    type Output = RetainedCloneStep;
    type Failure = OriginalRetirementFailure;
    type Context<'turn, 'source> = PreflightCall<'turn, 'source> where 'source: 'turn;

    fn validate_context<'turn, 'source>(&self, call: &Self::Context<'turn, 'source>) -> Result<(), ValueError> where 'source: 'turn { if call.terminal.is_some() { Err(ValueError::invariant("central preflight terminal is still owned")) } else { Ok(()) } }
    fn source_turn<'turn, 'source>(&self, call: &Self::Context<'turn, 'source>) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { call.source }
    fn receive<'reply, 'turn, 'source>(&mut self, call: &mut Self::Context<'turn, 'source>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'reply, Self::Output, Self::Failure>, ValueError> where 'source: 'turn { Self::forward(call, effect, reply, false) }
    fn recover<'reply, 'turn, 'source>(&mut self, call: &mut Self::Context<'turn, 'source>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'reply, Self::Output, Self::Failure>, ValueError> where 'source: 'turn { Self::forward(call, effect, reply, true) }
}
