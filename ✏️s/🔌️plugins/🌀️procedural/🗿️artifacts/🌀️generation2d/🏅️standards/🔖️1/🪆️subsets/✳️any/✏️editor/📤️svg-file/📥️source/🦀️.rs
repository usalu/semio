//! 📥️ Borrows the committed document evaluation from its mounted owner.

use semio_os_flow::{FlowEvalSession, neural::EvalChannels};
use semio_plugin::__job::{close_original_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_plugin::{ArtifactMediaExportJobRequest, EditorApp};
use semio_framework_value::{
    RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind,
    retained_clone::RetainedCloneClose, retirement::arc_custody::original::SharedOriginalStorage,
};

use super::super::{Generation2dInstanceOperationOwner, Generation2dPlayApp};
use semio_s_artifact_procedural_2d_svg_publication::selector;

type ExportRequest = ArtifactMediaExportJobRequest<EditorApp<Generation2dPlayApp>>;

type EvaluationChannels = SharedOriginalStorage<EvalChannels>;

pub(super) enum EvaluationTurn<T> {
    Pending,
    Ready(T),
    Failed,
}

#[derive(Default)]
pub(super) struct SvgEvaluationLease {
    channels: Option<EvaluationChannels>,
    close: RetainedCloneClose,
}

impl SvgEvaluationLease {
    /// 📌️ Captures one immutable alias to the completed evaluation channels.
    fn acquire(&mut self, request: &ExportRequest, cx: &mut StepContext<'_>) -> Result<EvaluationTurn<()>, OriginalTurnFailure> {
        with_document_evaluation(request, cx, |session, cx| {
            let demand = session.eval_channels_lease_demand()?;
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < session.eval_channels_lease_work_demand()? {
                return Ok(());
            }
            let grant = cx.retained_grant();
            let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| session.retain_eval_channels_original(&mut self.channels, effect))? else {
                return Ok(());
            };
            cx.consume_work(work);
            let step = turn.result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
            cx.consume_retained(step.progress())?;
            if work != turn.work { return Err(ValueError::invariant("SVG evaluation alias Work did not match its original receipt").into()); }
            Ok(())
        })
    }

    /// 🔎️ Selects only drawing handles delivered into output widgets in the committed snapshot.
    pub(super) fn select(
        &mut self, selector: &mut selector::FlowOutputSelector, request: &ExportRequest, cx: &mut StepContext<'_>,
    ) -> Result<EvaluationTurn<selector::OutputSelection>, OriginalTurnFailure> {
        if self.channels.is_none() {
            return Ok(match self.acquire(request, cx)? {
                EvaluationTurn::Failed => EvaluationTurn::Failed,
                _ => EvaluationTurn::Pending,
            });
        }
        let snapshot = &request.snapshot_read.get().host_snapshot;
        self.with_channels(request, cx, |channels, cx| selector.step(snapshot, channels, cx))
    }

    /// 📖️ Projects the exact captured channels while the live baseline still owns them.
    pub(super) fn with_channels<T>(
        &self, request: &ExportRequest, cx: &mut StepContext<'_>,
        capture: impl FnOnce(&EvalChannels, &mut StepContext<'_>) -> Result<T, OriginalTurnFailure>,
    ) -> Result<EvaluationTurn<T>, OriginalTurnFailure> {
        let channels = self.channels.as_ref().ok_or_else(|| ValueError::invariant("SVG projection requires its retained evaluation channels"))?;
        with_document_evaluation(request, cx, |session, cx| {
            if !session.owns_eval_channels(channels) { return Err(ValueError::invariant("SVG projection lost its captured evaluation baseline").into()); }
            capture(channels.get(), cx)
        })
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.channels.is_none() && self.close.is_empty()
    }

    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.close.next_owner_demands::<EvaluationChannels>(self.channels.is_some(), &None, body)
    }

    /// ♻️ Returns the captured alias, including the final allocation when its mounted owner moved on.
    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if !self.close.is_empty() { return self.close.step_granted(body, effect); }
            let turn = self.close.begin_granted(&mut self.channels, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                work: turn.work,
                result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
            })
        })?;
        Ok(match step {
            InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked,
            _ if self.terminal_is_empty() => InteractiveJobCloseStep::Complete { progress: step.progress() },
            _ => InteractiveJobCloseStep::Pending { progress: step.progress() },
        })
    }
}

/// 🔐️ Runs one source turn while the mounted evaluation and its revision proof share one lock.
pub(super) fn with_document_evaluation<T>(
    request: &ExportRequest,
    cx: &mut StepContext<'_>,
    capture: impl FnOnce(&mut FlowEvalSession, &mut StepContext<'_>) -> Result<T, OriginalTurnFailure>,
) -> Result<EvaluationTurn<T>, OriginalTurnFailure> {
    cx.original_source_parent()?;
    if cx.is_cancelled() || cx.should_yield()
        || !cx.retained_work_can_enter(RetirementDemand { depth: 1, ..Default::default() })
    {
        return Ok(EvaluationTurn::Pending);
    }
    if request.source_identity != (cx.operation(), cx.generation()) || !request.pins_original_snapshot() {
        return Err(ValueError::invariant("SVG source authority changed").into());
    }
    cx.consume_work(1);
    let revision = request.canonical_base_revision;
    let generation = request.operation.generation.0;
    match request.instance_operation_owner.with_mut::<Generation2dInstanceOperationOwner, _>(|owner| {
        if owner.closing {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "SVG source is closing").into());
        }
        if owner.export_proof.failed(generation, revision) { return Ok(EvaluationTurn::Failed); }
        if !owner.export_proof.authorizes(generation, revision) { return Ok(EvaluationTurn::Pending); }
        let session = owner.eval_session.as_mut().ok_or_else(|| ValueError::invariant("SVG source lost its document evaluation"))?;
        capture(session, cx).map(EvaluationTurn::Ready)
    }) {
        Ok(result) => result,
        Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => Ok(EvaluationTurn::Pending),
        Err(fault) => Err(fault.into()),
    }
}
