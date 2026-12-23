//! 🧵️ Retained, revision-bound export of the committed drawing: one wire, one scene or one writer turn per step.

use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_plugin::__job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_plugin::retained_command::ArtifactCommandInputs;
use semio_plugin::{ArtifactInstanceOperationOwnerHandle, EditorApp, Fault, FaultCode, FaultOrigin};
use semio_s_artifact_procedural_2d_model::GENERATION2D_IO_EXPORT;
use semio_s_artifact_procedural_2d_svg_publication::{formats::{ExportFormat, ExportedFile, Noticed}, steps::{ExportSteps, EVALUATION_FAILED}};

use super::super::Generation2dPlayApp;
use super::source::{EvaluationTurn, SvgEvaluationLease};

type Inputs<'a> = ArtifactCommandInputs<'a, EditorApp<Generation2dPlayApp>>;

pub(super) enum ExportTurn {
    Pending { stage: &'static str, preview: &'static [u8] },
    /// 📨️ A delivered drawing has not been read from the component that owns it: its handle and the bytes held.
    Read { handle: String, from: usize },
    Output(Noticed<ExportedFile>),
}

#[derive(Default)]
pub(super) struct ExportWork {
    lease: SvgEvaluationLease,
    steps: ExportSteps,
    closing: bool,
}

fn refusal(reason: impl Into<String>) -> OriginalTurnFailure {
    Fault::new(FaultOrigin::App, FaultCode::new(GENERATION2D_IO_EXPORT), reason.into()).into()
}

impl ExportWork {
    fn stage(&self, wires: usize) -> ExportTurn {
        let (stage, preview) = self.steps.stage(wires);
        ExportTurn::Pending { stage, preview }
    }

    /// 🪞️ Advances the capture of the evaluation, then one turn of the export steps.
    pub(super) fn advance(&mut self, format: &'static ExportFormat, input: &Inputs<'_>, owner: &ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>) -> Result<ExportTurn, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return Err(ValueError::invariant("export work is closing").into());
        }
        let wires = input.snapshot.host_snapshot.synapses.len();
        if cx.should_yield() { return Ok(self.stage(wires)); }
        if !self.lease.holds_channels() {
            return match self.lease.acquire(input, owner, cx)? {
                EvaluationTurn::Failed => Err(refusal(EVALUATION_FAILED)),
                _ => Ok(self.stage(wires)),
            };
        }
        let mut unread = None;
        let Self { lease, steps, .. } = self;
        let turn = lease.with_channels(input, owner, cx, |channels, cx| {
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(RetirementDemand { depth: 1, ..Default::default() }) {
                return Ok(None);
            }
            cx.consume_work(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
            if let Some(handle) = steps.next_handle(&input.snapshot.host_snapshot) {
                match semio_os_flow::drawing_scene_read(handle) {
                    Some(read) if read.complete() => {}
                    Some(semio_os_flow::DrawingSceneRead { error: Some(error), .. }) => {
                        semio_os_flow::forget_drawing_scene_read(handle);
                        return Err(refusal(error));
                    }
                    read => {
                        unread = Some((handle.to_string(), read.map_or(0, |read| read.text.len())));
                        return Ok(None);
                    }
                }
            }
            steps.turn(format, &input.snapshot.host_snapshot, channels, |handle| semio_os_flow::drawing_scene_json(handle).unwrap_or_default()).map_err(refusal)
        })?;
        if let Some((handle, from)) = unread {
            return Ok(ExportTurn::Read { handle, from });
        }
        match turn {
            EvaluationTurn::Failed => Err(refusal(EVALUATION_FAILED)),
            EvaluationTurn::Ready(Some(file)) => Ok(ExportTurn::Output(file)),
            EvaluationTurn::Ready(None) | EvaluationTurn::Pending => Ok(self.stage(wires)),
        }
    }

    /// ✂️ The shapes missing from the file because their drawing was too large to read.
    pub(super) fn omitted(&self) -> usize {
        self.steps.omitted()
    }

    pub(super) fn begin_close(&mut self) {
        self.closing = true;
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.closing && !self.steps.holds_output() && self.lease.terminal_is_empty()
    }

    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.steps.holds_output() { return Ok(RetirementDemand { release_bytes: self.steps.held_bytes(), depth: 1, ..Default::default() }); }
        self.lease.close_demand(body)
    }

    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.steps.holds_output() { return self.lease.close_step(cx); }
        let released_bytes = self.steps.held_bytes();
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_release_bytes < released_bytes || grant.maximum_depth == 0 {
            return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() });
        }
        self.steps.release();
        let progress = RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() };
        cx.consume_retained(progress)?;
        Ok(InteractiveJobCloseStep::Pending { progress })
    }
}
