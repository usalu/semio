//! 📡️ Revision-bound native frequency analysis with bounded ToolRun publication.

use super::{frequency_custody::{FrequencyCustody, FrequencySeed}, frequency_result, source::FixedToolRunPayload};
use semio_acoustic_simulation::room_frequency::RoomFrequencyProgress;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalJobReturnClaim, OriginalTurnFailure, StepContext};
use semio_framework_job_payload::{JobPayloadStream, RetainedJobPayload, RetainedPayloadBuilder};
use semio_framework_tool_run::{ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepRing, ToolRunTickWriter};
use semio_framework_tool_run_tick_wire::{ToolRunTickPayloadSource, ToolRunTickWireCursor};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};
use std::mem::size_of;

type FrequencyPayload = FixedToolRunPayload<{frequency_result::LISTENING_BYTES}>;
type Writer = ControlledRetirement<ToolRunTickWriter>;

#[derive(Clone, Copy)]
struct Report {
    stage: u16,
    completed: usize,
    total: usize,
    final_result: bool,
}

impl Report {
    fn new(progress: RoomFrequencyProgress, final_result: bool) -> Self {
        let (stage, completed, total) = match progress {
            RoomFrequencyProgress::Impulse { frames, total } => (0, frames, total),
            RoomFrequencyProgress::Spectrum { operations, total } => (1, operations, total),
            RoomFrequencyProgress::Correlation { operations, total } => (2, operations, total),
        };
        Self { stage, completed, total, final_result }
    }

    fn should_send(self, previous: Option<Self>) -> bool {
        self.final_result || previous.is_none_or(|last| {
            self.stage != last.stage || self.bucket() != last.bucket()
        })
    }

    fn bucket(self) -> usize { self.completed.saturating_mul(20).checked_div(self.total).unwrap_or(0) }
}

/// 🎧️ Drives the selected pair and publishes its headphone response to the active editor run.
pub struct FrequencyJob {
    identity: ToolRunIdentity,
    seed: Option<FrequencySeed>,
    work: FrequencyCustody,
    writer: Writer,
    successor: Option<Writer>,
    tick: Option<ToolRunTickWireCursor>,
    payload: RetainedPayloadBuilder,
    source: Option<FrequencyPayload>,
    fault: RetainedJobPayload,
    position: usize,
    last: Option<Report>,
    pending: Option<Report>,
    prepared: bool,
    delivered: bool,
    done: bool,
    closing: bool,
}

impl FrequencyJob {
    /// 🌱️ Binds a compact pair selection to the caller's document operation and revision.
    pub fn new(identity: ToolRunIdentity, seed: FrequencySeed) -> Self {
        Self {
            identity, seed: Some(seed), work: FrequencyCustody::empty(),
            writer: Writer::retain(ToolRunTickWriter::new(identity)), successor: None,
            tick: None, payload: RetainedPayloadBuilder::new(JobPayloadStream::Preview), source: None,
            fault: RetainedJobPayload::empty(JobPayloadStream::Fault), position: 0,
            last: None, pending: None, prepared: false, delivered: false, done: false, closing: false,
        }
    }

