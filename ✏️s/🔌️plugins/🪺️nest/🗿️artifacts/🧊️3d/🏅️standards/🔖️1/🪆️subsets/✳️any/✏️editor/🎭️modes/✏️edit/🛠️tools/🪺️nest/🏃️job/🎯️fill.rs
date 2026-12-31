//! 🎯️ The progressive, automatically committed spatial fill run.
use super::*;
use crate::fill::{copy_state_batch_with_source, SpatialFillWork};
use crate::problem::Nest3dProblem;
use semio_os_kernel::OpBinary;
use semio_s_artifact_nest_3d_mut_any::schema::mutations::change_copy_states::CopyState3d;
use std::collections::BTreeSet;

fn operations(head: &Nest3dSnapshot, edits: Vec<Nest3dMutation>) -> Result<VecDeque<Vec<u8>>, ()> {
    let batch = match edits.as_slice() { [] => return Ok(VecDeque::new()), [Nest3dMutation::ChangeCopyStates(batch)] => batch, _ => return Err(()) };
    let mut at = 0;
    let mut operations = VecDeque::new();
    while at < batch.changes.len() {
        let mut count = (batch.changes.len() - at).min(32);
        let mut accepted = None;
        while count > 0 {
            let source = if at == 0 { batch.packing_source.clone() } else { None };
            let mutation = copy_state_batch_with_source(head, batch.changes[at..at + count].to_vec(), source);
            let bytes = mutation.encode_op().map_err(|_| ())?;
            if bytes.len() <= LAYOUT_OP_BYTES { accepted = Some(bytes); break; }
            count /= 2;
        }
        operations.push_back(accepted.ok_or(())?);
        at += count;
    }
    Ok(operations)
}

fn conflicts(head: &Nest3dSnapshot, children: Option<&CapturedLinkedMeshes>, provisional: &[Nest3dMutation]) -> bool {
    if provisional.is_empty() { return false; }
    let source = crate::schema::snapshot::packing_source(head);
    let mut keys = BTreeSet::new();
    let mut rows = head.placements.clone();
    for (index, operation) in provisional.iter().enumerate() {
        let Nest3dMutation::ChangeCopyStates(batch) = operation else { return true; };
        if batch.packing_source.as_deref() != (index == 0).then_some(source.as_str()) || batch.changes.is_empty() { return true; }
        for change in &batch.changes {
            let CopyState3d::Placed { placement } = &change.replacement else { return true; };
            if change.expected != CopyState3d::Waiting || placement.pinned || placement.placement_key() != change.key || !keys.insert(change.key.clone()) { return true; }
            rows.push(placement.clone());
        }
        if !matches!(protocol::ColdMutation::diff(operation, head).admit(), protocol::MutationAdmission::Admitted(_)) { return true; }
    }
    let problem = match children { Some(children) => Nest3dProblem::with_captured_meshes(head, children), None => Nest3dProblem::new(head) };
    problem.map_or(true, |problem| problem.verify(&rows).iter().any(|violation| violation.instances.is_empty() || violation.instances.iter().any(|key| keys.contains(key))))
}

/// 🏃️ One resumable fill, restarted when its source document changes.
pub(crate) struct SpatialFillRunJob {
    writer: ToolRunTickWriter,
    port: ToolRunJobPort,
    head: Arc<Nest3dSnapshot>,
    children: Option<CapturedLinkedMeshes>,
    work: Option<SpatialFillWork>,
    outbox: Option<Box<Outbox>>,
    operations: VecDeque<Vec<u8>>,
    preview: VecDeque<(ToolRunPayloadUpdate, Vec<u8>)>,
    publications: u64,
    preview_at: usize,
    turns: u64,
    initial_waiting: usize,
    waiting: usize,
    started: bool,
    completed: bool,
    retract: bool,
    held: bool,
    closing: bool,
    closed: bool,
}

impl SpatialFillRunJob {
    pub(crate) fn new(identity: ToolRunIdentity, head: Arc<Nest3dSnapshot>, port: ToolRunJobPort, provisional: &[Nest3dMutation], children: Option<&semio_plugin::ChildContentView>) -> Self {
        let children = children.map(|children| CapturedLinkedMeshes::capture(&head, children));
        Self { writer: ToolRunTickWriter::with_provisional_base(identity, u32::try_from(provisional.len()).unwrap_or(u32::MAX)), port, head, children, work: None, outbox: None, operations: VecDeque::new(), preview: VecDeque::new(), publications: 0, preview_at: 0, turns: 0, initial_waiting: 0, waiting: 0, started: false, completed: false, retract: !provisional.is_empty(), held: false, closing: false, closed: false }
    }

