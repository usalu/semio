//! 🏃️ The nest run job and its revalidation job: thin adapters from the framework's job protocol to
//! [`Nest3dNestSession`](super::session::Nest3dNestSession). The run is resident, never restarted by an edit
//! and never complete; once nothing is left to compute it waits for the next edit.

#[path = "📤️outbox/🦀️.rs"]
mod outbox;

use crate::problem::children::CapturedLinkedMeshes;
use super::session::{contradicts_with_captured_meshes, drag_rows, Nest3dNestSession};
use super::view::{Nest3dRunView, Nest3dViewCache};
use super::{REASON_LAYOUT_TOO_LARGE, REASON_TOO_MANY_INSTANCES};
use outbox::Outbox;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalTurnFailure, RetainedCloneProgress, StepContext};
use semio_framework_job_publication::JobPublicationKind;
use semio_framework_tool_run::payload_stream::{ToolRunPayloadUpdate, TOOL_RUN_PAYLOAD_CHUNK_BYTES};
use semio_framework_tool_run::{ToolRunCounter, ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepArg, ToolRunStepKind, ToolRunStepRing, ToolRunTickWriter, TOOL_RUN_REASON_CONFLICT, TOOL_RUN_TICK_BYTES_MAX};
use semio_plugin::{ToolRunJobPort, ToolRunRetargetableJob};
use semio_s_artifact_nest_3d_mut_any::schema::mutations::{move_placements::MovePlacements, set_placements::SetPlacements, Nest3dMutation};
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{merge_target_axes, overlay_target_axes, ContainerShape3d, Nest3dSnapshot, Placement3d};
use semio_s_plugin_nest_spatial::NestPhase;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

/// ⚖️ Engine work units one preview covers at most.
pub const UNITS_PER_TICK: u32 = 8;
const SETUP_UNITS_PER_TICK: u32 = 256;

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

pub(super) fn held_target_shapes(held: &[&Nest3dMutation]) -> BTreeMap<String, Vec<Nest3dMutation>> {
    let mut edits = BTreeMap::<String, Vec<Nest3dMutation>>::new();
    for &mutation in held {
        let id = match mutation {
            Nest3dMutation::ResizeContainer(change) => &change.id,
            Nest3dMutation::ScaleMeshContainer(change) => &change.id,
            _ => continue,
        };
        edits.entry(id.clone()).or_default().push(mutation.clone());
    }
    edits
}

/// ✊️ Combines independently held axes only when each edit still names the unchanged authored target.
pub(super) fn target_preview(head: &Arc<Nest3dSnapshot>, edits: &BTreeMap<String, Vec<Nest3dMutation>>) -> Arc<Nest3dSnapshot> {
    if edits.is_empty() { return Arc::clone(head); }
    let mut preview = Arc::clone(head);
    for (index, container) in head.containers.iter().enumerate() {
        let Some(changes) = edits.get(&container.id) else { continue };
        let mut replacement = None;
        for change in changes {
            match change {
                Nest3dMutation::ResizeContainer(change) => {
                    if ContainerShape3d::merge_primitive_resize(&change.expected, &change.shape, &container.shape).is_none() { continue; }
                    let current = replacement.as_ref().unwrap_or(&container.shape);
                    if let Some(merged) = ContainerShape3d::overlay_primitive_resize(&change.expected, &change.shape, current) {
                        if container.validate_with_shape(&merged).is_ok() { replacement = Some(merged); }
                    }
                }
                Nest3dMutation::ScaleMeshContainer(change) => {
                    let Some((source, original)) = container.shape.mesh_scale_source() else { continue };
                    if source != change.expected_source_id { continue; }
                    if merge_target_axes(change.expected_scale, change.scale, original).is_none() { continue; }
                    let Some((_, current)) = replacement.as_ref().unwrap_or(&container.shape).mesh_scale_source() else { continue };
                    let merged = overlay_target_axes(change.expected_scale, change.scale, current);
                    if container.accepts_mesh_scale(&source, original, merged) {
                        replacement.get_or_insert_with(|| container.shape.clone()).scale_mesh(&source, current, merged);
                    }
                }
                _ => {}
            }
        }
        if let Some(shape) = replacement.filter(|shape| *shape != container.shape) { Arc::make_mut(&mut preview).containers[index].shape = shape; }
    }
    preview
}