    fn funded(cx: &StepContext<'_>, bytes: usize) -> bool {
        !(if cx.original_retirement_active() { cx.retirement_should_yield() } else { cx.should_yield() })
            && cx.fuel_remaining() > 0
            && cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() })
    }

    fn charge(cx: &mut StepContext<'_>, bytes: usize) -> Result<(), OriginalTurnFailure> {
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(())
    }

    fn retire_writer(writer: &mut Writer, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let demand = writer.next_demand(4096)?;
        semio_framework_job::close_original_effect_step(cx, demand, |effect| writer.step(4096, effect))
    }

    fn clean_tick(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(tick) = self.tick.as_mut() else { return Ok(self.payload.terminal_is_empty()); };
        if !semio_plugin_tool_run::original_tick_payload::close_original_tick_payload(tick, &mut self.payload, &mut self.position, cx)? { return Ok(false); }
        let bytes = size_of::<Option<ToolRunTickWireCursor>>();
        if !Self::funded(cx, bytes) { return Ok(false); }
        self.tick = None;
        Self::charge(cx, bytes)?;
        Ok(true)
    }

    fn advance_delivered(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.clean_tick(cx)? { return Ok(()); }
        let report = self.pending.expect("delivered report");
        if report.final_result {
            let bytes = size_of::<Option<FrequencyPayload>>() + 2 * size_of::<bool>();
            if !Self::funded(cx, bytes) { return Ok(()); }
            self.source = None;
            self.done = true;
            self.delivered = false;
            return Self::charge(cx, bytes);
        }
        if self.successor.is_none() {
            let extra = size_of::<Option<Writer>>();
            let grant = cx.retained_grant();
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < extra || grant.maximum_depth == 0 { return Ok(()); }
            let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant };
            let Some((next, mut progress)) = self.writer.original().expect("live writer").admit_original_successor(child)? else { return Ok(()); };
            self.successor = Some(Writer::retain(next));
            progress.copied_bytes += extra;
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            return Ok(());
        }
        if !self.writer.terminal_is_empty() { Self::retire_writer(&mut self.writer, cx)?; return Ok(()); }
        let bytes = size_of::<Writer>() + size_of::<Option<Writer>>() + 2 * size_of::<Option<Report>>() + 2 * size_of::<bool>();
        if !Self::funded(cx, bytes) { return Ok(()); }
        self.writer = self.successor.take().expect("paid successor");
        self.last = self.pending.take();
        self.prepared = false;
        self.delivered = false;
        Self::charge(cx, bytes)
    }

    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() { return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into); }
        if self.delivered { self.advance_delivered(cx)?; return Ok(None); }
        if self.done { return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into); }
        let seed = self.seed.as_ref().expect("live pair seed");
        let Some(cursor) = self.work.cursor() else {
            self.work.admit(seed, cx)?;
            return Ok(None);
        };

        if self.pending.is_none() {
            let report = Report::new(cursor.progress(), cursor.correlation_result().is_some());
            if report.should_send(self.last) {
                let bytes = size_of::<Option<Report>>();
                if Self::funded(cx, bytes) {
                    self.pending = Some(report);
                    Self::charge(cx, bytes)?;
                }
            } else {
                self.work.advance(cx)?;
            }
            return Ok(None);
        }

        let report = self.pending.expect("scheduled report");
        if report.final_result && self.source.is_none() {
            let bytes = size_of::<Option<FrequencyPayload>>();
            if !Self::funded(cx, bytes) { return Ok(None); }
            let (source, listener) = seed.ordinals();
            let response = cursor.result().expect("completed response");
            let correlation = cursor.correlation_result().expect("completed correlation");
            let payload = frequency_result::encode_listening(source, listener, response, correlation)
                .map_err(|error| ValueError::literal(ValueRefusalKind::InvalidValue, error))?;
            self.source = Some(FrequencyPayload::new(payload));
            Self::charge(cx, bytes)?;
            return Ok(None);
        }
        if !self.prepared {
            let bytes = size_of::<Option<ToolRunProgress>>() + size_of::<bool>();
            if !Self::funded(cx, bytes) { return Ok(None); }
            let writer = self.writer.original_mut().expect("live writer");
            writer.progress(ToolRunProgress {
                identity: self.identity, sequence: writer.next_sequence(), state: ToolRunState::Running,
                stage: report.stage, completed: report.completed as u64, total: Some(report.total as u64),
                counters: Vec::new(), units_per_second: 0.0, conflicts: 0, steps: ToolRunStepRing::new(),
            });
            self.prepared = true;
            Self::charge(cx, bytes)?;
            return Ok(None);
        }

        let source = self.source.as_ref().map(|value| value as &dyn ToolRunTickPayloadSource);
        let writer = self.writer.original().expect("live writer");
        let Some(tick) = self.tick.as_mut() else {
            if let Some((tick, progress)) = ToolRunTickWireCursor::admit(writer, source, cx.retained_grant())? {
                self.tick = Some(tick);
                cx.consume_retained(progress)?;
            }
            return Ok(None);
        };
        if !semio_plugin_tool_run::original_tick_payload::advance_original_tick_payload(writer, source, tick, &mut self.payload, &mut self.position, cx)? {
            return Ok(None);
        }
        let result = JobOutcomeBorrow::admit_preview_with_cursor(cx, self.payload.published().expect("sealed tick"), size_of::<bool>())?;
        if result.is_some() { self.delivered = true; }
        Ok(result)
    }

    fn clear_bytes() -> usize {
        size_of::<Option<FrequencySeed>>() + size_of::<Option<FrequencyPayload>>()
            + 2 * size_of::<Option<Report>>() + 4 * size_of::<bool>()
    }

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
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<Writer>>(), depth: 1, ..Default::default() });
        }
        if self.terminal_is_empty() { return Ok(Default::default()); }
        Ok(RetirementDemand { copy_bytes: Self::clear_bytes(), depth: 1, ..Default::default() })
    }
}

