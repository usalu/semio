//! 🏃️ The nest run job and its revalidation job: thin adapters from the framework's job protocol to
//! [`Nest3dNestSession`](super::session::Nest3dNestSession). The run is resident, never restarted by an edit
//! and never complete; once nothing is left to compute it waits for the next edit.

#[path = "📤️outbox/🦀️.rs"]
mod outbox;

use super::session::{contradicts, drag_rows, Nest3dNestSession};
use super::view::{Nest3dRunView, Nest3dViewCache};
use outbox::Outbox;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalTurnFailure, RetainedCloneProgress, StepContext};
use semio_framework_job_publication::JobPublicationKind;
use semio_framework_tool_run::payload_stream::{ToolRunPayloadUpdate, TOOL_RUN_PAYLOAD_CHUNK_BYTES};
use semio_framework_tool_run::{ToolRunCounter, ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepKind, ToolRunStepRing, ToolRunTickWriter, TOOL_RUN_REASON_CONFLICT, TOOL_RUN_TICK_BYTES_MAX};
use semio_plugin::{ToolRunJobPort, ToolRunRetargetableJob};
use semio_s_artifact_nest_3d_mut_any::schema::mutations::{move_placements::MovePlacements, set_placements::SetPlacements, Nest3dMutation};
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{Nest3dSnapshot, Placement3d};
use semio_s_plugin_nest_spatial::NestPhase;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

/// ⚖️ Engine work units one preview covers at most.
pub const UNITS_PER_TICK: u32 = 8;

/// 📏️ Largest encoded layout operation: a composed document's provisional fold takes no larger one.
pub const LAYOUT_OP_BYTES: usize = 4_096;

/// 📨️ Encoded layout operations one tick carries; the rest of a tick is left to the preview payload.
pub const LAYOUT_TICK_BYTES: usize = 131_072;

const TICK_HEADROOM: usize = 4_096;

/// 🧅️ A whole layout as operations of at most [`LAYOUT_OP_BYTES`] each: one `set-placements` with the first
/// rows, then `move-placements` with the rest. `None` when a single row exceeds the limit.
pub fn layout_ops(rows: &[Placement3d]) -> Option<Vec<Vec<u8>>> {
    let mut ops = Vec::new();
    let mut pending = vec![rows];
    while let Some(piece) = pending.pop() {
        let placements = piece.to_vec();
        let op = if ops.is_empty() { Nest3dMutation::SetPlacements(SetPlacements { placements }) } else { Nest3dMutation::MovePlacements(MovePlacements { placements }) };
        let bytes = semio_os_kernel::OpBinary::encode_op(&op).ok()?;
        if bytes.len() <= LAYOUT_OP_BYTES {
            ops.push(bytes);
        } else if piece.len() > 1 {
            let (head, tail) = piece.split_at(piece.len() / 2);
            pending.extend([tail, head]);
        } else {
            return None;
        }
    }
    Some(ops)
}

/// 🧾️ The rows the run last published, replayed from the provisional ops it was rebuilt with.
pub fn warm_rows(provisional: &[Nest3dMutation]) -> Vec<Placement3d> {
    let mut rows = BTreeMap::new();
    for mutation in provisional {
        let placements = match mutation {
            Nest3dMutation::SetPlacements(set) => {
                rows.clear();
                &set.placements
            }
            Nest3dMutation::MovePlacements(moved) => &moved.placements,
            _ => continue,
        };
        rows.extend(placements.iter().map(|row| ((row.part_id.clone(), row.copy), row.clone())));
    }
    rows.into_values().collect()
}

fn phase_stage(phase: NestPhase) -> u16 {
    match phase {
        NestPhase::Constructing => 0,
        NestPhase::Improving => 1,
        NestPhase::Compressing | NestPhase::Done => 2,
    }
}

/// 🏃️ The resident run job.
pub struct Nest3dNestRunJob {
    writer: ToolRunTickWriter,
    port: ToolRunJobPort,
    session: Nest3dNestSession,
    cache: Nest3dViewCache,
    outbox: Option<Box<Outbox>>,
    chunks: VecDeque<(ToolRunPayloadUpdate, Vec<u8>)>,
    ops: VecDeque<Vec<u8>>,
    published: Vec<Placement3d>,
    restate: bool,
    restating: bool,
    announce: bool,
    publications: u64,
    closing: bool,
    closed: bool,
}

impl Nest3dNestRunJob {
    pub fn new(identity: ToolRunIdentity, base: Arc<Nest3dSnapshot>, port: ToolRunJobPort, provisional: &[Nest3dMutation]) -> Self {
        let published = base.placements.clone();
        Self {
            writer: ToolRunTickWriter::with_provisional_base(identity, u32::try_from(provisional.len()).unwrap_or(u32::MAX)),
            port,
            session: Nest3dNestSession::new(base, &warm_rows(provisional)),
            cache: Nest3dViewCache::default(),
            outbox: None,
            chunks: VecDeque::new(),
            ops: VecDeque::new(),
            published,
            restate: !provisional.is_empty(),
            restating: !provisional.is_empty(),
            announce: true,
            publications: 0,
            closing: false,
            closed: false,
        }
    }

