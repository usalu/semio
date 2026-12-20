//! 📥️ Retains the exact committed 2D evaluation channels for incremental export.

use semio_os_flow::{FlowEvalSession, neural::EvalChannels};
use semio_plugin::__job::{close_original_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_plugin::retained_command::ArtifactCommandInputs;
use semio_plugin::{ArtifactInstanceOperationOwnerHandle, EditorApp};
use semio_framework_value::{
    RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind,
    retained_clone::RetainedCloneClose, retirement::arc_custody::original::SharedOriginalStorage,
};

use super::super::{Generation2dInstanceOperationOwner, Generation2dPlayApp};
use semio_s_artifact_procedural_2d_svg_publication::selector;

type Inputs<'a> = ArtifactCommandInputs<'a, EditorApp<Generation2dPlayApp>>;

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
    fn acquire(&mut self, input: &Inputs<'_>, owner: &ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>) -> Result<EvaluationTurn<()>, OriginalTurnFailure> {
        with_document_evaluation(input, owner, cx, |session, cx| {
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
        &mut self, selector: &mut selector::FlowOutputSelector, input: &Inputs<'_>, owner: &ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>,
    ) -> Result<EvaluationTurn<selector::OutputSelection>, OriginalTurnFailure> {
        if self.channels.is_none() {
            return Ok(match self.acquire(input, owner, cx)? {
                EvaluationTurn::Failed => EvaluationTurn::Failed,
                _ => EvaluationTurn::Pending,
            });
        }
        self.with_channels(input, owner, cx, |channels, cx| selector.step(&input.snapshot.host_snapshot, channels, cx))
    }

    /// 📖️ Projects the exact captured channels while the live baseline still owns them.
    pub(super) fn with_channels<T>(
        &self, input: &Inputs<'_>, owner: &ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>,
        capture: impl FnOnce(&EvalChannels, &mut StepContext<'_>) -> Result<T, OriginalTurnFailure>,
    ) -> Result<EvaluationTurn<T>, OriginalTurnFailure> {
        let channels = self.channels.as_ref().ok_or_else(|| ValueError::invariant("SVG projection requires its retained evaluation channels"))?;
        with_document_evaluation(input, owner, cx, |session, cx| {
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

/// 🔐️ Revalidates the committed original snapshot and the session proof under one owner lock.
pub(super) fn with_document_evaluation<T>(
    input: &Inputs<'_>,
    owner: &ArtifactInstanceOperationOwnerHandle,
    cx: &mut StepContext<'_>,
    capture: impl FnOnce(&mut FlowEvalSession, &mut StepContext<'_>) -> Result<T, OriginalTurnFailure>,
) -> Result<EvaluationTurn<T>, OriginalTurnFailure> {
    cx.original_source_parent()?;
    if cx.is_cancelled() || cx.should_yield() || !cx.retained_work_can_enter(RetirementDemand { depth: 1, ..Default::default() }) {
        return Ok(EvaluationTurn::Pending);
    }
    let operation = input.operation;
    let current = input.snapshot_read.source.is_some_and(|source| source.matches(cx))
        && input.snapshot_read.original.and_then(|read| read.try_borrow().ok()).is_some_and(|read| read.as_ref().is_some_and(|read| std::ptr::eq(read.get(), input.snapshot) && read.commit_authority_matches(operation.generation, operation.canonical_base_revision)))
        && input.context.is_some_and(|context| context.canonical_base_revision == operation.canonical_base_revision);
    if !current { return Err(ValueError::invariant("SVG original snapshot authority changed").into()); }
    cx.consume_work(1);
    Ok(owner.with_original_mut::<Generation2dInstanceOperationOwner, _>(|owner| {
        if owner.closing {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "SVG source is closing").into());
        }
        if owner.export_proof.failed(operation.generation, operation.canonical_base_revision) { return Ok(EvaluationTurn::Failed); }
        if !owner.export_proof.authorizes(operation.generation, operation.canonical_base_revision) { return Ok(EvaluationTurn::Pending); }
        let session = owner.eval_session.as_mut().ok_or_else(|| ValueError::invariant("SVG source lost its document evaluation"))?;
        capture(session, cx).map(EvaluationTurn::Ready)
    })?.unwrap_or(EvaluationTurn::Pending))
}
