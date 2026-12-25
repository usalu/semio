//! 🏃️ The nest run job and its revalidation job: thin adapters from the framework's job protocol to
//! [`Nest2dNestSession`](super::session::Nest2dNestSession). The run is resident, never restarted by an edit
//! and never complete; once nothing is left to compute it waits for the next edit.

#[path = "📤️outbox/🦀️.rs"]
mod outbox;

use super::session::{contradicts, drag_rows, Nest2dNestSession};
use super::Nest2dRunView;
use crate::mutations::{move_placements::MovePlacements, set_placements::SetPlacements, Nest2dMutation};
use crate::schema::snapshot::*;
use outbox::Outbox;
use semio_os_kernel::OpBinary;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalTurnFailure, RetainedCloneProgress, StepContext};
use semio_framework_job_publication::JobPublicationKind;
use semio_framework_tool_run::payload_stream::{ToolRunPayloadUpdate, TOOL_RUN_PAYLOAD_CHUNK_BYTES};
use semio_framework_tool_run::{ToolRunCounter, ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepKind, ToolRunStepRing, ToolRunTickWriter, TOOL_RUN_REASON_CONFLICT};
use semio_plugin::{ToolRunJobPort, ToolRunRetargetableJob};
use semio_s_plugin_nest_engine::planar::NestPhase;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

/// ⚖️ Engine quanta one preview covers at most.
pub const QUANTA_PER_TICK: u32 = 8;

/// 📏️ The most encoded bytes one published operation may take: a member store folds no larger one.
const OPERATION_BYTES_MAX: usize = 4096;

/// 🚚️ The operation bytes one tick carries at most; the rest of the tick belongs to the preview payload.
const TICK_OPERATION_BYTES: usize = semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX / 2;

/// 🧾️ The rows the run last published, replayed from the provisional ops it was rebuilt with.
pub fn warm_rows(provisional: &[Nest2dMutation]) -> Vec<Nest2dPlacement> {
    let mut rows = BTreeMap::new();
    for mutation in provisional {
        let published = match mutation {
            Nest2dMutation::SetPlacements(set) => {
                rows.clear();
                &set.placements
            }
            Nest2dMutation::MovePlacements(moved) => &moved.placements,
            _ => continue,
        };
        rows.extend(published.iter().map(|row| (row.key(), row.clone())));
    }
    rows.into_values().collect()
}

/// ✂️ The encoded operations that publish one layout: `set-placements` with the first rows, then `move-placements` adding the rest, each halved until it fits [`OPERATION_BYTES_MAX`].
pub fn layout_ops(rows: &[Nest2dPlacement]) -> Result<Vec<Vec<u8>>, protocol::ProtocolError> {
    fn split(rows: &[Nest2dPlacement], operations: &mut Vec<Vec<u8>>) -> Result<(), protocol::ProtocolError> {
        let placements = rows.to_vec();
        let operation = if operations.is_empty() { Nest2dMutation::SetPlacements(SetPlacements { placements }) } else { Nest2dMutation::MovePlacements(MovePlacements { placements }) };
        let bytes = operation.encode_op()?;
        if bytes.len() <= OPERATION_BYTES_MAX || rows.len() <= 1 {
            operations.push(bytes);
            return Ok(());
        }
        let (first, rest) = rows.split_at(rows.len() / 2);
        split(first, operations)?;
        split(rest, operations)
    }
    let mut operations = Vec::new();
    split(rows, &mut operations)?;
    Ok(operations)
}

fn phase_stage(phase: NestPhase) -> u16 {
    match phase {
        NestPhase::Constructing => 0,
        NestPhase::Improving => 1,
        NestPhase::Compressing | NestPhase::Done => 2,
    }
}

/// 🏃️ The resident run job.
pub struct Nest2dNestRunJob {
    writer: ToolRunTickWriter,
    port: ToolRunJobPort,
    session: Nest2dNestSession,
    outbox: Option<Box<Outbox>>,
    chunks: VecDeque<(ToolRunPayloadUpdate, Vec<u8>)>,
    operations: VecDeque<Vec<u8>>,
    published: Vec<Nest2dPlacement>,
    restate: bool,
    restating: bool,
    replacing: bool,
    owed: bool,
    announce: bool,
    publications: u64,
    closing: bool,
    closed: bool,
}