    fn preview(&mut self) {
        let Some(work) = &self.work else { return; };
        let added = self.initial_waiting.saturating_sub(self.waiting);
        if added < self.preview_at && !self.completed { return; }
        self.preview_at = added.saturating_add(added.clamp(8, 1024));
        let mut rows = self.head.placements.clone(); rows.extend(work.additions());
        let used = rows.iter().map(|row| (row.container_id.as_str(), row.container_copy)).collect::<BTreeSet<_>>().len() as u32;
        let view = Nest3dRunView { source_revision: Some(self.writer.identity().base_revision), phase: if work.preparing() { "preparing" } else if self.completed { "done" } else { "constructing" }.into(), placed: rows.len() as u32, unplaced: self.waiting as u32, used_containers: used, live: rows.clone(), best: rows, iterations: self.turns, work_units: self.turns, ..Default::default() };
        let payload = semio_framework_pack_json::to_json_string(&view).into_bytes();
        if payload.len() <= TOOL_RUN_PAYLOAD_CHUNK_BYTES { self.preview = VecDeque::from([(ToolRunPayloadUpdate::Replace, payload)]); return; }
        self.publications += 1;
        let (publication, total_bytes) = (self.publications, payload.len() as u64);
        self.preview = payload.chunks(TOOL_RUN_PAYLOAD_CHUNK_BYTES).enumerate().map(|(index, chunk)| {
            let offset = (index * TOOL_RUN_PAYLOAD_CHUNK_BYTES) as u64;
            (ToolRunPayloadUpdate::Range { publication, total_bytes, offset, chunk_bytes: TOOL_RUN_PAYLOAD_CHUNK_BYTES as u32, final_chunk: offset + chunk.len() as u64 == total_bytes }, chunk.to_vec())
        }).collect();
    }

    fn send(&mut self) {
        if std::mem::take(&mut self.retract) { self.writer.retract_to(0); }
        let mut bytes = 0;
        while let Some(op) = self.operations.pop_front_if(|op| bytes + op.len() <= LAYOUT_TICK_BYTES) {
            bytes += op.len();
            if self.writer.append_op(op).is_err() { self.outbox = Some(Outbox::new(JobPublicationKind::Fault, b"nest3d-fill-operation".to_vec())); return; }
        }
        let update = match self.preview.front() {
            Some((_, chunk)) if bytes + chunk.len() + TICK_HEADROOM > TOOL_RUN_TICK_BYTES_MAX => None,
            _ => self.preview.pop_front().map(|(update, bytes)| { self.writer.payload(bytes); update }),
        };
        let progress = self.work.as_ref().and_then(SpatialFillWork::preparation_progress);
        let (completed, total) = progress.map_or((self.turns, None), |(done, total)| (done, Some(total)));
        self.writer.progress(ToolRunProgress { identity: self.writer.identity(), sequence: 0, state: ToolRunState::Running, stage: if progress.is_some() { 0 } else { 1 }, completed, total, units_per_second: 0.0, conflicts: 0, counters: [(0, (self.head.placements.len() + self.initial_waiting.saturating_sub(self.waiting)) as u64), (1, self.waiting as u64)].into_iter().map(|(counter, value)| ToolRunCounter { counter, value }).collect(), steps: ToolRunStepRing::new() });
        self.outbox = Some(match self.writer.finish().and_then(|mut tick| { tick.payload_update = update.or(tick.payload_update); tick.encode().ok() }) {
            Some(bytes) => Outbox::new(JobPublicationKind::Preview, bytes), None => Outbox::new(JobPublicationKind::Fault, b"nest3d-fill-tick".to_vec()),
        });
    }

    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.outbox.as_ref().is_some_and(|outbox| outbox.spent()) { Outbox::close(&mut self.outbox, cx)?; return Ok(None); }
        if self.closing || cx.is_cancelled() { return Ok(JobOutcomeBorrow::admit_cancelled(cx)?); }
        if self.outbox.is_none() {
            if self.held { self.port.wait(); return Ok(None); }
            if self.completed && self.operations.is_empty() && self.preview.is_empty() && !self.retract { return Ok(JobOutcomeBorrow::admit_complete(cx, None, None)?); }
            if !self.started {
                let compile = || match &self.children { Some(children) => Nest3dProblem::with_captured_meshes(&self.head, children), None => Nest3dProblem::new(&self.head) };
                match SpatialFillWork::prepare_retained(&self.head, &[], compile) {
                    Ok(work) => { self.initial_waiting = work.as_ref().map_or(0, SpatialFillWork::waiting); self.waiting = self.initial_waiting; self.work = work; }
                    Err(error) => self.outbox = Some(Outbox::new(JobPublicationKind::Fault, error.into_bytes())),
                }
                self.started = true;
            }
            if self.outbox.is_none() {
                if !self.completed && self.preview.is_empty() {
                    if let Some(work) = &mut self.work {
                        let mut units = 0;
                        let limit = if work.preparing() { SETUP_UNITS_PER_TICK } else { UNITS_PER_TICK };
                        self.completed = work.advance(&mut || { units += 1; self.turns += 1; cx.consume_fuel(1); units >= limit || cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled() });
                        self.waiting = work.waiting();
                    } else { self.completed = true; }
                    if cx.is_cancelled() { return Ok(JobOutcomeBorrow::admit_cancelled(cx)?); }
                    self.preview();
                    if self.completed {
                        let edits = self.work.take().map_or_else(Vec::new, |work| work.mutations(&self.head));
                        match operations(&self.head, edits) { Ok(ops) => self.operations = ops, Err(()) => self.outbox = Some(Outbox::new(JobPublicationKind::Fault, b"nest3d-fill-operation-too-large".to_vec())) }
                    }
                }
                if self.outbox.is_none() { self.send(); }
            }
        }
        match self.outbox.as_mut() { Some(outbox) => outbox.poll(cx), None => Ok(None) }
    }
}

