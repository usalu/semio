//! ⏯️ ToolRun job observing the already mounted FEM analysis worker.

use std::mem::size_of;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, StepContext};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_job::{InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalJobReturnClaim, OriginalTurnFailure};
use semio_framework_job_payload::{JobPayloadStream, RetainedJobPayload, RetainedPayloadBuilder};
use semio_framework_tool_run::{ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepRing, ToolRunTickWriter, shared_work::{SharedWorkStatus, SharedWorkUpdate}};
use semio_framework_tool_run_tick_wire::ToolRunTickWireCursor;
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};

/// 🧵️ Owns only the observer port and tick publications; FEM results remain with the mounted worker.
pub struct FemAnalysisToolJob {
    identity: ToolRunIdentity,
    port: ControlledRetirement<semio_plugin::ToolRunJobPort>,
    writer: ControlledRetirement<ToolRunTickWriter>,
    successor: Option<ControlledRetirement<ToolRunTickWriter>>,
    fault: RetainedJobPayload,
    payload: RetainedPayloadBuilder,
    cursor: Option<ToolRunTickWireCursor>,
    position: usize,
    pending: Option<SharedWorkUpdate>,
    terminal: Option<SharedWorkStatus>,
    prepared: bool,
    delivered: bool,
    closing: bool,
}

impl FemAnalysisToolJob {
    /// 🌱️ Retains the exact framework port without constructing another FEM worker.
    pub fn new(identity: ToolRunIdentity, port: semio_plugin::ToolRunJobPort) -> Self {
        Self { identity, port: ControlledRetirement::retain(port), writer: ControlledRetirement::retain(ToolRunTickWriter::new(identity)), successor: None, fault: RetainedJobPayload::empty(JobPayloadStream::Fault), payload: RetainedPayloadBuilder::new(JobPayloadStream::Preview), cursor: None, position: 0, pending: None, terminal: None, prepared: false, delivered: false, closing: false }
    }

    fn move_allowed(cx: &StepContext<'_>, bytes: usize) -> bool {
        let grant = cx.retained_grant();
        !(if cx.original_retirement_active() { cx.retirement_should_yield() } else { cx.should_yield() }) && grant.maximum_items != 0 && grant.maximum_copy_bytes >= bytes && grant.maximum_depth != 0
    }

    fn paid_move(cx: &mut StepContext<'_>, bytes: usize) -> Result<(), OriginalTurnFailure> {
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(())
    }