    fn progress(&self, view: &Nest3dRunView) -> ToolRunProgress {
        let identity = self.writer.identity();
        let counters = [u64::from(view.placed), u64::from(view.unplaced), (view.utilisation * 100.0).round() as u64, u64::from(view.used_containers), view.iterations];
        ToolRunProgress {
            identity,
            sequence: 0,
            state: ToolRunState::Running,
            stage: phase_stage(self.session.phase()),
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
        let bytes = self.writer.finish().and_then(|mut tick| {
            tick.payload_update = update.or(tick.payload_update);
            tick.encode().ok()
        });
        self.outbox = Some(match bytes {
            Some(bytes) => Outbox::new(JobPublicationKind::Preview, bytes),
            None => Outbox::new(JobPublicationKind::Fault, b"nest3d-tick-encode".to_vec()),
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

    /// 📤️ States the best layout as provisional operations and streams the preview. A layout with a row too large
    /// for one operation is not published and the preview names it.
    fn publish(&mut self) {
        let mut view = self.cache.view(&self.session);
        if self.restate || view.best != self.published {
            self.writer.retract_to(0);
            self.ops.clear();
            if view.best != self.session.base().placements {
                match layout_ops(&view.best) {
                    Some(ops) => self.ops = ops.into(),
                    None => view.refusal = Some("layout-too-large".into()),
                }
            }
            self.published.clone_from(&view.best);
            self.restate = false;
        }
        self.writer.progress(self.progress(&view));
        self.chunks = self.chunked(semio_framework_pack_json::to_json_string(&view).into_bytes());
        self.send();
    }

    /// 📨️ Lends one tick: the next pending operations and, when it fits beside them, the next payload chunk. While
    /// operations stay behind, the run is restating, so a partial layout is never accepted.
    fn send(&mut self) {
        let mut operation_bytes = 0;
        while let Some(op) = self.ops.pop_front_if(|op| operation_bytes + op.len() <= LAYOUT_TICK_BYTES) {
            operation_bytes += op.len();
            if self.writer.append_op(op).is_err() {
                self.outbox = Some(Outbox::new(JobPublicationKind::Fault, b"nest3d-layout-operations".to_vec()));
                return;
            }
        }
        self.restating |= !self.ops.is_empty();
        let first = match self.chunks.front() {
            Some((_, chunk)) if operation_bytes + chunk.len() + TICK_HEADROOM > TOOL_RUN_TICK_BYTES_MAX => None,
            _ => self.chunks.pop_front(),
        };
        self.lend(first);
    }

    fn run(&mut self, cx: &mut StepContext<'_>) {
        if !self.restate && !self.ops.is_empty() {
            return self.send();
        }
        if !self.session.has_input() {
            if let Some(chunk) = self.chunks.pop_front() {
                return self.lend(Some(chunk));
            }
        }
        let mut units = 0;
        let changed = self.session.step(&mut || {
            units += 1;
            cx.consume_fuel(1);
            units >= UNITS_PER_TICK || cx.fuel_exhausted() || cx.deadline_exceeded()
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
        if lent.is_some() && !self.restate && self.ops.is_empty() {
            self.restating = false;
        }
        Ok(lent)
    }
}

impl<C: Send + Sync + 'static> ToolRunRetargetableJob<C, Nest3dSnapshot, Nest3dMutation> for Nest3dNestRunJob {
    fn rebind(&mut self, identity: ToolRunIdentity, base: Arc<Nest3dSnapshot>) {
        self.writer.rebind(identity);
        self.session.rebind(base);
        self.cache.clear();
        self.chunks.clear();
        self.ops.clear();
        if let Some(outbox) = self.outbox.as_mut().filter(|outbox| !outbox.delivered()) {
            outbox.abandon();
        }
        self.restate = true;
        self.restating = true;
    }

    fn hold(&mut self, held: &[&Nest3dMutation]) {
        self.session.hold(drag_rows(held));
        self.cache.clear();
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

/// 🪜️ The protocol half both nest jobs share: a staged publication closes turn by turn.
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

impl InteractiveJob for Nest3dNestRunJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        semio_framework_job::InteractiveJobStep::from_callback(self.step_value(cx))
    }

    outbox_protocol!();
}

/// 🔍️ The check before accepting: when the committed document moved against the published rows, they are
/// retracted with one conflict step.
pub struct Nest3dNestRevalidateJob {
    writer: ToolRunTickWriter,
    head: Arc<Nest3dSnapshot>,
    rows: Vec<Placement3d>,
    outbox: Option<Box<Outbox>>,
    checked: bool,
    closing: bool,
    closed: bool,
}

impl Nest3dNestRevalidateJob {
    pub fn new(identity: ToolRunIdentity, head: Arc<Nest3dSnapshot>, provisional: &[Nest3dMutation]) -> Self {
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

impl InteractiveJob for Nest3dNestRevalidateJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        semio_framework_job::InteractiveJobStep::from_callback(self.step_value(cx))
    }

    outbox_protocol!();
}