impl Nest2dNestRunJob {
    pub fn new(identity: ToolRunIdentity, base: Arc<Nest2dSnapshot>, port: ToolRunJobPort, provisional: &[Nest2dMutation]) -> Self {
        let published = base.placements.clone();
        Self {
            writer: ToolRunTickWriter::with_provisional_base(identity, u32::try_from(provisional.len()).unwrap_or(u32::MAX)),
            port,
            session: Nest2dNestSession::new(base, &warm_rows(provisional)),
            outbox: None,
            chunks: VecDeque::new(),
            operations: VecDeque::new(),
            published,
            restate: !provisional.is_empty(),
            restating: !provisional.is_empty(),
            replacing: false,
            owed: false,
            announce: true,
            publications: 0,
            closing: false,
            closed: false,
        }
    }

    /// 👁️ What the next preview shows.
    pub fn view(&self) -> Nest2dRunView {
        let metrics = self.session.metrics();
        Nest2dRunView {
            phase: metrics.phase.id().into(),
            live: self.session.live_rows(),
            best: self.session.best_rows(),
            placed: metrics.placed,
            unplaced: metrics.unplaced,
            utilisation: metrics.utilization,
            iterations: metrics.iterations,
            history: metrics.history.iter().map(|improvement| improvement.utilization).collect(),
            used_stock: metrics.used_stock,
            used_length: metrics.used_length,
            work_units: metrics.work_units,
            unplaced_keys: self.session.unplaced(),
            overlapping: self.session.overlapping(),
            conflicts: self.session.conflicts(),
            refusal: self.session.refusal().map(Into::into),
        }
    }

    fn progress(&self, view: &Nest2dRunView) -> ToolRunProgress {
        let identity = self.writer.identity();
        let counters = [u64::from(view.placed), u64::from(view.unplaced), (view.utilisation * 100.0).round() as u64, view.iterations];
        ToolRunProgress {
            identity,
            sequence: 0,
            state: ToolRunState::Running,
            stage: phase_stage(self.session.metrics().phase),
            completed: view.work_units,
            total: self.session.base().rules.work_limit,
            counters: counters.into_iter().enumerate().map(|(counter, value)| ToolRunCounter { counter: counter as u16, value }).collect(),
            units_per_second: 0.0,
            conflicts: u32::try_from(view.conflicts.len()).unwrap_or(u32::MAX),
            steps: ToolRunStepRing::new(),
        }
    }

    fn lend(&mut self, payload: Option<(ToolRunPayloadUpdate, Vec<u8>)>) {
        let update = payload.map(|(update, bytes)| {
            self.writer.payload(bytes);
            update
        });
        let mut room = TICK_OPERATION_BYTES;
        while let Some(operation) = self.operations.pop_front() {
            if operation.len() > room && room < TICK_OPERATION_BYTES {
                self.operations.push_front(operation);
                break;
            }
            room = room.saturating_sub(operation.len());
            if self.writer.append_op(operation).is_err() {
                self.outbox = Some(Outbox::new(JobPublicationKind::Fault, b"nest2d-layout-overflow".to_vec()));
                return;
            }
        }
        if self.operations.is_empty() {
            self.replacing |= std::mem::take(&mut self.owed);
        }
        let bytes = self.writer.finish().and_then(|mut tick| {
            tick.payload_update = update.or(tick.payload_update);
            tick.encode().ok()
        });
        self.outbox = Some(match bytes {
            Some(bytes) => Outbox::new(JobPublicationKind::Preview, bytes),
            None => Outbox::new(JobPublicationKind::Fault, b"nest2d-tick-encode".to_vec()),
        });
    }