impl<C: Send + Sync + 'static> ToolRunRetargetableJob<C, Nest3dSnapshot, Nest3dMutation> for SpatialFillRunJob {
    fn rebind(&mut self, identity: ToolRunIdentity, head: Arc<Nest3dSnapshot>) {
        self.writer.rebind(identity); self.head = head; self.work = None; self.operations.clear(); self.preview.clear(); self.preview_at = 0; self.turns = 0; self.initial_waiting = 0; self.waiting = 0; self.started = false; self.completed = false; self.retract = true;
    }
    fn hold(&mut self, held: &[&Nest3dMutation]) { self.held = !held.is_empty(); if !self.held { self.port.wake(); } }
    fn restating(&self) -> bool { !self.completed || !self.operations.is_empty() || !self.preview.is_empty() || self.outbox.is_some() || self.retract || self.held }
    fn reconfigure(&mut self, identity: ToolRunIdentity, _config: Arc<C>) -> bool { self.writer.rebind(identity); true }
}

impl InteractiveJob for SpatialFillRunJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> { semio_framework_job::InteractiveJobStep::from_callback(self.step_value(cx)) }
    outbox_protocol!();
}

/// 🔍️ Checks the whole fill against the current document and child geometry.
pub(crate) struct SpatialFillRevalidateJob {
    writer: ToolRunTickWriter,
    head: Arc<Nest3dSnapshot>,
    children: Option<CapturedLinkedMeshes>,
    provisional: Vec<Nest3dMutation>,
    outbox: Option<Box<Outbox>>,
    checked: bool,
    closing: bool,
    closed: bool,
}

