//! ⏯️ Revision-bound native specular analysis with bounded tick publication.

use super::{custody::{SpecularCustody, SpecularSeed}, source::SpecularPayload};
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalJobReturnClaim, OriginalTurnFailure, StepContext};
use semio_framework_job_payload::{JobPayloadStream, RetainedJobPayload, RetainedPayloadBuilder};
use semio_framework_tool_run::{ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepRing, ToolRunTickWriter};
use semio_framework_tool_run_tick_wire::{ToolRunTickPayloadSource, ToolRunTickWireCursor};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};
use std::mem::size_of;

const PATHS_PER_TURN: usize = 4096;

/// ⏯️ Retains and publishes a revision-bound specular analysis.
pub struct SpecularJob {
    identity: ToolRunIdentity,
    order: u32,
    seed: Option<SpecularSeed>,
    work: SpecularCustody,
    writer: ControlledRetirement<ToolRunTickWriter>,
    successor: Option<ControlledRetirement<ToolRunTickWriter>>,
    tick: Option<ToolRunTickWireCursor>,
    payload: RetainedPayloadBuilder,
    source: Option<SpecularPayload>,
    fault: RetainedJobPayload,
    position: usize,
    completed: usize,
    total: usize,
    pending: bool,
    prepared: bool,
    final_tick: bool,
    delivered: bool,
    done: bool,
    closing: bool,
}

impl SpecularJob {
    /// 🌱️ Creates a job from an independently validated pair seed.
    pub fn new(identity: ToolRunIdentity, seed: SpecularSeed) -> Self {
        Self {
            identity, order: seed.max_order, seed: Some(seed), work: SpecularCustody::empty(),
            writer: ControlledRetirement::retain(ToolRunTickWriter::new(identity)), successor: None,
            tick: None, payload: RetainedPayloadBuilder::new(JobPayloadStream::Preview), source: None,
            fault: RetainedJobPayload::empty(JobPayloadStream::Fault), position: 0, completed: 0, total: 0,
            pending: false, prepared: false, final_tick: false, delivered: false, done: false, closing: false,
        }
    }

    fn move_allowed(cx: &StepContext<'_>, demand: RetirementDemand) -> bool {
        !(if cx.original_retirement_active() { cx.retirement_should_yield() } else { cx.should_yield() })
            && cx.fuel_remaining() > 0 && cx.retained_work_can_enter(demand)
    }

    fn charge(cx: &mut StepContext<'_>, bytes: usize, released: usize) -> Result<(), OriginalTurnFailure> {
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, released_bytes: released, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(())
    }

    fn retire<T: RetireOwned>(owner: &mut ControlledRetirement<T>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let demand = owner.next_demand(4096)?;
        semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(4096, effect))
    }

    fn clean_tick(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(tick) = self.tick.as_mut() else { return Ok(self.payload.terminal_is_empty()); };
        if !semio_plugin_tool_run::original_tick_payload::close_original_tick_payload(tick, &mut self.payload, &mut self.position, cx)? { return Ok(false); }
        let bytes = size_of::<Option<ToolRunTickWireCursor>>();
        if !Self::move_allowed(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(false); }
        self.tick = None;
        Self::charge(cx, bytes, 0)?;
        Ok(true)
    }

    fn advance_delivered(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.clean_tick(cx)? { return Ok(()); }
        if self.final_tick {
            let bytes = size_of::<Option<SpecularPayload>>() + 3 * size_of::<bool>();
            if !Self::move_allowed(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(()); }
            self.source = None; self.done = true; self.delivered = false; self.pending = false;
            return Self::charge(cx, bytes, 0);
        }
        if self.successor.is_none() {
            let extra = size_of::<Option<ControlledRetirement<ToolRunTickWriter>>>();
            let grant = cx.retained_grant();
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < extra || grant.maximum_depth == 0 { return Ok(()); }
            let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant };
            let Some((next, mut progress)) = self.writer.original().expect("live writer").admit_original_successor(child)? else { return Ok(()) };
            self.successor = Some(ControlledRetirement::retain(next));
            progress.copied_bytes += extra;
            cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(());
        }
        if !self.writer.terminal_is_empty() { Self::retire(&mut self.writer, cx)?; return Ok(()); }
        let bytes = size_of::<ControlledRetirement<ToolRunTickWriter>>() + size_of::<Option<ControlledRetirement<ToolRunTickWriter>>>() + 2 * size_of::<bool>();
        if !Self::move_allowed(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(()); }
        self.writer = self.successor.take().expect("retained successor");
        self.pending = false; self.prepared = false; self.delivered = false;
        Self::charge(cx, bytes, 0)
    }

    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if cx.is_cancelled() { return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into); }
        if self.delivered { self.advance_delivered(cx)?; return Ok(None); }
        if self.done { return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into); }
        if self.work.cursor_mut().is_none() {
            let seed = self.seed.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "specular pair is absent"))?;
            self.work.admit(seed, self.order, cx)?;
            return Ok(None);
        }
        if !self.pending {
            if cx.should_yield() { return Ok(None); }
            let n = self.order as usize;
            let total = 1 + 2 * n * (n + 1) * (2 * n + 1) / 3 + 2 * n;
            let fuel = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX);
            let budget = PATHS_PER_TURN.min(fuel).min(total.saturating_sub(self.completed));
            if budget == 0 || !cx.charge_work_units(budget as u64) { return Ok(None); }
            let result = self.work.cursor_mut().expect("settled cursor").advance(budget)
                .map_err(|message| ValueError::literal(ValueRefusalKind::InvalidValue, message))?;
            self.completed = result.completed; self.total = result.total; self.final_tick = result.finished; self.pending = true;
            return Ok(None);
        }
        if self.final_tick && self.source.is_none() {
            let bytes = size_of::<Option<SpecularPayload>>();
            if !Self::move_allowed(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(None); }
            self.source = Some(SpecularPayload::from_cursor(self.work.cursor_mut().expect("settled cursor"))
                .map_err(|message| ValueError::literal(ValueRefusalKind::InvalidValue, message))?);
            Self::charge(cx, bytes, 0)?;
            return Ok(None);
        }
        if !self.prepared {
            let bytes = size_of::<Option<ToolRunProgress>>() + size_of::<bool>();
            if !Self::move_allowed(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(None); }
            let writer = self.writer.original_mut().expect("live writer");
            writer.progress(ToolRunProgress { identity: self.identity, sequence: writer.next_sequence(), state: ToolRunState::Running,
                stage: 0, completed: self.completed as u64, total: Some(self.total as u64), counters: Vec::new(), units_per_second: 0.0, conflicts: 0, steps: ToolRunStepRing::new() });
            self.prepared = true; Self::charge(cx, bytes, 0)?; return Ok(None);
        }
        if self.tick.is_none() {
            let writer = self.writer.original().expect("live writer");
            let source = self.source.as_ref().map(|value| value as &dyn ToolRunTickPayloadSource);
            if let Some((tick, progress)) = ToolRunTickWireCursor::admit(writer, source, cx.retained_grant())? {
                self.tick = Some(tick); cx.consume_retained(progress)?;
            }
            return Ok(None);
        }
        let source = self.source.as_ref().map(|value| value as &dyn ToolRunTickPayloadSource);
        if !semio_plugin_tool_run::original_tick_payload::advance_original_tick_payload(self.writer.original().expect("live writer"), source, self.tick.as_mut().expect("tick"), &mut self.payload, &mut self.position, cx)? { return Ok(None); }
        let result = JobOutcomeBorrow::admit_preview_with_cursor(cx, self.payload.published().expect("sealed tick"), size_of::<bool>())?;
        if result.is_some() { self.delivered = true; }
        Ok(result)
    }
}