    fn chunked(&mut self, payload: Vec<u8>) -> VecDeque<(ToolRunPayloadUpdate, Vec<u8>)> {
        if payload.len() <= TOOL_RUN_PAYLOAD_CHUNK_BYTES {
            return VecDeque::from([(ToolRunPayloadUpdate::Replace, payload)]);
        }
        self.publications += 1;
        let (publication, total_bytes) = (self.publications, payload.len() as u64);
        payload
            .chunks(TOOL_RUN_PAYLOAD_CHUNK_BYTES)
            .enumerate()
            .map(|(index, chunk)| {
                let offset = (index * TOOL_RUN_PAYLOAD_CHUNK_BYTES) as u64;
                let update = ToolRunPayloadUpdate::Range { publication, total_bytes, offset, chunk_bytes: TOOL_RUN_PAYLOAD_CHUNK_BYTES as u32, final_chunk: offset + chunk.len() as u64 == total_bytes };
                (update, chunk.to_vec())
            })
            .collect()
    }

    fn publish(&mut self) {
        let view = self.view();
        if self.restate || view.best != self.published {
            self.writer.retract_to(0);
            self.operations.clear();
            if view.best != self.session.base().placements {
                let Ok(operations) = layout_ops(&view.best) else {
                    self.outbox = Some(Outbox::new(JobPublicationKind::Fault, b"nest2d-layout-encode".to_vec()));
                    return;
                };
                self.operations = operations.into();
            }
            self.restating |= self.operations.iter().map(Vec::len).sum::<usize>() > TICK_OPERATION_BYTES;
            self.owed |= self.restating;
            self.published.clone_from(&view.best);
        }
        self.writer.progress(self.progress(&view));
        let payload = semio_framework_pack_json::to_json_string(&view).into_bytes();
        self.chunks = self.chunked(payload);
        let first = self.chunks.pop_front();
        self.owed |= std::mem::take(&mut self.restate);
        self.replacing = false;
        self.lend(first);
    }

    fn run(&mut self, cx: &mut StepContext<'_>) {
        if !self.session.has_input() && !(self.chunks.is_empty() && self.operations.is_empty()) {
            let chunk = self.chunks.pop_front();
            return self.lend(chunk);
        }
        let mut quanta = 0;
        let changed = self.session.step(&mut || {
            quanta += 1;
            cx.consume_fuel(1);
            quanta >= QUANTA_PER_TICK || cx.fuel_exhausted() || cx.deadline_exceeded()
        });
        if std::mem::take(&mut self.announce) || changed || self.restate {
            self.publish();
        } else if self.session.is_exhausted() {
            self.port.wait();
        }
    }

    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.outbox.as_ref().is_some_and(|outbox| outbox.spent()) {
            Outbox::close(&mut self.outbox, cx)?;
            return Ok(None);
        }
        if self.closing || cx.is_cancelled() {
            return Ok(JobOutcomeBorrow::admit_cancelled(cx)?);
        }
        if self.outbox.is_none() {
            self.run(cx);
        }
        let Some(outbox) = self.outbox.as_mut() else { return Ok(None) };
        let lent = outbox.poll(cx)?;
        if lent.is_some() && std::mem::take(&mut self.replacing) {
            self.restating = self.restate;
        }
        Ok(lent)
    }
}

impl<C: Send + Sync + 'static> ToolRunRetargetableJob<C, Nest2dSnapshot, Nest2dMutation> for Nest2dNestRunJob {
    fn rebind(&mut self, identity: ToolRunIdentity, base: Arc<Nest2dSnapshot>) {
        self.writer.rebind(identity);
        self.session.rebind(base);
        self.chunks.clear();
        self.operations.clear();
        self.owed = false;
        if let Some(outbox) = self.outbox.as_mut().filter(|outbox| !outbox.delivered()) {
            outbox.abandon();
        }
        self.restate = true;
        self.restating = true;
        self.replacing = false;
    }

    fn hold(&mut self, held: &[&Nest2dMutation]) {
        self.session.hold(drag_rows(held));
        self.restate = true;
        self.restating = true;
    }

    fn restating(&self) -> bool {
        self.restating
    }

    fn reconfigure(&mut self, identity: ToolRunIdentity, _config: Arc<C>) -> bool {
        self.writer.rebind(identity);
        true
    }
}