fn phase_stage(phase: NestPhase) -> u16 {
    match phase {
        NestPhase::Constructing => 1,
        NestPhase::Improving => 2,
        NestPhase::Compressing | NestPhase::Done => 3,
    }
}

/// 🏃️ The resident run job.
pub struct Nest3dNestRunJob {
    writer: ToolRunTickWriter,
    port: ToolRunJobPort,
    session: Nest3dNestSession,
    head: Arc<Nest3dSnapshot>,
    held_targets: BTreeMap<String, Vec<Nest3dMutation>>,
    target_rebind: bool,
    preparing_preview_sent: bool,
    cache: Nest3dViewCache,
    outbox: Option<Box<Outbox>>,
    chunks: VecDeque<(ToolRunPayloadUpdate, Vec<u8>)>,
    ops: VecDeque<Vec<u8>>,
    published: Vec<Placement3d>,
    restate: bool,
    restating: bool,
    announce: bool,
    publications: u64,
    pending_fault: Option<&'static [u8]>,
    reported_mesh_refusal: Option<(u16, u64)>,
    closing: bool,
    closed: bool,
}

impl Nest3dNestRunJob {
    pub fn new(identity: ToolRunIdentity, base: Arc<Nest3dSnapshot>, port: ToolRunJobPort, provisional: &[Nest3dMutation]) -> Self {
        Self::with_children(identity, base, port, provisional, None)
    }

    pub(super) fn with_children(identity: ToolRunIdentity, base: Arc<Nest3dSnapshot>, port: ToolRunJobPort, provisional: &[Nest3dMutation], children: Option<&semio_plugin::ChildContentView>) -> Self {
        let published = base.placements.clone();
        Self {
            writer: ToolRunTickWriter::with_provisional_base(identity, u32::try_from(provisional.len()).unwrap_or(u32::MAX)),
            port,
            session: Nest3dNestSession::with_children_preparing(Arc::clone(&base), &warm_rows(provisional), children),
            head: base,
            held_targets: BTreeMap::new(),
            target_rebind: false,
            preparing_preview_sent: false,
            cache: Nest3dViewCache::default(),
            outbox: None,
            chunks: VecDeque::new(),
            ops: VecDeque::new(),
            published,
            restate: !provisional.is_empty(),
            restating: !provisional.is_empty(),
            announce: true,
            publications: 0,
            pending_fault: None,
            reported_mesh_refusal: None,
            closing: false,
            closed: false,
        }
    }

    fn pending_source(&self) -> bool { self.target_rebind || self.session.has_pending_base() }

    fn view(&mut self) -> Nest3dRunView {
        let mut view = if self.pending_source() {
            Nest3dRunView::preparing(&self.session, &self.head)
        } else {
            self.cache.view(&self.session)
        };
        view.source_revision = Some(self.writer.identity().base_revision);
        view
    }

