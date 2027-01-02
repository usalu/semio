//! 🧵️ The preview run job: each turn advances the instance's preview session within its fuel and deadline and publishes a
//! tick, which redraws the preview windows. A newer request supersedes the running one inside the same job.

use super::owner::RewritingInstanceOwner;

#[path = "progress.rs"]
mod progress;
#[path = "ownership.rs"]
mod ownership;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalTurnFailure, StepContext};
use semio_framework_job_publication::{JobPublicationKind, RetainedJobPublication};
use semio_framework_tool_run::{ToolRunCounter, ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepRing, ToolRunTickWriter};
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::{RetirementDemand, ValueError};
use semio_plugin::{ArtifactInstanceOperationOwnerHandle, Fault, FaultCode, FaultOrigin, ToolRunJobPort};

/// ⛽️ Engine units one turn may spend.
pub const TURN_FUEL: u32 = 4_096;
const SLICE: u32 = 64;
const PUBLISH_TURNS: u32 = 8;

/// 🧵️ The `rewritePreview` run job.
pub struct PreviewRunJob {
    owner: ArtifactInstanceOperationOwnerHandle,
    identity: ToolRunIdentity,
    writer: ToolRunTickWriter,
    publication: RetainedJobPublication,
    staged: Option<Vec<u8>>,
    delivered: bool,
    complete: bool,
    closing: bool,
    turns: u32,
    published: Option<progress::Marker>,
}

impl PreviewRunJob {
    /// 🆕️ Attaches the job's port to the instance.
    pub fn new(owner: ArtifactInstanceOperationOwnerHandle, port: ToolRunJobPort, identity: ToolRunIdentity) -> Result<Self, Fault> {
        owner.with_mut::<RewritingInstanceOwner, _>(|held| {
            if !ownership::may_bind(held.link.job, identity) {
                return Err(Fault::new(FaultOrigin::App, FaultCode::new("trinity.rewriting.stale-preview-job"), "preview job identity is not newer than the current owner"));
            }
            held.link.port = Some(port.clone());
            held.link.job = Some(identity);
            Ok(())
        })?;
        Ok(Self { owner, identity, writer: ToolRunTickWriter::new(identity), publication: RetainedJobPublication::new(), staged: None, delivered: false, complete: false, closing: false, turns: 0, published: None })
    }

    fn stage(&mut self, state: ToolRunState, matches: usize, steps: usize) {
        let counters = [matches as u64, steps as u64].into_iter().enumerate().map(|(counter, value)| ToolRunCounter { counter: counter as u16, value }).collect();
        self.writer.progress(ToolRunProgress { identity: self.identity, sequence: 0, state, stage: 0, completed: steps as u64, total: None, counters, units_per_second: 0.0, conflicts: 0, steps: ToolRunStepRing::new() });
        self.staged = self.writer.finish().and_then(|tick| tick.encode().ok());
    }

    fn turn(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.turns = self.turns.wrapping_add(1);
        let cancelled = cx.is_cancelled();
        let turn = self.owner.with_original_mut::<RewritingInstanceOwner, _>(|held| {
            if !ownership::owns(held.link.job, self.identity) { return Ok(None); }
            if cancelled {
                held.preview.cancel();
            }
            let mut spent = 0;
            while spent < TURN_FUEL && held.preview.busy() && !cx.deadline_exceeded() {
                let used = held.preview.advance(SLICE);
                spent += used.max(1);
                cx.consume_fuel(u64::from(used));
            }
            let shown = held.preview.shown();
            let marker = shown.map(|shown| progress::marker(shown.digest, shown.settled(), shown.matches.len(), shown.steps.len(), shown.matches_complete));
            Ok(Some((held.preview.busy(), marker, shown.map_or(0, |shown| shown.matches.len()), shown.map_or(0, |shown| shown.steps.len()))))
        })?;
        let Some(Some((busy, marker, matches, steps))) = turn else { return Ok(false) };
        if cancelled { return Ok(ownership::cancellation_observed(busy)); }
        if !busy {
            self.complete = true;
            self.stage(ToolRunState::Complete, matches, steps);
        } else if progress::should_publish(marker, self.published, self.turns, PUBLISH_TURNS) {
            self.published = marker;
            self.stage(ToolRunState::Running, matches, steps);
        }
        Ok(true)
    }

    fn close_demands(&self) -> Result<RetirementDemand, ValueError> {
        if !self.publication.terminal_is_empty() {
            return self.publication.retirement_demands();
        }
        Ok(self.staged.as_ref().map_or_else(Default::default, |bytes| RetirementDemand { release_bytes: bytes.capacity(), depth: 1, ..Default::default() }))
    }

    fn retire_delivered(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let publication = &mut self.publication;
        let Some((turn, _)) = cx.with_original_effect(grant, |_, effect| publication.close_step(effect))? else { return Ok(()) };
        let step = turn.result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
        cx.consume_retained(step.progress())?;
        if self.publication.terminal_is_empty() {
            if let Some(bytes) = self.staged.as_ref() {
                let progress = RetainedCloneProgress { copied_items: 1, released_bytes: bytes.capacity(), ..Default::default() };
                if !progress.fits(cx.retained_grant()) {
                    return Ok(());
                }
                cx.consume_retained(progress)?;
                self.staged = None;
            }
            self.delivered = false;
        }
        Ok(())
    }

    fn step_outcome<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        let Some(current) = self.owner.inspect_original::<RewritingInstanceOwner, _>(|held| ownership::owns(held.link.job, self.identity))? else { return Ok(None) };
        if !current {
            if self.delivered || self.staged.is_some() || !self.publication.terminal_is_empty() {
                self.retire_delivered(cx)?;
                return Ok(None);
            }
            return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into);
        }
        if self.delivered {
            self.retire_delivered(cx)?;
            return Ok(None);
        }
        if cx.is_cancelled() {
            if !self.turn(cx)? { return Ok(None); }
            return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into);
        }
        if self.staged.is_some() {
            let bytes = self.staged.as_ref().expect("a staged tick");
            let outcome = self.publication.advance_from_source(JobPublicationKind::Preview, bytes, cx)?;
            self.delivered = outcome.is_some();
            return Ok(outcome);
        }
        if self.complete {
            return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into);
        }
        self.turn(cx)?;
        Ok(None)
    }
}

impl InteractiveJob for PreviewRunJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _return_claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        match self.step_outcome(cx) {
            Ok(outcome) => semio_framework_job::InteractiveJobStep::Outcome(outcome),
            Err(failure) => semio_framework_job::InteractiveJobStep::Continuation(failure),
        }
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            _ => self.publication.borrow_outcome(descriptor),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let pending = InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress::default() };
        if !self.closing {
            return Ok(InteractiveJobCloseStep::Blocked);
        }
        if self.terminal_is_empty() {
            return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() });
        }
        let demand = self.close_demands()?;
        if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth {
            return Ok(pending);
        }
        cx.consume_fuel(1);
        let progress = if !self.publication.terminal_is_empty() {
            let publication = &mut self.publication;
            let Some((turn, _)) = cx.with_original_effect(grant, |_, effect| publication.close_step(effect))? else { return Ok(pending) };
            turn.result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?.progress()
        } else {
            self.delivered = false;
            RetainedCloneProgress { copied_items: 1, released_bytes: self.staged.take().map_or(0, |bytes| bytes.capacity()), ..Default::default() }
        };
        cx.consume_retained(progress)?;
        Ok(InteractiveJobCloseStep::Pending { progress })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands()?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, ValueError> {
        Ok(self.close_demands()?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands()?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands()?.depth)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.publication.terminal_is_empty() && self.staged.is_none()
    }
}