impl InteractiveJob for FrequencyJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _claim: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_value(cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            JobOutcomeKind::Fault => descriptor.fault(&self.fault),
            JobOutcomeKind::PreviewReady => descriptor.preview(self.payload.published().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "frequency tick is absent"))?),
            _ => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "unsupported frequency outcome")),
        }
    }

    fn begin_close(&mut self) { self.closing = true; }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        cx.with_original_retirement(|cx| {
            if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
            self.begin_close();
            let before = cx.retained_progress();
            if self.tick.is_some() {
                self.clean_tick(cx)?;
            } else if !self.work.terminal_is_empty() {
                self.work.close_step(cx)?;
            } else if !self.writer.terminal_is_empty() {
                Self::retire_writer(&mut self.writer, cx)?;
            } else if let Some(next) = self.successor.as_mut() {
                if !next.terminal_is_empty() {
                    Self::retire_writer(next, cx)?;
                } else if Self::funded(cx, size_of::<Option<Writer>>()) {
                    self.successor = None;
                    Self::charge(cx, size_of::<Option<Writer>>())?;
                }
            } else if Self::funded(cx, Self::clear_bytes()) {
                self.seed = None;
                self.source = None;
                self.last = None;
                self.pending = None;
                self.prepared = false;
                self.delivered = false;
                self.done = false;
                self.closing = false;
                Self::charge(cx, Self::clear_bytes())?;
            }
            let after = cx.retained_progress();
            let progress = RetainedCloneProgress {
                copied_items: after.copied_items - before.copied_items,
                copied_bytes: after.copied_bytes - before.copied_bytes,
                retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes,
                released_bytes: after.released_bytes - before.released_bytes,
            };
            Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } })
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> { Ok(self.close_demand()?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.depth) }

    fn terminal_is_empty(&self) -> bool {
        self.seed.is_none() && self.work.terminal_is_empty() && self.writer.terminal_is_empty()
            && self.successor.is_none() && self.tick.is_none() && self.payload.terminal_is_empty()
            && self.source.is_none() && self.fault.terminal_is_empty() && self.last.is_none()
            && self.pending.is_none() && !self.prepared && !self.delivered && !self.done && !self.closing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_gates_subsequent_ticks_but_keeps_stage_change_and_completion() {
        let impulse = Report::new(RoomFrequencyProgress::Impulse { frames: 480, total: 48000 }, false);
        assert!(impulse.should_send(None));
        let nearby = Report::new(RoomFrequencyProgress::Impulse { frames: 960, total: 48000 }, false);
        assert!(!nearby.should_send(Some(impulse)));
        let spectrum = Report::new(RoomFrequencyProgress::Spectrum { operations: 0, total: 100 }, false);
        assert!(spectrum.should_send(Some(nearby)));
        let complete = Report::new(RoomFrequencyProgress::Spectrum { operations: 100, total: 100 }, true);
        assert!(complete.should_send(Some(complete)));
    }
}

#[cfg(test)]
#[path = "frequency_job_tests.rs"]
mod job_tests;