    fn retire<T: RetireOwned>(owner: &mut ControlledRetirement<T>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let demand = owner.next_demand(4096)?;
        semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(4096, effect))
    }

    fn cleanup_preview(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(cursor) = self.cursor.as_mut() else { return Ok(self.payload.terminal_is_empty()); };
        if !semio_plugin_tool_run::original_tick_payload::close_original_tick_payload(cursor, &mut self.payload, &mut self.position, cx)? { return Ok(false); }
        let bytes = size_of::<Option<ToolRunTickWireCursor>>();
        if !Self::move_allowed(cx, bytes) { return Ok(false); }
        self.cursor = None;
        Self::paid_move(cx, bytes)?;
        Ok(true)
    }

    fn advance_delivered(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.cleanup_preview(cx)? { return Ok(()); }
        let status = self.pending.expect("delivered observer tick retains its source").status;
        if status != SharedWorkStatus::Running {
            let bytes = size_of::<Option<SharedWorkUpdate>>() + size_of::<Option<SharedWorkStatus>>() + 2 * size_of::<bool>();
            if !Self::move_allowed(cx, bytes) { return Ok(()); }
            self.pending = None; self.terminal = Some(status); self.prepared = false; self.delivered = false;
            return Self::paid_move(cx, bytes);
        }
        if self.successor.is_none() {
            let extra = size_of::<Option<ControlledRetirement<ToolRunTickWriter>>>();
            let grant = cx.retained_grant();
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < extra || grant.maximum_depth == 0 { return Ok(()); }
            let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant };
            let Some((next, mut progress)) = self.writer.original().expect("live observer writer").admit_original_successor(child)? else { return Ok(()) };
            self.successor = Some(ControlledRetirement::retain(next));
            progress.copied_bytes += extra;
            cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(());
        }
        if !self.writer.terminal_is_empty() { Self::retire(&mut self.writer, cx)?; return Ok(()); }
        let bytes = size_of::<ControlledRetirement<ToolRunTickWriter>>() + size_of::<Option<ControlledRetirement<ToolRunTickWriter>>>() + size_of::<Option<SharedWorkUpdate>>() + 2 * size_of::<bool>();
        if !Self::move_allowed(cx, bytes) { return Ok(()); }
        self.writer = self.successor.take().unwrap();
        self.pending = None; self.prepared = false; self.delivered = false;
        Self::paid_move(cx, bytes)
    }

    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if cx.is_cancelled() { return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into); }
        if self.delivered { self.advance_delivered(cx)?; return Ok(None); }
        if let Some(status) = self.terminal {
            return match status {
                SharedWorkStatus::Complete => JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into),
                SharedWorkStatus::Cancelled => JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into),
                SharedWorkStatus::Failed => JobOutcomeBorrow::admit_fault(cx, &self.fault).map_err(Into::into),
                SharedWorkStatus::Running => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "running observer cannot be terminal").into()),
            };
        }
        if self.pending.is_none() {
            let bytes = size_of::<Option<SharedWorkUpdate>>();
            let grant = cx.retained_grant();
            if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(None); }
            let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - bytes, ..grant };
            match self.port.original().expect("observer port remains retained").poll_shared_work(child) {
                semio_plugin::SharedWorkPortPoll::Update(update, mut progress) => { self.pending = Some(update); progress.copied_bytes += bytes; cx.consume_retained(progress)?; cx.consume_fuel(1); }
                semio_plugin::SharedWorkPortPoll::Waiting(progress) => { cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(None); }
                semio_plugin::SharedWorkPortPoll::Busy => return Ok(None),
                semio_plugin::SharedWorkPortPoll::Closed => return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into),
                semio_plugin::SharedWorkPortPoll::Unbound | semio_plugin::SharedWorkPortPoll::Unavailable => return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "mounted FEM observer lost its original port").into()),
            }
        }
        if !self.prepared {
            let bytes = size_of::<Option<ToolRunProgress>>() + size_of::<bool>();
            if !Self::move_allowed(cx, bytes) { return Ok(None); }
            let update = self.pending.unwrap();
            let sequence = self.writer.original().expect("live observer writer").next_sequence();
            self.writer.original_mut().expect("live observer writer").progress(ToolRunProgress { identity: self.identity, sequence, state: ToolRunState::Running, stage: update.stage, completed: update.completed, total: update.total, counters: Vec::new(), units_per_second: 0.0, conflicts: 0, steps: ToolRunStepRing::new() });
            self.prepared = true; Self::paid_move(cx, bytes)?; return Ok(None);
        }
        if self.cursor.is_none() {
            if let Some((cursor, progress)) = ToolRunTickWireCursor::admit(self.writer.original().expect("live observer writer"), None, cx.retained_grant())? { self.cursor = Some(cursor); cx.consume_retained(progress)?; }
            return Ok(None);
        }
        if !semio_plugin_tool_run::original_tick_payload::advance_original_tick_payload(self.writer.original().expect("live observer writer"), None, self.cursor.as_mut().unwrap(), &mut self.payload, &mut self.position, cx)? { return Ok(None); }
        let result = JobOutcomeBorrow::admit_preview_with_cursor(cx, self.payload.published().expect("sealed observer tick"), size_of::<bool>())?;
        if result.is_some() { self.delivered = true; }
        Ok(result)
    }

    fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(Default::default()); }
        if let Some(cursor) = self.cursor.as_ref() {
            if !cursor.terminal_is_empty() { return Ok(cursor.retirement_demands()); }
            if !self.payload.terminal_is_empty() { return self.payload.retirement_demands(); }
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<ToolRunTickWireCursor>>(), depth: 1, ..Default::default() });
        }
        if !self.writer.terminal_is_empty() { return self.writer.next_demand(4096); }
        if let Some(next) = self.successor.as_ref() { if !next.terminal_is_empty() { return next.next_demand(4096); } return Ok(RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<ToolRunTickWriter>>>(), depth: 1, ..Default::default() }); }
        if !self.port.terminal_is_empty() { return self.port.next_demand(4096); }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<SharedWorkUpdate>>() + size_of::<Option<SharedWorkStatus>>() + 3 * size_of::<bool>(), depth: 1, ..Default::default() })
    }
}

impl InteractiveJob for FemAnalysisToolJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _claim: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> { InteractiveJobStep::from_callback(self.step_value(cx)) }
    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            JobOutcomeKind::Fault => descriptor.fault(&self.fault),
            JobOutcomeKind::PreviewReady => descriptor.preview(self.payload.published().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "observer tick is not retained"))?),
            _ => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "unsupported FEM observer outcome")),
        }
    }
    fn begin_close(&mut self) { self.closing = true; }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        cx.with_original_retirement(|cx| {
            if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
            self.begin_close();
            if self.cursor.is_some() { let before = cx.retained_progress(); self.cleanup_preview(cx)?; let after = cx.retained_progress(); return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: after.copied_items - before.copied_items, copied_bytes: after.copied_bytes - before.copied_bytes, retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes } }); }
            if !self.writer.terminal_is_empty() { return Self::retire(&mut self.writer, cx); }
            if let Some(next) = self.successor.as_mut() {
                if !next.terminal_is_empty() { return Self::retire(next, cx); }
                let bytes = size_of::<Option<ControlledRetirement<ToolRunTickWriter>>>();
                if !Self::move_allowed(cx, bytes) { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
                self.successor = None; Self::paid_move(cx, bytes)?;
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } });
            }
            if !self.port.terminal_is_empty() { return Self::retire(&mut self.port, cx); }
            let bytes = size_of::<Option<SharedWorkUpdate>>() + size_of::<Option<SharedWorkStatus>>() + 3 * size_of::<bool>();
            if !Self::move_allowed(cx, bytes) { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
            self.pending = None; self.terminal = None; self.prepared = false; self.delivered = false; self.closing = false;
            Self::paid_move(cx, bytes)?;
            Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } })
        })
    }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> { Ok(self.close_demand()?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand()?.depth) }
    fn terminal_is_empty(&self) -> bool { self.cursor.is_none() && self.payload.terminal_is_empty() && self.writer.terminal_is_empty() && self.successor.is_none() && self.port.terminal_is_empty() && self.fault.terminal_is_empty() && self.pending.is_none() && self.terminal.is_none() && !self.prepared && !self.delivered && !self.closing }
}
