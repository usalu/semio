//! 🧺 Original collectors and conversion work owned by one mounted Canvas frame.

use super::{AppFrameAfterChrome, InteractiveJobCloseStep, RetainedCloneGrant, RetainedCloneProgress, frame_inline_gate, frame_inline_progress, frame_receive_close};
use semio_framework_job::{OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_renderer_wgpu_scene_canvas2d::{FrameCanvasRasterConversion, FrameCanvasRasterStep};
use semio_renderer_wgpu_ui_engine::scene_interaction::{
    CanvasMountedRasterLease, CanvasMountedRasterTake, acknowledge_mounted_canvas_rasters,
    take_mounted_canvas_raster_requests,
};

struct ActiveCanvasRaster {
    lease: CanvasMountedRasterLease,
    conversion: FrameCanvasRasterConversion,
    closing: bool,
}

#[derive(Default)]
pub(super) struct MountedCanvasRasters {
    active: Option<ActiveCanvasRaster>,
    finished: bool,
}

pub(super) enum MountedCanvasRasterStep { Pending, Ready, Superseded }

fn refusal(detail: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, detail)
}

fn original_step(
    cx: &mut StepContext<'_>,
    grant: RetainedCloneGrant,
    run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> FrameCanvasRasterStep,
) -> Result<RetainedCloneStep, OriginalTurnFailure> {
    let Some((step, work)) = cx.with_original_effect(grant, |_, effect| run(effect))? else {
        return Ok(RetainedCloneStep::Progress(Default::default()));
    };
    let result = match step {
        FrameCanvasRasterStep::Pending(progress) => Ok(RetainedCloneStep::Progress(progress)),
        FrameCanvasRasterStep::Complete => Ok(RetainedCloneStep::Complete(Default::default())),
        FrameCanvasRasterStep::Fault(detail, progress) => Err(refusal(detail).with_retained_progress(progress)),
        FrameCanvasRasterStep::Unreconciled(progress, _) => {
            Err(refusal("mounted Canvas raster effect did not reconcile").with_retained_progress(progress))
        }
    };
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work })
}

fn effect_grant(grant: RetainedCloneGrant, demand: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: grant.maximum_items.min(1),
        maximum_copy_bytes: demand.copy_bytes,
        maximum_capacity_bytes: demand.capacity_bytes,
        maximum_release_bytes: demand.release_bytes,
        maximum_depth: demand.depth,
    }
}

fn receive_move(cx: &mut StepContext<'_>, progress: RetainedCloneProgress) -> Result<(), OriginalTurnFailure> {
    frame_receive_close(Ok(InteractiveJobCloseStep::Pending { progress }), cx)?;
    Ok(())
}

impl MountedCanvasRasters {
    pub(super) fn finished(&self) -> bool { self.finished }

    pub(super) fn terminal_is_empty(&self) -> bool { self.active.is_none() }

    pub(super) fn step(
        &mut self,
        frame: &mut AppFrameAfterChrome,
        cx: &mut StepContext<'_>,
    ) -> Result<MountedCanvasRasterStep, OriginalTurnFailure> {
        use MountedCanvasRasterStep::{Pending, Ready, Superseded};
        if self.active.is_none() && frame.frame_effects.is_empty() {
            self.finished = true;
            return Ok(Ready);
        }
        let Some(input_candidate) = frame.input_candidate else { return Ok(Superseded) };
        let Some(input) = frame.resource_input.as_mut() else { return Err(refusal("mounted Canvas raster input owner is missing").into()) };
        let grant = cx.retained_grant();
        if let Some(active) = self.active.as_mut() {
            if !active.conversion.terminal_is_empty() {
                let body = grant.maximum_copy_bytes;
                let Some(demand) = active.conversion.next_demand(input, body)
                    .map_err(|error| OriginalTurnFailure::debit_original(error, cx))? else {
                    return Err(refusal("mounted Canvas raster conversion has no admissible next turn").into());
                };
                if !cx.retained_work_can_enter(demand) { return Ok(Pending); }
                let work = active.conversion.next_turn_work(body)
                    .map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
                if cx.fuel_remaining() < work { return Ok(Pending); }
                let deadline = cx.original_absolute_deadline_us();
                let complete = cx.with_original_work_loan(work, deadline, |cx| {
                    original_step(cx, effect_grant(grant, demand), |effect| active.conversion.step(input, effect))
                        .map(|step| matches!(step, RetainedCloneStep::Complete(_)))
                })?;
                if complete && !active.conversion.terminal_is_empty() {
                    return Err(refusal("completed Canvas raster conversion retained an original owner").into());
                }
                return Ok(Pending);
            }

            let result = acknowledge_mounted_canvas_rasters(&mut frame.frame_effects, &active.lease, input_candidate.0, grant);
            match result {
                Ok(Some(progress)) => {
                    receive_move(cx, progress)?;
                    self.active = None;
                }
                Ok(None) => {}
                Err(semio_renderer_wgpu_scene_state::CanvasSceneAdmission::Stale) => return Ok(Superseded),
                Err(_) => return Err(refusal("mounted Canvas raster acknowledgement refused").into()),
            }
            return Ok(Pending);
        }

        let header = std::mem::size_of::<FrameCanvasRasterConversion>();
        let collector_grant = RetainedCloneGrant {
            maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(header), ..grant
        };
        match take_mounted_canvas_raster_requests(&mut frame.frame_effects, input_candidate.0, collector_grant) {
            Ok(CanvasMountedRasterTake::Complete) => {
                self.finished = true;
                Ok(Ready)
            }
            Ok(CanvasMountedRasterTake::Pending) => Ok(Pending),
            Ok(CanvasMountedRasterTake::Requests { owner, collector, mut progress }) => {
                self.active = Some(ActiveCanvasRaster {
                    lease: owner, conversion: FrameCanvasRasterConversion::new(collector, input.preview_generation), closing: false,
                });
                progress.copied_bytes += header;
                receive_move(cx, progress)?;
                Ok(Pending)
            }
            Err(semio_renderer_wgpu_scene_state::CanvasSceneAdmission::Stale) => Ok(Superseded),
            Err(_) => Err(refusal("mounted Canvas raster collector refused").into()),
        }
    }

    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let Some(active) = self.active.as_mut() else {
            return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
        };
        if active.conversion.terminal_is_empty() {
            if let Some(step) = frame_inline_gate(grant, 0).map_err(|error| OriginalTurnFailure::debit_original(error, cx))? {
                return Ok(step);
            }
            self.active = None;
            return frame_receive_close(frame_inline_progress(0), cx);
        }
        if !active.closing {
            if let Some(step) = frame_inline_gate(grant, 0).map_err(|error| OriginalTurnFailure::debit_original(error, cx))? {
                return Ok(step);
            }
            active.conversion.begin_close();
            active.closing = true;
            return frame_receive_close(frame_inline_progress(0), cx);
        }
        let demand = active.conversion.next_close_demand(grant.maximum_copy_bytes)
            .map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
        if !cx.retained_work_can_enter(demand) {
            return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() });
        }
        let settled = original_step(cx, effect_grant(grant, demand), |effect| active.conversion.close_step(effect))?;
        if matches!(settled, RetainedCloneStep::Complete(_)) && !active.conversion.terminal_is_empty() {
            return Err(refusal("completed Canvas raster close retained an original owner").into());
        }
        Ok(InteractiveJobCloseStep::Pending { progress: settled.progress() })
    }
}