impl InteractiveJob for SpecularJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _claim: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_value(cx))
    }
    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            JobOutcomeKind::Fault => descriptor.fault(&self.fault),
            JobOutcomeKind::PreviewReady => descriptor.preview(self.payload.published().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "specular tick is absent"))?),
            _ => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "unsupported specular outcome")),
        }
    }
    fn begin_close(&mut self) { self.closing = true; }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        cx.with_original_retirement(|cx| {
            if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
            self.begin_close();
            let before = cx.retained_progress();
            if self.tick.is_some() { self.clean_tick(cx)?; }
            else if !self.work.terminal_is_empty() { self.work.close_step(cx)?; }
            else if !self.writer.terminal_is_empty() { Self::retire(&mut self.writer, cx)?; }
            else if let Some(next) = self.successor.as_mut() {
                if !next.terminal_is_empty() { Self::retire(next, cx)?; }
                else {
                    let bytes = size_of::<Option<ControlledRetirement<ToolRunTickWriter>>>();
                    if Self::move_allowed(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) {
                        self.successor = None; Self::charge(cx, bytes, 0)?;
                    }
                }
            } else {
                let bytes = size_of::<Option<SpecularSeed>>() + size_of::<Option<SpecularPayload>>() + 6 * size_of::<bool>();
                if Self::move_allowed(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) {
                    self.seed = None; self.source = None; self.pending = false; self.prepared = false; self.final_tick = false; self.delivered = false; self.done = false; self.closing = false;
                    Self::charge(cx, bytes, 0)?;
                }
            }
            let after = cx.retained_progress();
            let progress = RetainedCloneProgress { copied_items: after.copied_items - before.copied_items, copied_bytes: after.copied_bytes - before.copied_bytes,
                retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes };
            Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } })
        })
    }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> { Ok(self.close_demand()?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.depth) }
    fn terminal_is_empty(&self) -> bool {
        self.seed.is_none() && self.work.terminal_is_empty() && self.writer.terminal_is_empty() && self.successor.is_none()
            && self.tick.is_none() && self.payload.terminal_is_empty() && self.source.is_none() && self.fault.terminal_is_empty()
            && !self.pending && !self.prepared && !self.final_tick && !self.delivered && !self.done && !self.closing
    }
}

impl SpecularJob {
    fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(tick) = self.tick.as_ref() {
            if !tick.terminal_is_empty() { return Ok(tick.retirement_demands()); }
            if !self.payload.terminal_is_empty() { return self.payload.retirement_demands(); }
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<ToolRunTickWireCursor>>(), depth: 1, ..Default::default() });
        }
        if !self.work.terminal_is_empty() { return Ok(self.work.close_demand()); }
        if !self.writer.terminal_is_empty() { return self.writer.next_demand(4096); }
        if let Some(next) = self.successor.as_ref() {
            if !next.terminal_is_empty() { return next.next_demand(4096); }
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<ToolRunTickWriter>>>(), depth: 1, ..Default::default() });
        }
        if self.terminal_is_empty() { return Ok(Default::default()); }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<SpecularSeed>>() + size_of::<Option<SpecularPayload>>() + 6 * size_of::<bool>(), depth: 1, ..Default::default() })
    }
}

#[cfg(test)]
#[path = "job_tests.rs"]
mod tests;
