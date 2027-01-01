//! 🗺️ Revision-bound native coverage rows with bounded ToolRun publication.

use super::source::CoveragePayload;
use semio_acoustic_simulation::{CoveragePlan, coverage_record::{CoverageCell, CoverageRowBuilder, CoverageRowHeader, COVERAGE_CELL_SIZE}};
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalJobReturnClaim, OriginalTurnFailure, StepContext};
use semio_framework_job_payload::{JobPayloadStream, RetainedJobPayload, RetainedPayloadBuilder};
use semio_framework_tool_run::{ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepRing, ToolRunTickWriter};
use semio_framework_tool_run_tick_wire::{ToolRunTickPayloadSource, ToolRunTickWireCursor};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};
use std::mem::size_of;

type Writer = ControlledRetirement<ToolRunTickWriter>;

/// 🗺️ Publishes a validated coverage plan one row at a time.
pub struct CoverageJob {
    identity: ToolRunIdentity,
    plan: Option<CoveragePlan>,
    rows: u8,
    columns: u8,
    source_ordinal: u8,
    row: u8,
    column: u8,
    building: Option<CoverageRowBuilder>,
    writer: Writer,
    successor: Option<Writer>,
    tick: Option<ToolRunTickWireCursor>,
    payload: RetainedPayloadBuilder,
    source: Option<CoveragePayload>,
    fault: RetainedJobPayload,
    position: usize,
    prepared: bool,
    delivered: bool,
    done: bool,
    closing: bool,
}

impl CoverageJob {
    /// 🌱️ Binds a validated plan to a source and document revision.
    pub fn new(identity: ToolRunIdentity, plan: CoveragePlan, source_ordinal: u8) -> Self {
        let grid = plan.grid();
        Self {
            identity, plan: Some(plan), rows: grid.rows as u8, columns: grid.columns as u8, source_ordinal, row: 0, column: 0, building: None,
            writer: Writer::retain(ToolRunTickWriter::new(identity)), successor: None,
            tick: None, payload: RetainedPayloadBuilder::new(JobPayloadStream::Preview), source: None,
            fault: RetainedJobPayload::empty(JobPayloadStream::Fault), position: 0,
            prepared: false, delivered: false, done: false, closing: false,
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
        if self.row + 1 == self.rows {
            let bytes = size_of::<Option<CoveragePayload>>() + 2 * size_of::<bool>();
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
        let bytes = size_of::<Writer>() + size_of::<Option<Writer>>() + size_of::<Option<CoveragePayload>>() + 2 * size_of::<u8>() + 2 * size_of::<bool>();
        if !Self::funded(cx, bytes) { return Ok(()); }
        self.writer = self.successor.take().expect("paid successor");
        self.source = None;
        self.row += 1;
        self.column = 0;
        self.prepared = false;
        self.delivered = false;
        Self::charge(cx, bytes)
    }

    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() { return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into); }
        if self.delivered { self.advance_delivered(cx)?; return Ok(None); }
        if self.done { return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into); }
        if self.building.is_none() && self.source.is_none() {
            let bytes = size_of::<Option<CoverageRowBuilder>>();
            if !Self::funded(cx, bytes) { return Ok(None); }
            let grid = self.plan.as_ref().expect("live plan").grid();
            let header = CoverageRowHeader { row: self.row, rows: self.rows, columns: self.columns, source_ordinal: self.source_ordinal, listening_height: grid.height };
            self.building = Some(CoverageRowBuilder::new(header).map_err(|message| ValueError::literal(ValueRefusalKind::InvalidValue, message))?);
            Self::charge(cx, bytes)?;
            return Ok(None);
        }
        if self.column < self.columns {
            let bytes = COVERAGE_CELL_SIZE + size_of::<u8>();
            if cx.fuel_remaining() < 38 || !Self::funded(cx, bytes) || !cx.charge_work_units(37) { return Ok(None); }
            let cell = self.plan.as_ref().expect("live plan").cell(self.row as usize, self.column as usize).expect("validated coverage extent");
            self.building.as_mut().expect("row builder").set_cell(self.column as usize, CoverageCell::from(&cell))
                .map_err(|message| ValueError::literal(ValueRefusalKind::InvalidValue, message))?;
            self.column += 1;
            Self::charge(cx, bytes)?;
            return Ok(None);
        }
        if self.source.is_none() {
            let bytes = size_of::<Option<CoverageRowBuilder>>() + size_of::<Option<CoveragePayload>>();
            if !Self::funded(cx, bytes) { return Ok(None); }
            let row = self.building.take().expect("completed row").finish();
            self.source = Some(CoveragePayload::from_row(row, 1)?);
            Self::charge(cx, bytes)?;
            return Ok(None);
        }
        if !self.prepared {
            let bytes = size_of::<Option<ToolRunProgress>>() + size_of::<bool>();
            if !Self::funded(cx, bytes) { return Ok(None); }
            let writer = self.writer.original_mut().expect("live writer");
            writer.progress(ToolRunProgress {
                identity: self.identity, sequence: writer.next_sequence(), state: ToolRunState::Running,
                stage: 0, completed: u64::from(self.row + 1) * u64::from(self.columns), total: Some(u64::from(self.rows) * u64::from(self.columns)),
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
        size_of::<Option<CoveragePlan>>() + size_of::<Option<CoverageRowBuilder>>() + size_of::<Option<CoveragePayload>>() + 4 * size_of::<bool>()
    }

    fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(tick) = self.tick.as_ref() {
            if !tick.terminal_is_empty() { return Ok(tick.retirement_demands()); }
            if !self.payload.terminal_is_empty() { return self.payload.retirement_demands(); }
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<ToolRunTickWireCursor>>(), depth: 1, ..Default::default() });
        }
        if !self.writer.terminal_is_empty() { return self.writer.next_demand(4096); }
        if let Some(next) = self.successor.as_ref() {
            if !next.terminal_is_empty() { return next.next_demand(4096); }
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<Writer>>(), depth: 1, ..Default::default() });
        }
        if self.terminal_is_empty() { return Ok(Default::default()); }
        Ok(RetirementDemand { copy_bytes: Self::clear_bytes(), depth: 1, ..Default::default() })
    }
}

impl InteractiveJob for CoverageJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _claim: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_value(cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            JobOutcomeKind::Fault => descriptor.fault(&self.fault),
            JobOutcomeKind::PreviewReady => descriptor.preview(self.payload.published().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "coverage tick is absent"))?),
            _ => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "unsupported coverage outcome")),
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
                self.plan = None;
                self.building = None;
                self.source = None;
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
        self.plan.is_none() && self.building.is_none() && self.writer.terminal_is_empty()
            && self.successor.is_none() && self.tick.is_none() && self.payload.terminal_is_empty()
            && self.source.is_none() && self.fault.terminal_is_empty() && !self.prepared && !self.delivered && !self.done && !self.closing
    }
}


#[cfg(test)]
#[path = "coverage_job_tests.rs"]
mod tests;