impl SpatialFillRevalidateJob {
    pub(crate) fn new(identity: ToolRunIdentity, head: Arc<Nest3dSnapshot>, provisional: &[Nest3dMutation], children: Option<&semio_plugin::ChildContentView>) -> Self {
        let children = children.map(|children| CapturedLinkedMeshes::capture(&head, children));
        Self { writer: ToolRunTickWriter::with_provisional_base(identity, u32::try_from(provisional.len()).unwrap_or(u32::MAX)), head, children, provisional: provisional.to_vec(), outbox: None, checked: provisional.is_empty(), closing: false, closed: false }
    }
    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.outbox.as_ref().is_some_and(|outbox| outbox.spent()) { Outbox::close(&mut self.outbox, cx)?; return Ok(None); }
        if self.closing || cx.is_cancelled() { return Ok(JobOutcomeBorrow::admit_cancelled(cx)?); }
        if self.outbox.is_none() {
            if self.checked { return Ok(JobOutcomeBorrow::admit_complete(cx, None, None)?); }
            self.checked = true; cx.consume_fuel(1);
            if conflicts(&self.head, self.children.as_ref(), &self.provisional) {
                self.writer.retract_to(0); let _ = self.writer.step(ToolRunStepKind::Danger, 0, TOOL_RUN_REASON_CONFLICT, None, &[]);
                self.outbox = self.writer.finish().and_then(|tick| tick.encode().ok()).map(|bytes| Outbox::new(JobPublicationKind::Preview, bytes));
            }
        }
        match self.outbox.as_mut() { Some(outbox) => outbox.poll(cx), None => Ok(None) }
    }
}
impl InteractiveJob for SpatialFillRevalidateJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> { semio_framework_job::InteractiveJobStep::from_callback(self.step_value(cx)) }
    outbox_protocol!();
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_tool_run::ToolRunId;
    use semio_os_kernel::ColdMutation as _;
    use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{Container3d, ContainerShape3d, Part3d, PlacementKey, Pose3d, Shape3d};

    fn fixture() -> Nest3dSnapshot {
        let values: serde_json::Value = serde_json::from_str(include_str!("fill-fixture.json")).unwrap();
        let part = values["partSize"].as_f64().unwrap();
        let size = values["containerSize"].as_f64().unwrap();
        let row = Placement3d { part_id: "p".into(), copy: values["placed"].as_u64().unwrap() as u32, container_id: "bin".into(), pose: Pose3d::default(), ..Default::default() };
        let mut head = Nest3dSnapshot { parts: vec![Part3d { id: "p".into(), quantity: values["quantity"].as_u64().unwrap() as u32, shape: Shape3d::Box { width: part, depth: part, height: part }, ..Default::default() }], containers: vec![Container3d { id: "bin".into(), quantity: 1, shape: ContainerShape3d::Box { width: size, depth: size, height: size }, ..Default::default() }], placements: vec![row], waiting_reservations: vec![PlacementKey { part_id: "p".into(), copy: values["reserved"].as_u64().unwrap() as u32 }], ..Default::default() };
        head.rules.gravity = false;
        head.rules.work_limit = Some(2_000);
        head
    }

    #[test]
    fn fill_is_guarded_resumable_and_undoable() {
        let head = fixture();
        let expected: serde_json::Value = serde_json::from_str(include_str!("fill-fixture.json")).unwrap();
        let mut work = SpatialFillWork::prepare_retained(&head, &[], || Nest3dProblem::new(&head)).unwrap().unwrap();
        let mut turns = 0;
        while !work.advance(&mut || true) { turns += 1; assert!(turns < 20_000); }
        assert!(turns > 1);
        let edits = work.mutations(&head);
        assert!(!conflicts(&head, None, &edits));
        let [Nest3dMutation::ChangeCopyStates(batch)] = edits.as_slice() else { panic!("expected one fill batch") };
        assert_eq!(batch.changes.iter().map(|change| change.key.copy).collect::<Vec<_>>(), expected["expectedAdded"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect::<Vec<_>>());
        let bytes = operations(&head, edits.clone()).unwrap();
        let mut next = head.clone();
        let mut inverses = Vec::new();
        for chunk in bytes {
            let op = Nest3dMutation::decode_op(&chunk).unwrap();
            inverses.extend(op.inverse(&next).unwrap());
            next = semio_os_kernel::apply_diff_cold(op.diff(&next).diff(), &next).unwrap();
        }
        assert_eq!(next.placements.len(), 2);
        for op in inverses.into_iter().rev() { next = semio_os_kernel::apply_diff_cold(op.diff(&next).diff(), &next).unwrap(); }
        assert_eq!(next, head);
        let mut peer = head.clone(); peer.rules.clearance += 1.0;
        assert!(conflicts(&peer, None, &edits));
    }

    #[test]
    fn rebind_retracts_and_open_gestures_hold_the_fill() {
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [0; 32]);
        let head = Arc::new(fixture());
        let mut job = SpatialFillRunJob::new(identity, Arc::clone(&head), ToolRunJobPort::default(), &[], None);
        let edit = Nest3dMutation::SetPlacements(SetPlacements { placements: head.placements.clone() });
        <SpatialFillRunJob as ToolRunRetargetableJob<(), Nest3dSnapshot, Nest3dMutation>>::hold(&mut job, &[&edit]);
        assert!(job.held);
        <SpatialFillRunJob as ToolRunRetargetableJob<(), Nest3dSnapshot, Nest3dMutation>>::hold(&mut job, &[]);
        assert!(!job.held);
        <SpatialFillRunJob as ToolRunRetargetableJob<(), Nest3dSnapshot, Nest3dMutation>>::rebind(&mut job, identity, Arc::clone(&head));
        assert!(job.retract && !job.started && job.work.is_none());
        InteractiveJob::begin_close(&mut job);
        assert!(job.closing);
        assert_eq!(*head, fixture());
    }
}