/// 🪜️ The protocol half every nest job shares: a staged publication closes turn by turn.
macro_rules! outbox_protocol {
    () => {
        fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, semio_framework_value::ValueError> {
            match descriptor.kind() {
                JobOutcomeKind::Yield => descriptor.yielded(),
                JobOutcomeKind::Cancelled => descriptor.cancelled(),
                JobOutcomeKind::Complete => descriptor.complete(None, None),
                _ => self.outbox.as_ref().ok_or_else(Outbox::absent)?.borrow_outcome(descriptor),
            }
        }

        fn begin_close(&mut self) {
            self.closing = true;
        }

        fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
            semio_framework_job::close_original_nested_step(cx, |cx, grant| {
                self.closing = true;
                if self.terminal_is_empty() {
                    return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() });
                }
                let demand = Outbox::demands(&self.outbox)?;
                if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth.max(1) {
                    return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress::default() });
                }
                if self.outbox.is_some() {
                    return Ok(match Outbox::close(&mut self.outbox, cx)? {
                        InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
                        step => step,
                    });
                }
                self.closed = true;
                Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() })
            })
        }

        fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
            Ok(Outbox::demands(&self.outbox)?.copy_bytes)
        }

        fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> {
            Ok(Outbox::demands(&self.outbox)?.capacity_bytes)
        }

        fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
            Ok(Outbox::demands(&self.outbox)?.release_bytes)
        }

        fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
            Ok(Outbox::demands(&self.outbox)?.depth.max(usize::from(!self.closed)))
        }

        fn terminal_is_empty(&self) -> bool {
            self.closed && self.outbox.is_none()
        }
    };
}

impl InteractiveJob for Nest2dNestRunJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        semio_framework_job::InteractiveJobStep::from_callback(self.step_value(cx))
    }

    outbox_protocol!();
}

/// 🔍️ The check before accepting: when the committed document moved against the published rows, they are
/// retracted with one conflict step.
pub struct Nest2dNestRevalidateJob {
    writer: ToolRunTickWriter,
    head: Arc<Nest2dSnapshot>,
    rows: Vec<Nest2dPlacement>,
    outbox: Option<Box<Outbox>>,
    checked: bool,
    closing: bool,
    closed: bool,
}

impl Nest2dNestRevalidateJob {
    pub fn new(identity: ToolRunIdentity, head: Arc<Nest2dSnapshot>, provisional: &[Nest2dMutation]) -> Self {
        Self {
            writer: ToolRunTickWriter::with_provisional_base(identity, u32::try_from(provisional.len()).unwrap_or(u32::MAX)),
            head,
            rows: warm_rows(provisional),
            outbox: None,
            checked: provisional.is_empty(),
            closing: false,
            closed: false,
        }
    }

    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.outbox.as_ref().is_some_and(|outbox| outbox.spent()) {
            Outbox::close(&mut self.outbox, cx)?;
            return Ok(None);
        }
        if self.closing || cx.is_cancelled() {
            return Ok(JobOutcomeBorrow::admit_cancelled(cx)?);
        }
        if self.outbox.is_none() {
            if self.checked {
                return Ok(JobOutcomeBorrow::admit_complete(cx, None, None)?);
            }
            self.checked = true;
            cx.consume_fuel(1);
            if contradicts(&self.head, &self.rows) {
                self.writer.retract_to(0);
                let _ = self.writer.step(ToolRunStepKind::Danger, 0, TOOL_RUN_REASON_CONFLICT, None, &[]);
                self.outbox = self.writer.finish().and_then(|tick| tick.encode().ok()).map(|bytes| Outbox::new(JobPublicationKind::Preview, bytes));
            }
        }
        match self.outbox.as_mut() {
            Some(outbox) => outbox.poll(cx),
            None => Ok(None),
        }
    }
}

impl InteractiveJob for Nest2dNestRevalidateJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        semio_framework_job::InteractiveJobStep::from_callback(self.step_value(cx))
    }

    outbox_protocol!();
}