    fn progress(&self, view: &Nest3dRunView) -> ToolRunProgress {
        let identity = self.writer.identity();
        let displayed = view.live.len() as u64;
        let total = u64::from(view.placed) + u64::from(view.unplaced);
        let counters = [displayed, total.saturating_sub(displayed), (view.utilisation * 100.0).round() as u64, u64::from(view.used_containers), view.iterations];
        let progress = self.session.preparation_progress();
        let (completed, total) = if self.target_rebind || (self.session.has_pending_base() && !self.session.preparing_replacement()) { (0, None) } else { progress.map_or(
            (view.work_units, self.session.base().rules.work_limit),
            |(completed, total)| (completed, Some(total)),
        ) };
        ToolRunProgress {
            identity,
            sequence: 0,
            state: ToolRunState::Running,
            stage: if self.pending_source() || progress.is_some() { 0 } else { phase_stage(self.session.phase()) },
            completed,
            total,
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
    /// for one operation is retracted and reported as a fault.
    fn publish(&mut self) {
        let pending = self.pending_source();
        if pending && self.preparing_preview_sent {
            self.writer.progress(self.progress(&Nest3dRunView::default()));
            return self.lend(None);
        }
        let view = self.view();
        self.preparing_preview_sent = pending;
        if pending {
            self.writer.retract_to(0);
            self.ops.clear();
            self.restate = true;
            self.restating = true;
        } else if self.session.refusal().is_some() || self.session.preparation_progress().is_some() {
            self.writer.retract_to(0);
            self.ops.clear();
            self.published.clone_from(&self.session.base().placements);
            self.restate = false;
        } else if self.restate || view.best != self.published {
            self.writer.retract_to(0);
            self.ops.clear();
            if view.best != self.session.base().placements {
                match layout_ops(&view.best) {
                    Some(ops) => self.ops = ops.into(),
                    None => return self.refuse_large_layout(&view),
                }
            }
            self.published.clone_from(&view.best);
            self.restate = false;
        }
        if !pending && self.session.refusal() == Some("too-many-instances") {
            return self.refuse(&view, REASON_TOO_MANY_INSTANCES, b"nest3d-too-many-instances");
        }
        let refusal = self.session.mesh_refusal();
        if refusal != self.reported_mesh_refusal {
            if let Some((reason, position)) = refusal {
                let _ = self.writer.step(ToolRunStepKind::Danger, phase_stage(self.session.phase()), reason, None, &[ToolRunStepArg::Unsigned(position)]);
            }
            self.reported_mesh_refusal = refusal;
        }
        self.writer.progress(self.progress(&view));
        self.chunks = self.chunked(semio_framework_pack_json::to_json_string(&view).into_bytes());
        self.send();
    }

    fn refuse_large_layout(&mut self, view: &Nest3dRunView) {
        self.refuse(view, REASON_LAYOUT_TOO_LARGE, b"nest3d-layout-operation-too-large");
    }

    fn refuse(&mut self, view: &Nest3dRunView, reason: u16, fault: &'static [u8]) {
        self.chunks.clear();
        self.restating = true;
        self.pending_fault = Some(fault);
        if self.writer.step(ToolRunStepKind::Danger, phase_stage(self.session.phase()), reason, None, &[]).is_err() {
            self.outbox = Some(Outbox::new(JobPublicationKind::Fault, fault.to_vec()));
            return;
        }
        self.writer.progress(self.progress(view));
        self.lend(None);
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

    fn materialize_target_rebind(&mut self, should_yield: &mut dyn FnMut() -> bool) -> bool {
        if !self.target_rebind { return true; }
        if should_yield() { return false; }
        self.target_rebind = false;
        self.session.rebind(target_preview(&self.head, &self.held_targets));
        true
    }

    fn run(&mut self, cx: &mut StepContext<'_>) {
        if let Some(fault) = self.pending_fault {
            self.outbox = Some(Outbox::new(JobPublicationKind::Fault, fault.to_vec()));
            return;
        }
        if !self.restate && !self.ops.is_empty() {
            return self.send();
        }
        if self.target_rebind {
            self.materialize_target_rebind(&mut || {
                if cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled() { return true; }
                cx.consume_fuel(1);
                false
            });
            return;
        }
        if self.preparing_preview_sent || !self.session.has_input() {
            if let Some(chunk) = self.chunks.pop_front() {
                return self.lend(Some(chunk));
            }
        }
        let mut units = 0;
        let limit = if self.session.preparation_progress().is_some() { SETUP_UNITS_PER_TICK } else { UNITS_PER_TICK };
        let changed = self.session.step(&mut || {
            units += 1;
            cx.consume_fuel(1);
            units >= limit || cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled()
        });
        if cx.is_cancelled() { return; }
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
            if cx.is_cancelled() { return Ok(JobOutcomeBorrow::admit_cancelled(cx)?); }
        }
        let Some(outbox) = self.outbox.as_mut() else { return Ok(None) };
        let lent = outbox.poll(cx)?;
        if lent.is_some() && self.pending_fault.is_none() && !self.restate && self.ops.is_empty() {
            self.restating = false;
        }
        Ok(lent)
    }
}

impl<C: Send + Sync + 'static> ToolRunRetargetableJob<C, Nest3dSnapshot, Nest3dMutation> for Nest3dNestRunJob {
    fn rebind(&mut self, identity: ToolRunIdentity, base: Arc<Nest3dSnapshot>) {
        self.writer.rebind(identity);
        self.head = base;
        self.target_rebind = true;
        self.cache.clear();
        self.preparing_preview_sent = false;
        self.chunks.clear();
        self.ops.clear();
        if let Some(outbox) = self.outbox.as_mut().filter(|outbox| !outbox.delivered()) {
            outbox.abandon();
            self.reported_mesh_refusal = None;
        }
        self.pending_fault = None;
        self.restate = true;
        self.restating = true;
    }

    fn hold(&mut self, held: &[&Nest3dMutation]) {
        let targets = held_target_shapes(held);
        let targets_changed = targets != self.held_targets;
        if targets_changed {
            self.held_targets = targets;
            self.target_rebind = true;
        }
        if !self.session.hold(drag_rows(held)) && !targets_changed { return; }
        self.cache.clear();
        self.preparing_preview_sent = false;
        self.chunks.clear();
        self.ops.clear();
        if let Some(outbox) = self.outbox.as_mut().filter(|outbox| !outbox.delivered()) {
            outbox.abandon();
            self.reported_mesh_refusal = None;
        }
        self.pending_fault = None;
        self.restate = true;
        self.restating = true;
    }

    fn restating(&self) -> bool {
        self.restating || self.pending_source() || self.session.refusal().is_some()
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

#[path = "🎯️fill.rs"]
mod fill;
pub(super) use fill::{SpatialFillRevalidateJob, SpatialFillRunJob};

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
    children: Option<CapturedLinkedMeshes>,
    rows: Vec<Placement3d>,
    outbox: Option<Box<Outbox>>,
    checked: bool,
    closing: bool,
    closed: bool,
}

impl Nest3dNestRevalidateJob {
    pub fn new(identity: ToolRunIdentity, head: Arc<Nest3dSnapshot>, provisional: &[Nest3dMutation]) -> Self {
        Self::with_children(identity, head, provisional, None)
    }

    pub(super) fn with_children(identity: ToolRunIdentity, head: Arc<Nest3dSnapshot>, provisional: &[Nest3dMutation], children: Option<&semio_plugin::ChildContentView>) -> Self {
        let children = children.map(|children| CapturedLinkedMeshes::capture(&head, children));
        Self {
            writer: ToolRunTickWriter::with_provisional_base(identity, u32::try_from(provisional.len()).unwrap_or(u32::MAX)),
            head,
            children,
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
            if contradicts_with_captured_meshes(&self.head, &self.rows, self.children.as_ref()) {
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

#[cfg(test)]
mod publication_tests {
    use super::*;
    use semio_framework_tool_run::ToolRunId;

    #[test]
    fn pending_base_keeps_the_layout_visible_and_retracts_placement_authority() {
        use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{Container3d, ContainerShape3d, Part3d, Shape3d};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("pending-publication.json")).unwrap();
        let part = fixture["partId"].as_str().unwrap();
        let target = fixture["targetId"].as_str().unwrap();
        let previous = fixture["previousRevisionByte"].as_u64().unwrap() as u8;
        let next = fixture["nextRevisionByte"].as_u64().unwrap() as u8;
        let pinned = Placement3d { part_id: part.into(), container_id: target.into(), pinned: true, ..Default::default() };
        let grabbed = Placement3d { copy: fixture["heldCopy"].as_u64().unwrap() as u32, pinned: false, pose: semio_s_artifact_nest_3d_mut_any::schema::snapshot::Pose3d { x: fixture["heldX"].as_f64().unwrap(), ..Default::default() }, ..pinned.clone() };
        let document = Nest3dSnapshot { parts: vec![Part3d { id: part.into(), quantity: grabbed.copy + 1, shape: Shape3d::Box { width: 10., depth: 10., height: 10. }, ..Default::default() }], containers: vec![Container3d { id: target.into(), quantity: 1, shape: ContainerShape3d::Box { width: 100., depth: 100., height: 100. }, ..Default::default() }], placements: vec![pinned.clone()], waiting_reservations: vec![grabbed.placement_key()], ..Default::default() };
        let prior = Nest3dMutation::SetPlacements(SetPlacements { placements: vec![pinned.clone()] });
        let identity = |revision| ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [revision; 32]);
        let mut job = Nest3dNestRunJob::new(identity(previous), Arc::new(document.clone()), ToolRunJobPort::default(), &[prior]);
        while job.session.preparation_progress().is_some() { job.session.step(&mut || true); }
        assert!(!job.view().best.is_empty());
        let next_head = Arc::new(document);
        assert!(Arc::ptr_eq(&target_preview(&next_head, &BTreeMap::new()), &next_head));
        <Nest3dNestRunJob as ToolRunRetargetableJob<(), Nest3dSnapshot, Nest3dMutation>>::rebind(&mut job, identity(next), Arc::clone(&next_head));
        let view = job.view();
        assert_eq!(view.source_revision, Some([next; 32]));
        assert_eq!(view.phase, fixture["expectedPhase"].as_str().unwrap());
        assert!(view.live.is_empty() && view.best.is_empty());
        assert_eq!(view.display_preview(), Some(std::slice::from_ref(&pinned)));
        assert!(view.placement_preview().is_none());
        let progress = job.progress(&view);
        assert_eq!((progress.stage, progress.completed, progress.total), (0, 0, None));
        job.publish();
        assert_eq!(job.writer.provisional_len(), 0);
        assert!(job.ops.is_empty() && job.restate && job.restating);
        let prepared = semio_framework_tool_run::ToolRunTick::decode(job.outbox.as_ref().unwrap().test_bytes()).unwrap();
        let payload = std::str::from_utf8(prepared.payload.as_ref().unwrap()).unwrap();
        let published: Nest3dRunView = semio_framework_pack_json::from_json_str(payload, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(published.display_preview(), Some(std::slice::from_ref(&pinned)));
        assert!(published.placement_preview().is_none());
        job.publish();
        let progress = semio_framework_tool_run::ToolRunTick::decode(job.outbox.as_ref().unwrap().test_bytes()).unwrap();
        assert!(progress.progress.is_some() && progress.payload.is_none() && progress.payload_update.is_none());
        assert!(!job.materialize_target_rebind(&mut || true));
        assert!(job.target_rebind);
        assert!(!job.session.has_pending_base());
        assert!(job.materialize_target_rebind(&mut || false));
        assert!(!job.target_rebind);
        assert!(job.pending_source());
        assert!(job.view().live.is_empty() && job.view().best.is_empty());
        let hold = Nest3dMutation::MovePlacements(MovePlacements { placements: vec![grabbed.clone()] });
        <Nest3dNestRunJob as ToolRunRetargetableJob<(), Nest3dSnapshot, Nest3dMutation>>::hold(&mut job, &[&hold]);
        let held = job.view();
        assert_eq!(held.display_preview(), Some([pinned.clone(), grabbed].as_slice()));
        assert!(held.placement_preview().is_none());
        <Nest3dNestRunJob as ToolRunRetargetableJob<(), Nest3dSnapshot, Nest3dMutation>>::hold(&mut job, &[]);
        assert_eq!(job.view().display_preview(), Some(std::slice::from_ref(&pinned)));
    }

    #[test]
    fn captured_mesh_problem_and_empty_child_view_fail_closed() {
        use crate::problem::{LinkedMeshSlot, Nest3dProblem, Nest3dProblemError};
        use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{Container3d, ContainerShape3d, Part3d, Pose3d, Shape3d};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../👁️viewer/🖼️scene/🧪️tests/🧫️fixtures/linked-mesh-report.json")).unwrap();
        let child = || semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut document = Nest3dSnapshot { parts: vec![Part3d { id: "part".into(), quantity: 1, shape: Shape3d::MeshChild { child: child() }, ..Default::default() }], containers: vec![Container3d { id: "target".into(), quantity: 1, shape: ContainerShape3d::MeshChild { child: child(), scale: [1.0; 3] }, ..Default::default() }], placements: vec![Placement3d { part_id: "part".into(), container_id: "target".into(), pose: Pose3d { x: 1.0, y: 1.0, z: 1.0, ..Default::default() }, ..Default::default() }], ..Default::default() };
        document.rules.gravity = false;
        assert!(matches!(Nest3dProblem::with_child_content(&document, &semio_plugin::ChildContentView::EMPTY), Err(Nest3dProblemError::MeshChild { .. })));
        let session = Nest3dNestSession::with_children(Arc::new(document.clone()), &[], Some(&semio_plugin::ChildContentView::EMPTY));
        assert_eq!(session.refusal(), Some("mesh-child"));
        assert!(session.is_exhausted());
        assert!(contradicts_with_captured_meshes(&document, &document.placements, Some(&CapturedLinkedMeshes::default())));
        let positions: Vec<f64> = serde_json::from_value(fixture["positions"].clone()).unwrap();
        let indices: Vec<u32> = serde_json::from_value(fixture["indices"].clone()).unwrap();
        let scaled: Vec<_> = positions.iter().map(|x| x * 10.0).collect();
        let problem = Nest3dProblem::with_linked_meshes(&document, |slot, _| Some((match slot { LinkedMeshSlot::Part => positions.as_slice(), LinkedMeshSlot::Container => scaled.as_slice() }, indices.as_slice()))).unwrap();
        assert!(problem.verify(&document.placements).is_empty());
        document.placements[0].pose.x = 20.0;
        assert!(!problem.verify(&document.placements).is_empty());
    }

    #[test]
    fn mesh_refusals_identify_the_affected_list_entry() {
        use crate::problem::Nest3dProblemError;
        use semio_s_artifact_nest_3d_mut_any::schema::snapshot::MeshChildGeometryError;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("mesh-refusal.json")).unwrap();
        let mut document = Nest3dSnapshot::default();
        document.containers = vec![semio_s_artifact_nest_3d_mut_any::schema::snapshot::Container3d { id: "bin".into(), ..Default::default() }];
        document.parts = ["cube", "slab"].into_iter().map(|id| semio_s_artifact_nest_3d_mut_any::schema::snapshot::Part3d { id: id.into(), ..Default::default() }).collect();
        for case in fixture["cases"].as_array().unwrap() {
            let error = Nest3dProblemError::MeshChild { id: case["id"].as_str().unwrap().into(), container: case["container"].as_bool().unwrap(), cause: MeshChildGeometryError::Absent };
            let (code, position) = super::super::session::mesh_refusal(&document, &error).unwrap();
            assert_eq!(super::super::run_definition(&[]).reason(code).unwrap().id, case["reason"].as_str().unwrap());
            assert_eq!(position, case["position"].as_u64().unwrap());
        }
    }

    #[test]
    fn spatial_layout_respects_neutral_bounds_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("spatial-publication-bounds.json")).unwrap();
        assert_eq!(fixture["limit"].as_u64().unwrap() as usize, LAYOUT_OP_BYTES);
        for case in fixture["cases"].as_array().unwrap() {
            let rows = case["sizes"].as_array().unwrap().iter().enumerate().map(|(copy, size)| Placement3d { part_id: "x".repeat(size.as_u64().unwrap() as usize), copy: copy as u32, ..Default::default() }).collect::<Vec<_>>();
            let operations = layout_ops(&rows);
            assert_eq!(operations.is_some(), case["published"].as_bool().unwrap());
            assert!(operations.is_none_or(|ops| ops.iter().all(|op| op.len() <= LAYOUT_OP_BYTES)));
        }
    }

    #[test]
    fn oversized_layout_retracts_prior_operations_and_refuses_acceptance() {
        let prior = Nest3dMutation::SetPlacements(SetPlacements { placements: vec![Placement3d::default()] });
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [0; 32]);
        let mut job = Nest3dNestRunJob::new(identity, Arc::new(Nest3dSnapshot::default()), ToolRunJobPort::default(), &[prior]);
        let oversized = Placement3d { part_id: "x".repeat(LAYOUT_OP_BYTES), ..Default::default() };
        assert!(layout_ops(&[Placement3d::default(), oversized]).is_none());
        job.chunks.push_back((ToolRunPayloadUpdate::Replace, vec![1]));
        job.writer.retract_to(0);
        let view = job.cache.view(&job.session);
        job.refuse_large_layout(&view);
        assert_eq!(job.writer.provisional_len(), 0);
        assert!(job.pending_fault.is_some());
        assert!(job.outbox.is_some() && job.chunks.is_empty());
        assert!(<Nest3dNestRunJob as ToolRunRetargetableJob<(), Nest3dSnapshot, Nest3dMutation>>::restating(&job));
        assert_eq!(super::super::run_definition(&[]).reason(REASON_LAYOUT_TOO_LARGE).unwrap().id, "layout-operation-too-large");
        <Nest3dNestRunJob as ToolRunRetargetableJob<(), Nest3dSnapshot, Nest3dMutation>>::hold(&mut job, &[]);
        assert!(job.pending_fault.is_none());
    }
    #[test]
    fn instance_limit_refusal_publishes_danger_then_fault() {
        use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{Container3d, ContainerShape3d, Part3d, Shape3d};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("instance-limit.json")).unwrap();
        assert_eq!(fixture["limit"].as_u64().unwrap(), semio_s_plugin_nest_spatial::problem::INSTANCE_LIMIT);
        let definition = super::super::run_definition(&[]);
        let reason = definition.reason(REASON_TOO_MANY_INSTANCES).unwrap();
        assert_eq!(reason.id, fixture["reason"].as_str().unwrap());
        assert_eq!(reason.verdict, semio_framework_tool_run::ToolRunVerdict::Danger);
        assert_eq!(reason.template, semio_ui_locale::LocalizedLabel::native(fixture["en"].as_str().unwrap(), fixture["de"].as_str().unwrap()));
        for case in fixture["cases"].as_array().unwrap() {
            let document = Nest3dSnapshot { parts: vec![Part3d { id: "part".into(), quantity: case["parts"].as_u64().unwrap() as u32, shape: Shape3d::Box { width: 1., depth: 1., height: 1. }, ..Default::default() }], containers: vec![Container3d { id: "target".into(), quantity: case["containers"].as_u64().unwrap() as u32, shape: ContainerShape3d::Box { width: 10., depth: 10., height: 10. }, ..Default::default() }], ..Default::default() };
            let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [0; 32]);
            let mut job = Nest3dNestRunJob::new(identity, Arc::new(document), ToolRunJobPort::default(), &[]);
            assert_eq!(job.session.refusal(), Some(fixture["reason"].as_str().unwrap()));
            job.publish();
            assert_eq!(job.pending_fault, Some(fixture["fault"].as_str().unwrap().as_bytes()));
            let tick = semio_framework_tool_run::ToolRunTick::decode(job.outbox.as_ref().unwrap().test_bytes()).unwrap();
            assert!(tick.steps.iter().any(|step| step.kind == ToolRunStepKind::Danger && step.reason == REASON_TOO_MANY_INSTANCES));
            assert!(job.chunks.is_empty());
            assert_eq!(job.writer.provisional_len(), 0);
        }
    }

}
