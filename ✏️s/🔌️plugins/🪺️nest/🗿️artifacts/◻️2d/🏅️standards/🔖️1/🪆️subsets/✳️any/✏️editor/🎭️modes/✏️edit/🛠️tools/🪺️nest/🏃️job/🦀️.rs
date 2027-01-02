//! 🏃️ The nest run job and its revalidation job: thin adapters from the framework's job protocol to
//! [`Nest2dNestSession`](super::session::Nest2dNestSession). The run is resident, never restarted by an edit
//! and never complete; once nothing is left to compute it waits for the next edit.

#[path = "📤️outbox/🦀️.rs"]
mod outbox;

use super::session::{contradicts, drag_rows, Nest2dNestSession};
use super::{Nest2dRunView, LINEAR_READY_STAGE, LINEAR_WARM_STAGE, NEST_PREPARE_STAGE, REASON_LAYOUT_TOO_LARGE};
use crate::mutations::{move_placements::MovePlacements, resize_stock::ResizeStock, set_placements::SetPlacements, Nest2dMutation};
use crate::schema::snapshot::*;
use crate::inferences::linear::{LinearSolve, LinearSolvePreparation, LinearSolveSource, preserves_warm};
use semio_s_artifact_nest_2d_editor_model::operations::{PlanarFillPreparation, PlanarFillWork, FILL_QUANTA, copy_state_batch};
use crate::mutations::change_copy_states::CopyState2d;
use semio_s_plugin_nest_engine::linear::Refusal;
use crate::schema::mutations::linear_result::{AppendLinearResult, BeginLinearResult, LinearResultBatch, SealLinearResult};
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

const LINEAR_PROGRESS_INTERVAL: usize = 64;
const LINEAR_PREVIEW_INTERVAL_MAX: usize = 1024;

fn next_linear_preview(completed: usize) -> usize {
    completed.saturating_add(completed.clamp(QUANTA_PER_TICK as usize, LINEAR_PREVIEW_INTERVAL_MAX))
}

fn advance_linear_solve(job: &mut LinearSolve, credits: usize, should_yield: &mut dyn FnMut() -> bool) -> (usize, usize) {
    for _ in 0..credits {
        if should_yield() || job.advance(1) { break; }
    }
    job.progress()
}

fn linear_accept_pending(announce: bool, restate: bool, chunks: bool, outbox: bool, progress: Option<(usize, usize)>) -> bool {
    announce || restate || chunks || outbox || progress.is_none_or(|(completed, total)| completed != total)
}

/// 📏️ The most encoded bytes one published operation may take: a member store folds no larger one.
const OPERATION_BYTES_MAX: usize = 4096;

fn bounded_operation_chunk<T, O, E>(rows: &[T], mut build: impl FnMut(&[T]) -> Result<(O, Vec<u8>), E>) -> Option<(usize, O, Vec<u8>)> {
    let mut count = rows.len().min(32);
    while count > 0 {
        let (operation, bytes) = build(&rows[..count]).ok()?;
        if bytes.len() <= OPERATION_BYTES_MAX { return Some((count, operation, bytes)); }
        count /= 2;
    }
    None
}

fn chunk_run_payload(publications: &mut u64, payload: Vec<u8>) -> VecDeque<(ToolRunPayloadUpdate, Vec<u8>)> {
    if payload.len() <= TOOL_RUN_PAYLOAD_CHUNK_BYTES {
        return VecDeque::from([(ToolRunPayloadUpdate::Replace, payload)]);
    }
    *publications += 1;
    let (publication, total_bytes) = (*publications, payload.len() as u64);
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

fn linear_next_offsets(current: (usize, usize), expected: (usize, usize), offsets: (usize, usize), lengths: (usize, usize)) -> Option<(usize, usize)> {
    if current != offsets || lengths == (0, 0) { return None; }
    let next = (current.0.checked_add(lengths.0)?, current.1.checked_add(lengths.1)?);
    (next.0 <= expected.0 && next.1 <= expected.1).then_some(next)
}

/// 🧾️ Produces one bounded, ordered Curve result operation at a time.
pub struct LinearEmission {
    run_id: String,
    source: String,
    placement: usize,
    unplaced: usize,
    began: bool,
    sealed: bool,
}

fn prepare_linear_source(plan: &Nest2dLinearSnapshot, preparation: &mut LinearSourcePreparation, budget: u32, should_yield: &mut dyn FnMut() -> bool) -> Option<String> {
    for _ in 0..budget {
        if should_yield() { break; }
        if let Some(source) = preparation.advance(plan, 1) { return Some(source); }
    }
    None
}

fn linear_run_id(identity: ToolRunIdentity, publication: u64) -> String {
    use std::fmt::Write;
    let mut id = format!("{}:{}:{}:{}:", identity.id.app_instance_id, identity.id.run, identity.generation, publication);
    for byte in identity.base_revision { write!(id, "{byte:02x}").expect("writing to a string"); }
    id
}

impl LinearEmission {
    /// 🏁️ Starts an ordered publication for the given result and authored source.
    pub fn new(run_id: String, source: String) -> Self {
        Self { run_id, source, placement: 0, unplaced: 0, began: false, sealed: false }
    }

    /// 📦️ Returns the owned operation and the same bytes used to check its wire budget.
    pub fn next(&mut self, plan: &Nest2dLinearSnapshot, result: &Nest2dLinearResult) -> Result<Option<(Nest2dMutation, Vec<u8>)>, ()> {
        if self.sealed { return Ok(None); }
        if result.placements.len().checked_add(result.unplaced.len()) != Some(plan.elements.len()) { return Err(()); }
        if !self.began {
            let operation = Nest2dMutation::BeginLinearResult(BeginLinearResult { run_id: self.run_id.clone(), source: self.source.clone(), placements: u32::try_from(result.placements.len()).map_err(|_| ())?, unplaced: u32::try_from(result.unplaced.len()).map_err(|_| ())? });
            let bytes = operation.encode_op().map_err(|_| ())?;
            if bytes.len() > OPERATION_BYTES_MAX { return Err(()); }
            self.began = true;
            return Ok(Some((operation, bytes)));
        }
        let placement_offset = u32::try_from(self.placement).map_err(|_| ())?;
        let unplaced_offset = u32::try_from(self.unplaced).map_err(|_| ())?;
        let current = self.placement.checked_add(self.unplaced).ok_or(())?;
        if current < plan.elements.len() {
            let batch = LinearResultBatch::select(plan, result, (self.placement, self.unplaced)).ok_or(())?;
            let mut count = batch.len();
            while count > 0 {
                let (placements, unplaced) = batch.prefix(count).ok_or(())?;
                let operation = Nest2dMutation::AppendLinearResult(AppendLinearResult {
                    run_id: self.run_id.clone(), source: self.source.clone(), placement_offset, unplaced_offset,
                    placements: placements.to_vec(), unplaced: unplaced.to_vec(),
                });
                let bytes = operation.encode_op().map_err(|_| ())?;
                if bytes.len() <= OPERATION_BYTES_MAX {
                    self.placement += placements.len();
                    self.unplaced += unplaced.len();
                    return Ok(Some((operation, bytes)));
                }
                count /= 2;
            }
            return Err(());
        }
        let operation = Nest2dMutation::SealLinearResult(SealLinearResult { run_id: self.run_id.clone(), source: self.source.clone() });
        let bytes = operation.encode_op().map_err(|_| ())?;
        if bytes.len() > OPERATION_BYTES_MAX { return Err(()); }
        self.sealed = true;
        Ok(Some((operation, bytes)))
    }
}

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

fn linear_publication_conflicts(head: &Nest2dSnapshot, provisional: &[Nest2dMutation]) -> bool {
    if head.linear_stage.is_some() { return true; }
    let Some(plan) = &head.rules.linear else { return true };
    let source = linear_source_identity(plan);
    let mut run = None::<&str>;
    let mut expected = (0usize, 0usize);
    let mut offsets = (0usize, 0usize);
    let mut sealed = false;
    for operation in provisional {
        match operation {
            Nest2dMutation::BeginLinearResult(begin) if run.is_none() && !sealed && begin.source == source && !begin.run_id.is_empty() && head.linear_result.as_ref().is_none_or(|installed| installed.run_id != begin.run_id) => {
                expected = (begin.placements as usize, begin.unplaced as usize);
                if expected.0.checked_add(expected.1) != Some(plan.elements.len()) { return true; }
                run = Some(&begin.run_id);
            }
            Nest2dMutation::AppendLinearResult(append) if !sealed && run == Some(append.run_id.as_str()) && append.source == source => {
                let Some(next) = linear_next_offsets(offsets, expected, (append.placement_offset as usize, append.unplaced_offset as usize), (append.placements.len(), append.unplaced.len())) else { return true };
                let Some(at) = offsets.0.checked_add(offsets.1) else { return true };
                if !linear_batch_matches(plan, at, &append.placements, &append.unplaced) { return true; }
                offsets = next;
            }
            Nest2dMutation::SealLinearResult(seal) if !sealed && run == Some(seal.run_id.as_str()) && seal.source == source && offsets == expected => sealed = true,
            _ => return true,
        }
    }
    let placements = provisional.iter().filter_map(|operation| match operation { Nest2dMutation::AppendLinearResult(append) => Some(append.placements.iter()), _ => None }).flatten();
    let unplaced = provisional.iter().filter_map(|operation| match operation { Nest2dMutation::AppendLinearResult(append) => Some(append.unplaced.iter()), _ => None }).flatten();
    !sealed || !linear_result_parts_match(plan, placements, unplaced)
}

/// ✂️ The encoded operations that publish one layout: `set-placements` with the first rows, then `move-placements` adding the rest, each halved until it fits [`OPERATION_BYTES_MAX`].
pub fn layout_ops(rows: &[Nest2dPlacement]) -> Result<Vec<Vec<u8>>, protocol::ProtocolError> {
    fn split(rows: &[Nest2dPlacement], operations: &mut Vec<Vec<u8>>) -> Result<(), protocol::ProtocolError> {
        let placements = rows.to_vec();
        let operation = if operations.is_empty() { Nest2dMutation::SetPlacements(SetPlacements { placements }) } else { Nest2dMutation::MovePlacements(MovePlacements { placements }) };
        let bytes = operation.encode_op()?;
        if bytes.len() <= OPERATION_BYTES_MAX {
            operations.push(bytes);
            return Ok(());
        }
        if rows.len() <= 1 { return Err(protocol::ProtocolError::LimitExceeded("nest2d-layout-operation-bytes")); }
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

fn held_stock_preview(head: &Arc<Nest2dSnapshot>, edits: &BTreeMap<String, Vec<ResizeStock>>) -> Arc<Nest2dSnapshot> {
    let mut preview = None;
    for (index, row) in head.stock.iter().enumerate() {
        let Some(edits) = edits.get(&row.id) else { continue; };
        let mut changed = None;
        for edit in edits {
            if let Ok(next) = edit.resized_on(row, changed.as_ref().unwrap_or(row)) {
                changed = Some(next);
            }
        }
        let Some(changed) = changed.filter(|changed| changed != row) else { continue; };
        preview.get_or_insert_with(|| (**head).clone()).stock[index] = changed;
    }
    preview.map_or_else(|| head.clone(), Arc::new)
}

#[cfg(test)]
fn linear_solver(head: &Nest2dSnapshot, held: Option<&Nest2dLinearSnapshot>, fill_curve: bool) -> Option<Result<LinearSolve, Refusal>> {
    let Some(plan) = held.or(head.rules.linear.as_ref()) else {
        return fill_curve.then_some(Err(Refusal::Curve));
    };
    if fill_curve {
        let accepted = head.linear_result.as_ref().map_or(&[][..], |result| result.result.placements.as_slice());
        Some(LinearSolve::with_warm(plan, accepted))
    } else {
        Some(LinearSolve::new(plan))
    }
}

fn accepted_linear_frontier(head: &Nest2dSnapshot) -> Option<(&str, &str)> {
    head.linear_result.as_ref().map(|result| (result.run_id.as_str(), result.source.as_str()))
}

fn current_linear_acceptance(head: &Nest2dSnapshot) -> bool {
    head.rules.linear.as_ref().zip(head.linear_result.as_ref())
        .is_some_and(|(plan, result)| result.source == linear_source_identity(plan))
}

struct LinearJobSource {
    head: Arc<Nest2dSnapshot>,
    held: Option<Arc<Nest2dLinearSnapshot>>,
    use_accepted: bool,
}

impl LinearSolveSource for LinearJobSource {
    fn plan(&self) -> &Nest2dLinearSnapshot { self.held.as_deref().or(self.head.rules.linear.as_ref()).expect("linear source has a plan") }
    fn accepted(&self) -> &[Nest2dLinearPlacement] {
        if self.use_accepted { self.head.linear_result.as_ref().map_or(&[], |result| result.result.placements.as_slice()) } else { &[] }
    }
}

fn linear_preparation(head: Arc<Nest2dSnapshot>, held: Option<Arc<Nest2dLinearSnapshot>>, fill_curve: bool, use_accepted: bool) -> (Option<Result<LinearSolve, Refusal>>, Option<LinearSolvePreparation<LinearJobSource>>) {
    if held.is_none() && head.rules.linear.is_none() { return (fill_curve.then_some(Err(Refusal::Curve)), None); }
    (None, Some(LinearSolvePreparation::new(LinearJobSource { head, held, use_accepted })))
}

/// 🏃️ The resident run job.
pub struct Nest2dNestRunJob {
    writer: ToolRunTickWriter,
    port: ToolRunJobPort,
    session: Nest2dNestSession,
    linear: Option<Result<LinearSolve, Refusal>>,
    linear_preparation: Option<LinearSolvePreparation<LinearJobSource>>,
    fill_curve: bool,
    linear_uses_accepted: bool,
    held_linear: Option<Arc<Nest2dLinearSnapshot>>,
    linear_preview_at: usize,
    linear_progress_at: usize,
    last_linear_preview: Option<Nest2dLinearResult>,
    linear_source: Option<LinearSourcePreparation>,
    linear_emission: Option<LinearEmission>,
    linear_sealed: bool,
    linear_publication: u64,
    pending_fault: Option<&'static [u8]>,
    head: Arc<Nest2dSnapshot>,
    held_stock: BTreeMap<String, Vec<ResizeStock>>,
    stock_rebind: bool,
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
        Self::start(identity, base, port, provisional, false)
    }

    pub fn with_fill(identity: ToolRunIdentity, base: Arc<Nest2dSnapshot>, port: ToolRunJobPort, provisional: &[Nest2dMutation]) -> Self {
        Self::start(identity, base, port, provisional, true)
    }

    fn start(identity: ToolRunIdentity, base: Arc<Nest2dSnapshot>, port: ToolRunJobPort, provisional: &[Nest2dMutation], fill_curve: bool) -> Self {
        let published = base.placements.clone();
        let (linear, linear_preparation) = linear_preparation(base.clone(), None, fill_curve, fill_curve);
        Self {
            writer: ToolRunTickWriter::with_provisional_base(identity, u32::try_from(provisional.len()).unwrap_or(u32::MAX)),
            port,
            session: Nest2dNestSession::new_retained(base.clone(), &warm_rows(provisional)),
            linear,
            linear_preparation,
            fill_curve,
            linear_uses_accepted: fill_curve,
            held_linear: None,
            linear_preview_at: 0,
            linear_progress_at: 0,
            last_linear_preview: None,
            linear_source: None,
            linear_emission: None,
            linear_sealed: false,
            linear_publication: 0,
            pending_fault: None,
            head: base,
            held_stock: BTreeMap::new(),
            stock_rebind: false,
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

    fn flush_stock_rebind(&mut self) {
        if std::mem::take(&mut self.stock_rebind) {
            self.session.rebind(held_stock_preview(&self.head, &self.held_stock));
        }
    }

    fn advance_linear_preparation(&mut self, credits: usize, should_yield: &mut dyn FnMut() -> bool) -> bool {
        for _ in 0..credits {
            if should_yield() { break; }
            let Some(preparation) = self.linear_preparation.as_mut() else { return true };
            match preparation.advance(1) {
                Ok(Some(solve)) => { self.linear = Some(Ok(solve)); self.linear_preparation = None; return true; }
                Ok(None) => {}
                Err(error) => { self.linear = Some(Err(error)); self.linear_preparation = None; return true; }
            }
        }
        self.linear_preparation.is_none()
    }

    /// 👁️ What the next preview shows.
    pub fn view(&self) -> Nest2dRunView {
        if let Some(preparation) = &self.linear_preparation {
            let warm = preparation.warm_progress();
            let (completed, _) = warm.unwrap_or_else(|| preparation.progress());
            return Nest2dRunView { linear: Some(Nest2dLinearResult::default()), source_revision: Some(self.writer.identity().base_revision), linear_provisional: true, phase: if warm.is_some() { "warming" } else { "preparing" }.into(), work_units: completed as u64, iterations: completed as u64, ..Default::default() };
        }
        if let Some(linear) = &self.linear {
            return match linear {
                Ok(job) => {
                    let (completed, total) = job.progress();
                    let display = job.display_result().into_owned();
                    let placed = display.placements.len() as u32;
                    let unplaced = display.unplaced.len() as u32;
                    Nest2dRunView { linear: Some(display), source_revision: Some(self.writer.identity().base_revision), linear_provisional: self.held_linear.is_some(), phase: if completed == total { "done" } else { "constructing" }.into(), placed, unplaced, work_units: completed as u64, iterations: completed as u64, refusal: None, ..Default::default() }
                }
                Err(error) => Nest2dRunView { source_revision: Some(self.writer.identity().base_revision), refusal: Some(format!("{error:?}")), ..Default::default() },
            };
        }
        if self.stock_rebind || self.session.has_pending_base() {
            return Nest2dRunView {
                source_revision: Some(self.writer.identity().base_revision),
                phase: "preparing".into(),
                work_units: self.session.preparation_progress().unwrap_or(0),
                ..Default::default()
            };
        }
        let metrics = self.session.metrics();
        Nest2dRunView {
            linear: None,
            retained_linear: None,
            source_revision: Some(self.writer.identity().base_revision),
            linear_provisional: false,
            phase: if self.session.preparation_progress().is_some() { "preparing" } else { metrics.phase.id() }.into(),
            live: self.session.live_rows(),
            held_reservations_in_targets: self.session.held_reservations(),
            best: self.session.best_rows(),
            placed: metrics.placed,
            unplaced: metrics.unplaced,
            utilisation: metrics.utilization,
            iterations: metrics.iterations,
            history: metrics.history.iter().map(|improvement| improvement.utilization).collect(),
            used_stock: metrics.used_stock,
            used_length: metrics.used_length,
            work_units: self.session.preparation_progress().unwrap_or(metrics.work_units),
            unplaced_keys: self.session.unplaced(),
            overlapping: self.session.overlapping(),
            conflicts: self.session.conflicts(),
            refusal: self.session.refusal().map(Into::into),
        }
    }

    fn progress(&self, view: &Nest2dRunView) -> ToolRunProgress {
        let identity = self.writer.identity();
        let preparing_sheet = self.stock_rebind || self.session.has_pending_base() || self.session.preparation_progress().is_some();
        let (stage, total) = match (&self.linear_preparation, &self.linear) {
            (Some(preparation), _) => match preparation.warm_progress() {
                Some((_, total)) => (LINEAR_WARM_STAGE, Some(total as u64)),
                None => (NEST_PREPARE_STAGE, Some(preparation.progress().1 as u64)),
            },
            (None, Some(Ok(job))) => {
                let stage = if view.phase == "done" { LINEAR_READY_STAGE } else { 0 };
                (stage, Some(job.progress().1 as u64))
            }
            (None, Some(Err(_))) => (0, self.session.base().rules.work_limit),
            (None, None) if preparing_sheet => (NEST_PREPARE_STAGE, None),
            (None, None) => (phase_stage(self.session.metrics().phase), self.session.base().rules.work_limit),
        };
        let counters = [u64::from(view.placed), u64::from(view.unplaced), (view.utilisation * 100.0).round() as u64, view.iterations];
        ToolRunProgress {
            identity,
            sequence: 0,
            state: ToolRunState::Running,
            stage,
            completed: view.work_units,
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

    fn publish(&mut self) {
        let mut view = self.view();
        let pending_sheet = self.linear.is_none() && self.linear_preparation.is_none() && (self.stock_rebind || self.session.has_pending_base());
        if (pending_sheet || self.linear.is_some() || self.linear_preparation.is_some()) && self.restate { self.writer.retract_to(0); }
        if !pending_sheet && self.linear.is_none() && self.linear_preparation.is_none() && (self.restate || view.best != self.published) {
            self.writer.retract_to(0);
            self.operations.clear();
            if Arc::ptr_eq(self.session.base(), &self.head) && view.best != self.head.placements {
                let operations = match layout_ops(&view.best) {
                    Ok(operations) => operations,
                    Err(protocol::ProtocolError::LimitExceeded("nest2d-layout-operation-bytes")) => { self.refuse_large_layout(&view); return; }
                    Err(_) => { self.outbox = Some(Outbox::new(JobPublicationKind::Fault, b"nest2d-layout-encode".to_vec())); return; }
                };
                self.operations = operations.into();
            }
            self.restating |= self.operations.iter().map(Vec::len).sum::<usize>() > TICK_OPERATION_BYTES;
            self.owed |= self.restating;
            self.published.clone_from(&view.best);
        }
        self.writer.progress(self.progress(&view));
        let preparing_linear = self.linear_preparation.is_some();
        if preparing_linear { view.retained_linear = self.last_linear_preview.take(); }
        let payload = semio_framework_pack_json::to_json_string(&view).into_bytes();
        self.last_linear_preview = if preparing_linear { view.retained_linear } else { view.linear };
        self.chunks = chunk_run_payload(&mut self.publications, payload);
        let first = self.chunks.pop_front();
        if !pending_sheet { self.owed |= std::mem::take(&mut self.restate); }
        self.replacing = false;
        self.lend(first);
    }

    fn refuse_large_layout(&mut self, view: &Nest2dRunView) {
        if self.writer.step(ToolRunStepKind::Danger, phase_stage(self.session.metrics().phase), REASON_LAYOUT_TOO_LARGE, None, &[]).is_err() {
            self.outbox = Some(Outbox::new(JobPublicationKind::Fault, b"nest2d-layout-operation-too-large".to_vec()));
            return;
        }
        self.writer.progress(self.progress(view));
        self.pending_fault = Some(b"nest2d-layout-operation-too-large");
        self.chunks.clear();
        self.owed = false;
        self.replacing = false;
        self.restating = true;
        self.lend(None);
    }

    fn emit_linear(&mut self, cx: &mut StepContext<'_>) {
        if self.linear_emission.is_none() {
            let Some(plan) = self.head.rules.linear.as_ref() else { return };
            let preparation = self.linear_source.get_or_insert_with(|| LinearSourcePreparation::new(plan));
            let Some(source) = prepare_linear_source(plan, preparation, QUANTA_PER_TICK, &mut || {
                if cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled() { return true; }
                cx.consume_fuel(1);
                false
            }) else { return };
            self.linear_source = None;
            let identity = self.writer.identity();
            let Some(publication) = self.linear_publication.checked_add(1) else { self.outbox = Some(Outbox::new(JobPublicationKind::Fault, b"nest2d-linear-run-id-overflow".to_vec())); return };
            self.linear_publication = publication;
            self.linear_emission = Some(LinearEmission::new(linear_run_id(identity, publication), source));
            return;
        }
        if cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled() { return; }
        let Some(result) = self.linear.as_ref().and_then(|job| job.as_ref().ok()).map(|job| job.result()) else { return };
        let emission = self.linear_emission.as_mut().expect("linear emission exists");
        let first = !emission.began;
        let next = emission.next(self.head.rules.linear.as_ref().expect("linear plan exists"), result);
        let sealed = emission.sealed;
        match next {
            Ok(Some((_, bytes))) => {
                if first { self.writer.retract_to(0); }
                self.operations.push_back(bytes);
                self.linear_sealed = sealed;
                self.restating = true;
                self.owed |= sealed;
                cx.consume_fuel(1);
                self.lend(None);
            }
            _ => self.outbox = Some(Outbox::new(JobPublicationKind::Fault, b"nest2d-linear-result-encode".to_vec())),
        }
    }

    fn run(&mut self, cx: &mut StepContext<'_>) {
        if self.stock_rebind {
            if cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled() { return; }
            cx.consume_fuel(1);
            self.flush_stock_rebind();
            return;
        }
        if let Some(fault) = self.pending_fault.take() {
            self.outbox = Some(Outbox::new(JobPublicationKind::Fault, fault.to_vec()));
            return;
        }
        if (self.linear.is_some() || self.linear_preparation.is_some() || !self.session.has_input()) && !(self.chunks.is_empty() && self.operations.is_empty()) {
            let chunk = self.chunks.pop_front();
            return self.lend(chunk);
        }
        if self.linear_preparation.is_some() {
            if std::mem::take(&mut self.announce) || self.restate { self.publish(); return; }
            let warming = self.linear_preparation.as_ref().is_some_and(|preparation| preparation.warm_progress().is_some());
            let before = self.linear_preparation.as_ref().map_or(0, |preparation| preparation.warm_progress().unwrap_or_else(|| preparation.progress()).0);
            let finished = self.advance_linear_preparation(QUANTA_PER_TICK as usize, &mut || {
                if cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled() { return true; }
                cx.consume_fuel(1);
                false
            });
            let now_warming = self.linear_preparation.as_ref().is_some_and(|preparation| preparation.warm_progress().is_some());
            let completed = self.linear_preparation.as_ref().map_or(0, |preparation| preparation.warm_progress().unwrap_or_else(|| preparation.progress()).0);
            if finished && self.linear.as_ref().and_then(|job| job.as_ref().ok()).is_some_and(|job| job.progress().1 > 0) {
                self.announce = true;
            } else if finished || warming != now_warming {
                self.publish();
            } else if completed > before && completed >= self.linear_preview_at {
                self.linear_preview_at = next_linear_preview(completed);
                self.writer.progress(self.progress(&self.view()));
                self.lend(None);
            }
            return;
        }
        if !self.announce && !self.restate && self.held_linear.is_none() && !self.linear_sealed && self.linear.as_ref().and_then(|job| job.as_ref().ok()).is_some_and(|job| job.progress().0 == job.progress().1) {
            return self.emit_linear(cx);
        }
        if let Some(linear) = &mut self.linear {
            let progress = match linear {
                Ok(job) if job.progress().0 < job.progress().1 => Some(advance_linear_solve(job, QUANTA_PER_TICK as usize, &mut || {
                    if cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled() { return true; }
                    cx.consume_fuel(1);
                    false
                })),
                _ => None,
            };
            let announce = std::mem::take(&mut self.announce);
            if announce || self.restate || progress.is_some_and(|(completed, total)| completed >= self.linear_preview_at || completed == total) {
                if let Some((completed, _)) = progress { self.linear_preview_at = next_linear_preview(completed); self.linear_progress_at = completed.saturating_add(LINEAR_PROGRESS_INTERVAL); }
                self.publish();
            } else if let Some((completed, _)) = progress {
                if completed >= self.linear_progress_at {
                    let job = self.linear.as_ref().and_then(|job| job.as_ref().ok()).expect("linear progress has a job");
                    let view = Nest2dRunView { placed: job.result().placements.len() as u32, unplaced: job.result().unplaced.len() as u32, work_units: completed as u64, iterations: completed as u64, ..Default::default() };
                    self.writer.progress(self.progress(&view));
                    self.linear_progress_at = completed.saturating_add(LINEAR_PROGRESS_INTERVAL);
                    self.lend(None);
                }
            } else { self.port.wait(); }
            return;
        }
        if std::mem::take(&mut self.announce) {
            self.publish();
            return;
        }
        let mut quanta = 0;
        let changed = self.session.step(&mut || {
            quanta += 1;
            cx.consume_fuel(1);
            quanta >= QUANTA_PER_TICK || cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled()
        });
        if changed || self.restate {
            self.publish();
        } else if self.session.is_exhausted() {
            self.port.wait();
        }
    }

    fn invalidate_preview(&mut self) {
        self.chunks.clear();
        self.operations.clear();
        self.owed = false;
        if let Some(outbox) = self.outbox.as_mut().filter(|outbox| !outbox.delivered()) {
            outbox.abandon();
        }
        self.restate = true;
        self.restating = true;
        self.replacing = false;
        self.linear_source = None;
        self.linear_emission = None;
        self.linear_sealed = false;
        self.pending_fault = None;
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
        if cx.is_cancelled() { return Ok(JobOutcomeBorrow::admit_cancelled(cx)?); }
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
        let plan_changed = self.head.rules.linear != base.rules.linear;
        let accepted_changed = if self.fill_curve {
            self.head.linear_result != base.linear_result
        } else {
            accepted_linear_frontier(&self.head) != accepted_linear_frontier(&base)
        };
        if !self.fill_curve && (plan_changed || accepted_changed) {
            self.linear_uses_accepted = accepted_changed && current_linear_acceptance(&base);
        }
        if self.held_linear.is_some() || plan_changed || accepted_changed {
            (self.linear, self.linear_preparation) = linear_preparation(base.clone(), None, self.fill_curve, self.linear_uses_accepted);
            self.linear_preview_at = 0;
            self.linear_progress_at = 0;
        }
        self.held_linear = None;
        self.head = base;
        if self.head.rules.linear.is_some() {
            self.stock_rebind = false;
            self.session.rebind(held_stock_preview(&self.head, &self.held_stock));
        } else {
            self.stock_rebind = true;
        }
        self.invalidate_preview();
    }

    fn hold(&mut self, held: &[&Nest2dMutation]) {
        if let Some(base) = &self.head.rules.linear {
            let mut next = None;
            for mutation in held {
                match mutation {
                    Nest2dMutation::ChangeLinear(change) => if let Some(plan) = change.plan_after(base) { next = Some(plan); },
                    Nest2dMutation::SetLinearPins(change) => if let Some(plan) = change.plan_after(next.as_deref().unwrap_or(base)) { next = Some(std::borrow::Cow::Owned(plan)); },
                    Nest2dMutation::SetLinearCurve(change) => if let Some(plan) = change.plan_after(next.as_deref().unwrap_or(base)) { next = Some(std::borrow::Cow::Owned(plan)); },
                    Nest2dMutation::SetLinearSettings(change) => if let Some(plan) = change.plan_after(next.as_deref().unwrap_or(base)) { next = Some(std::borrow::Cow::Owned(plan)); },
                    Nest2dMutation::SetLinearGroupGeometry(change) => if let Some(plan) = change.plan_after(next.as_deref().unwrap_or(base)) { next = Some(std::borrow::Cow::Owned(plan)); },
                    _ => {}
                }
            }
            let next = next.filter(|plan| plan.as_ref() != base);
            if self.held_linear.as_deref() != next.as_deref() {
                let held = next.map(|plan| Arc::new(plan.into_owned()));
                (self.linear, self.linear_preparation) = linear_preparation(self.head.clone(), held.clone(), self.fill_curve, self.linear_uses_accepted);
                self.held_linear = held;
                self.linear_preview_at = 0;
                self.linear_progress_at = 0;
                self.invalidate_preview();
            }
            return;
        }
        let mut edits = BTreeMap::<_, Vec<_>>::new();
        for mutation in held {
            if let Nest2dMutation::ResizeStock(edit) = mutation {
                edits.entry(edit.id.clone()).or_default().push(edit.clone());
            }
        }
        let stock_changed = self.held_stock != edits;
        if stock_changed {
            self.held_stock = edits;
            self.stock_rebind = true;
        }
        if self.session.hold(drag_rows(held)) || stock_changed { self.invalidate_preview(); }
    }

    fn restating(&self) -> bool {
        self.restating || self.stock_rebind || self.linear_preparation.is_some() || (self.linear.is_none() && (self.session.has_pending_base() || self.session.preparation_progress().is_some())) || self.linear.as_ref().is_some_and(|job| {
            !self.linear_sealed || linear_accept_pending(self.announce, self.restate || self.held_linear.is_some(), !self.chunks.is_empty(), self.outbox.is_some(), job.as_ref().ok().map(|job| job.progress()))
        })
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

fn sheet_fill_operations(base: &Nest2dSnapshot, edits: Vec<Nest2dMutation>) -> Result<VecDeque<Vec<u8>>, ()> {
    let batch = match edits.as_slice() {
        [] => return Ok(VecDeque::new()),
        [Nest2dMutation::ChangeCopyStates(batch)] => batch,
        _ => return Err(()),
    };
    let mut at = 0;
    let mut operations = VecDeque::new();
    while at < batch.changes.len() {
        let (count, _, encoded) = bounded_operation_chunk(&batch.changes[at..], |changes| {
            let mut chunk = copy_state_batch(base, changes.to_vec());
            if at == 0 { chunk.packing_source = batch.packing_source.clone(); }
            Nest2dMutation::ChangeCopyStates(chunk).encode_op().map(|bytes| ((), bytes))
        }).ok_or(())?;
        operations.push_back(encoded);
        at += count;
    }
    Ok(operations)
}

fn sheet_fill_conflicts(head: &Nest2dSnapshot, provisional: &[Nest2dMutation]) -> bool {
    if head.rules.linear.is_some() { return true; }
    if provisional.is_empty() { return false; }
    let source = packing_source(head);
    let mut keys = std::collections::BTreeSet::new();
    for (index, operation) in provisional.iter().enumerate() {
        let Nest2dMutation::ChangeCopyStates(batch) = operation else { return true; };
        let expected = (index == 0).then_some(source.as_str());
        if batch.packing_source.as_deref() != expected || batch.changes.is_empty() { return true; }
        for change in &batch.changes {
            let CopyState2d::Placed { placement } = &change.replacement else { return true; };
            if change.expected != CopyState2d::Waiting || placement.pinned || placement.key() != change.key || !keys.insert(change.key.clone()) {
                return true;
            }
        }
        let outcome = protocol::ColdMutation::diff(operation, head);
        if !matches!(outcome.admit(), protocol::MutationAdmission::Admitted(_)) { return true; }
    }
    false
}

/// 📐️ A cancellable sheet fill that publishes the additions as one tool-run edit.
enum SheetFillSetup {
    Announce,
    Begin,
    Warm(PlanarFillPreparation),
    Done,
}

pub struct SheetFillRunJob {
    writer: ToolRunTickWriter,
    port: ToolRunJobPort,
    head: Arc<Nest2dSnapshot>,
    setup: SheetFillSetup,
    setup_units: usize,
    work: Option<PlanarFillWork>,
    outbox: Option<Box<Outbox>>,
    operations: VecDeque<Vec<u8>>,
    preview: VecDeque<(ToolRunPayloadUpdate, Vec<u8>)>,
    publications: u64,
    preview_at: usize,
    turns: usize,
    initial_waiting: usize,
    waiting: usize,
    completed: bool,
    retract: bool,
    held: bool,
    closing: bool,
    closed: bool,
}

impl SheetFillRunJob {
    pub fn new(identity: ToolRunIdentity, head: Arc<Nest2dSnapshot>, port: ToolRunJobPort, provisional: &[Nest2dMutation]) -> Self {
        Self {
            writer: ToolRunTickWriter::with_provisional_base(identity, u32::try_from(provisional.len()).unwrap_or(u32::MAX)),
            port, head, setup: SheetFillSetup::Announce, setup_units: 0, work: None, outbox: None, operations: VecDeque::new(), turns: 0, initial_waiting: 0, waiting: 0,
            preview: VecDeque::new(), publications: 0, preview_at: 0,
            completed: false, retract: !provisional.is_empty(), held: false, closing: false, closed: false,
        }
    }

    fn prepare_step(&mut self, cx: &mut StepContext<'_>) -> bool {
        match &mut self.setup {
            SheetFillSetup::Announce => self.setup = SheetFillSetup::Begin,
            SheetFillSetup::Begin => {
                if self.head.rules.linear.is_some() {
                    self.outbox = Some(Outbox::new(JobPublicationKind::Fault, b"nest2d-fill-sheet-mode".to_vec()));
                } else {
                    match PlanarFillWork::begin(&self.head, &[]) {
                        Ok(Some(setup)) => self.setup = SheetFillSetup::Warm(setup),
                        Ok(None) => self.setup = SheetFillSetup::Done,
                        Err(error) => self.outbox = Some(Outbox::new(JobPublicationKind::Fault, error.id().as_bytes().to_vec())),
                    }
                }
            }
            SheetFillSetup::Warm(setup) => {
                let mut units = 0;
                match setup.advance(&mut || {
                    units += 1;
                    self.setup_units += 1;
                    cx.consume_fuel(1);
                    units >= 64 || cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled()
                }) {
                    Ok(Some(work)) => {
                        self.waiting = work.waiting();
                        self.initial_waiting = self.waiting;
                        self.work = Some(work);
                        self.setup = SheetFillSetup::Done;
                    }
                    Ok(None) => {}
                    Err(error) => self.outbox = Some(Outbox::new(JobPublicationKind::Fault, error.id().as_bytes().to_vec())),
                }
            }
            SheetFillSetup::Done => return false,
        }
        true
    }

    fn prepare_preview(&mut self) {
        let Some(work) = &self.work else { return; };
        let additions = self.initial_waiting.saturating_sub(self.waiting);
        if additions < self.preview_at && !self.completed { return; }
        self.preview_at = next_linear_preview(additions);
        let mut live = self.head.placements.clone();
        live.extend(work.additions(&self.head));
        let used_stock = live.iter().map(|row| (row.stock_id.as_str(), row.stock_copy))
            .collect::<std::collections::BTreeSet<_>>().len() as u32;
        let view = Nest2dRunView {
            source_revision: Some(self.writer.identity().base_revision),
            phase: if self.completed { "done" } else { "constructing" }.into(),
            placed: live.len() as u32,
            unplaced: self.waiting as u32,
            used_stock,
            live,
            iterations: self.turns as u64,
            work_units: self.turns as u64,
            ..Default::default()
        };
        let payload = semio_framework_pack_json::to_json_string(&view).into_bytes();
        self.preview = chunk_run_payload(&mut self.publications, payload);
    }

    fn send(&mut self) {
        let update = self.preview.pop_front().map(|(update, bytes)| {
            self.writer.payload(bytes);
            update
        });
        if std::mem::take(&mut self.retract) { self.writer.retract_to(0); }
        let mut bytes = 0;
        while let Some(op) = self.operations.pop_front_if(|op| bytes + op.len() <= TICK_OPERATION_BYTES) {
            bytes += op.len();
            if self.writer.append_op(op).is_err() {
                self.outbox = Some(Outbox::new(JobPublicationKind::Fault, b"nest2d-fill-operation".to_vec()));
                return;
            }
        }
        let additions = self.initial_waiting.saturating_sub(self.waiting);
        let preparing = !matches!(self.setup, SheetFillSetup::Done);
        self.writer.progress(ToolRunProgress {
            identity: self.writer.identity(), sequence: 0, state: ToolRunState::Running, stage: if preparing { super::SHEET_FILL_PREPARE_STAGE } else { 0 },
            completed: self.setup_units.saturating_add(self.turns) as u64, total: None, units_per_second: 0.0, conflicts: 0,
            counters: if preparing { Vec::new() } else { [(0, (self.head.placements.len() + additions) as u64), (1, self.waiting as u64)]
                .into_iter().map(|(counter, value)| ToolRunCounter { counter, value }).collect() },
            steps: ToolRunStepRing::new(),
        });
        self.outbox = Some(match self.writer.finish().and_then(|mut tick| {
            tick.payload_update = update.or(tick.payload_update);
            tick.encode().ok()
        }) {
            Some(data) => Outbox::new(JobPublicationKind::Preview, data),
            None => Outbox::new(JobPublicationKind::Fault, b"nest2d-fill-tick".to_vec()),
        });
    }

    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.outbox.as_ref().is_some_and(|outbox| outbox.spent()) {
            Outbox::close(&mut self.outbox, cx)?;
            return Ok(None);
        }
        if self.closing || cx.is_cancelled() { return Ok(JobOutcomeBorrow::admit_cancelled(cx)?); }
        if self.outbox.is_none() {
            if self.held {
                self.port.wait();
                return Ok(None);
            }
            if self.completed && self.operations.is_empty() && self.preview.is_empty() && !self.retract {
                return Ok(JobOutcomeBorrow::admit_complete(cx, None, None)?);
            }
            let preparing = self.prepare_step(cx);
            if cx.is_cancelled() { return Ok(JobOutcomeBorrow::admit_cancelled(cx)?); }
            if self.outbox.is_none() {
                if !preparing && !self.completed && self.preview.is_empty() {
                    if let Some(work) = &mut self.work {
                        let mut quanta = 0;
                        self.completed = work.advance(&mut || {
                            quanta += 1;
                            self.turns += 1;
                            cx.consume_fuel(1);
                            quanta >= QUANTA_PER_TICK || self.turns >= FILL_QUANTA || cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled()
                        }) || self.turns >= FILL_QUANTA;
                        self.waiting = work.waiting();
                    } else {
                        self.completed = true;
                    }
                    if cx.is_cancelled() { return Ok(JobOutcomeBorrow::admit_cancelled(cx)?); }
                    self.prepare_preview();
                    if self.completed {
                        let edits = self.work.take().map_or_else(Vec::new, |work| work.mutations(&self.head));
                        match sheet_fill_operations(&self.head, edits) {
                            Ok(ops) => self.operations = ops,
                            Err(()) => self.outbox = Some(Outbox::new(JobPublicationKind::Fault, b"nest2d-fill-operation-too-large".to_vec())),
                        }
                    }
                }
                if self.outbox.is_none() { self.send(); }
            }
        }
        match self.outbox.as_mut() { Some(outbox) => outbox.poll(cx), None => Ok(None) }
    }
}

impl<C: Send + Sync + 'static> ToolRunRetargetableJob<C, Nest2dSnapshot, Nest2dMutation> for SheetFillRunJob {
    fn rebind(&mut self, identity: ToolRunIdentity, base: Arc<Nest2dSnapshot>) {
        self.writer.rebind(identity);
        self.head = base;
        self.work = None;
        self.operations.clear();
        self.preview.clear();
        self.preview_at = 0;
        self.turns = 0;
        self.initial_waiting = 0;
        self.waiting = 0;
        self.setup = SheetFillSetup::Announce;
        self.setup_units = 0;
        self.completed = false;
        self.retract = true;
    }

    fn hold(&mut self, held: &[&Nest2dMutation]) {
        self.held = !held.is_empty();
        if !self.held { self.port.wake(); }
    }

    fn restating(&self) -> bool {
        !self.completed || !self.operations.is_empty() || !self.preview.is_empty() || self.outbox.is_some() || self.retract || self.held
    }
    fn reconfigure(&mut self, identity: ToolRunIdentity, _config: Arc<C>) -> bool {
        self.writer.rebind(identity);
        true
    }
}

impl InteractiveJob for SheetFillRunJob {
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
    publication_conflict: Option<bool>,
    outbox: Option<Box<Outbox>>,
    checked: bool,
    closing: bool,
    closed: bool,
}

fn curve_fill_conflicts(head: &Nest2dSnapshot, provisional: &[Nest2dMutation]) -> bool {
    let Some(plan) = &head.rules.linear else { return true; };
    let Some(accepted) = &head.linear_result else { return false; };
    let placed = provisional.iter().filter_map(|operation| match operation {
        Nest2dMutation::AppendLinearResult(append) => Some(append.placements.iter()),
        _ => None,
    }).flatten();
    !preserves_warm(plan, &accepted.result.placements, placed)
}

impl Nest2dNestRevalidateJob {
    pub fn with_sheet_fill(identity: ToolRunIdentity, head: Arc<Nest2dSnapshot>, provisional: &[Nest2dMutation]) -> Self {
        Self {
            writer: ToolRunTickWriter::with_provisional_base(identity, u32::try_from(provisional.len()).unwrap_or(u32::MAX)),
            publication_conflict: Some(sheet_fill_conflicts(&head, provisional)),
            head, rows: Vec::new(), outbox: None, checked: provisional.is_empty(), closing: false, closed: false,
        }
    }

    pub fn new(identity: ToolRunIdentity, head: Arc<Nest2dSnapshot>, provisional: &[Nest2dMutation]) -> Self {
        Self::prepare(identity, head, provisional, false)
    }

    pub fn with_fill(identity: ToolRunIdentity, head: Arc<Nest2dSnapshot>, provisional: &[Nest2dMutation]) -> Self {
        Self::prepare(identity, head, provisional, true)
    }

    fn prepare(identity: ToolRunIdentity, head: Arc<Nest2dSnapshot>, provisional: &[Nest2dMutation], fill_curve: bool) -> Self {
        let linear = fill_curve || head.rules.linear.is_some() || provisional.iter().any(|operation| matches!(operation, Nest2dMutation::BeginLinearResult(_) | Nest2dMutation::AppendLinearResult(_) | Nest2dMutation::SealLinearResult(_)));
        let publication_conflict = linear.then(|| linear_publication_conflicts(&head, provisional) || (fill_curve && curve_fill_conflicts(&head, provisional)));
        Self {
            writer: ToolRunTickWriter::with_provisional_base(identity, u32::try_from(provisional.len()).unwrap_or(u32::MAX)),
            head,
            rows: warm_rows(provisional),
            publication_conflict,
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
            if self.publication_conflict.unwrap_or_else(|| contradicts(&self.head, &self.rows)) {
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


#[cfg(test)]
mod publication_tests {
    use super::*;
    use semio_framework_tool_run::ToolRunId;

    #[test]
    fn linear_chunk_admission_respects_encoded_limit() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/linear-publication.json")).unwrap();
        assert_eq!(fixture["limit"].as_u64().unwrap() as usize, OPERATION_BYTES_MAX);
        for case in fixture["cases"].as_array().unwrap() {
            let rows = vec![(); case["rows"].as_u64().unwrap() as usize];
            let size = case["rowBytes"].as_u64().unwrap() as usize;
            let header = fixture["header"].as_u64().unwrap() as usize;
            let found = bounded_operation_chunk(&rows, |batch| Ok::<_, ()>(((), vec![0; header + size * batch.len()])));
            assert_eq!(found.as_ref().map_or(0, |(count, _, _)| *count), case["first"].as_u64().unwrap() as usize);
            assert!(found.is_none_or(|(_, _, bytes)| bytes.len() <= OPERATION_BYTES_MAX));
        }
    }

    #[test]
    fn oversized_planar_row_refuses_the_whole_layout() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/linear-publication.json")).unwrap();
        let normal = Nest2dPlacement { part_id: "beam".into(), stock_id: "sheet".into(), ..Default::default() };
        let oversized = Nest2dPlacement { part_id: "x".repeat(fixture["oversizedPlanarIdBytes"].as_u64().unwrap() as usize), ..normal.clone() };
        let encoded = Nest2dMutation::SetPlacements(SetPlacements { placements: vec![oversized.clone()] }).encode_op().unwrap();
        assert!(encoded.len() > OPERATION_BYTES_MAX);
        assert!(matches!(layout_ops(&[normal, oversized]), Err(protocol::ProtocolError::LimitExceeded("nest2d-layout-operation-bytes"))));
    }

    #[test]
    fn oversized_layout_reports_before_fault_and_retracts_prior_operations() {
        let prior = Nest2dMutation::SetPlacements(SetPlacements { placements: vec![Nest2dPlacement::default()] });
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [0; 32]);
        let mut job = Nest2dNestRunJob::new(identity, Arc::new(Nest2dSnapshot::default()), ToolRunJobPort::default(), &[prior]);
        let view = job.view();
        job.chunks.push_back((ToolRunPayloadUpdate::Replace, vec![1]));
        job.owed = true;
        job.replacing = true;
        job.writer.retract_to(0);
        job.refuse_large_layout(&view);
        assert_eq!(job.writer.provisional_len(), 0);
        assert!(job.pending_fault.is_some());
        assert!(job.outbox.is_some());
        assert!(job.chunks.is_empty() && !job.owed && !job.replacing);
        assert!(<Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::restating(&job));

        job.invalidate_preview();
        assert!(job.pending_fault.is_none());
    }

    #[test]
    fn linear_append_requires_current_offsets_and_stays_within_declared_counts() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/linear-publication.json")).unwrap();
        let pair = |value: &serde_json::Value| (value[0].as_u64().unwrap() as usize, value[1].as_u64().unwrap() as usize);
        for case in fixture["offsets"].as_array().unwrap() {
            let expected = if case["next"].is_null() { None } else { Some(pair(&case["next"])) };
            assert_eq!(linear_next_offsets(pair(&case["current"]), pair(&case["expected"]), pair(&case["offset"]), pair(&case["length"])), expected);
        }
    }

    #[test]
    fn linear_publication_batches_follow_authored_order_with_mixed_results() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/linear-publication.json")).unwrap();
        let mixed = &fixture["mixed"];
        let elements = mixed["lengths"].as_array().unwrap().iter().enumerate().map(|(copy, length)| Nest2dLinearElement { part_id: "beam".into(), copy: copy as u32, start: [0.0, 0.0], end: [length.as_f64().unwrap(), 0.0], pinned_distance: None }).collect();
        let plan = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 6.0]], elements, gap: 0.0 };
        let result = crate::inferences::linear::solve(&plan, &mut || false).unwrap().unwrap();
        let copies = |name: &str| mixed[name].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect::<Vec<_>>();
        assert_eq!(result.placements.iter().map(|row| row.instance.copy).collect::<Vec<_>>(), copies("placed"));
        assert_eq!(result.unplaced.iter().map(|row| row.copy).collect::<Vec<_>>(), copies("unplaced"));
        let mut emission = LinearEmission { run_id: "mixed".into(), source: linear_source_identity(&plan), placement: 0, unplaced: 0, began: false, sealed: false };
        let mut operations = Vec::new();
        while let Some((operation, bytes)) = emission.next(&plan, &result).unwrap() {
            assert_eq!(operation, Nest2dMutation::decode_op(&bytes).unwrap());
            operations.push(operation);
        }
        let document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(plan), ..Default::default() }, ..Default::default() };
        assert!(!linear_publication_conflicts(&document, &operations));
        let mut unordered = operations.clone();
        let append = unordered.iter_mut().find_map(|operation| match operation { Nest2dMutation::AppendLinearResult(append) => Some(append), _ => None }).unwrap();
        append.placements.swap(0, 1);
        assert!(linear_publication_conflicts(&document, &unordered));
    }

    #[test]
    fn linear_publication_is_bounded_complete_and_rejects_stale_or_interrupted_streams() {
        let mut document = Nest2dSnapshot::default();
        document.rules.linear = Some(Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [10.0, 0.0]], elements: (0..100).map(|copy| Nest2dLinearElement { part_id: "beam".into(), copy, start: [0.0, 0.0], end: [1.0, 0.0], pinned_distance: None }).collect(), gap: 0.0 });
        let plan = document.rules.linear.as_ref().unwrap();
        let result = crate::inferences::linear::solve(plan, &mut || false).unwrap().unwrap();
        let mut emission = LinearEmission { run_id: "test:1:0".into(), source: linear_source_identity(plan), placement: 0, unplaced: 0, began: false, sealed: false };
        let mut operations = Vec::new();
        while let Some((operation, bytes)) = emission.next(plan, &result).unwrap() {
            assert!(bytes.len() <= OPERATION_BYTES_MAX);
            assert_eq!(operation, Nest2dMutation::decode_op(&bytes).unwrap());
            operations.push(operation);
        }
        assert!(!linear_publication_conflicts(&document, &operations));
        assert!(linear_publication_conflicts(&document, &operations[..operations.len() - 1]));
        let mut stale = document.clone();
        stale.rules.linear.as_mut().unwrap().gap = 0.5;
        assert!(linear_publication_conflicts(&stale, &operations));
        let mut malformed = operations.clone();
        let altered = malformed.iter_mut().find_map(|operation| match operation { Nest2dMutation::AppendLinearResult(append) => append.placements.first_mut(), _ => None }).unwrap();
        altered.distance += 0.25;
        assert!(linear_publication_conflicts(&document, &malformed));
        let mut duplicate = operations.clone();
        let repeated = duplicate[1].clone();
        duplicate.insert(2, repeated);
        assert!(linear_publication_conflicts(&document, &duplicate));
        let mut installed = document.clone();
        for operation in &operations {
            installed = match operation {
                Nest2dMutation::BeginLinearResult(value) => crate::schema::mutations::linear_result::begin(value, &installed),
                Nest2dMutation::AppendLinearResult(value) => crate::schema::mutations::linear_result::append(value, &installed),
                Nest2dMutation::SealLinearResult(value) => crate::schema::mutations::linear_result::seal(value, &installed),
                _ => panic!("unexpected linear operation"),
            }.unwrap();
        }
        assert!(installed.linear_stage.is_none());
        assert_eq!(installed.linear_result.as_ref().unwrap().result, result);
        assert!(linear_publication_conflicts(&installed, &operations));
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [1; 32]);
        let other = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [2; 32]);
        assert_ne!(linear_run_id(identity, 1), linear_run_id(identity, 2));
        assert_ne!(linear_run_id(identity, 1), linear_run_id(other, 1));
        let mut oversized = result.clone();
        oversized.placements[0].instance.part_id = "x".repeat(OPERATION_BYTES_MAX);
        let mut oversized_plan = plan.clone();
        oversized_plan.elements[0].part_id = oversized.placements[0].instance.part_id.clone();
        let mut emission = LinearEmission { run_id: "test:2:0".into(), source: linear_source_identity(&oversized_plan), placement: 0, unplaced: 0, began: false, sealed: false };
        assert!(emission.next(&oversized_plan, &oversized).unwrap().is_some());
        assert!(emission.next(&oversized_plan, &oversized).is_err());
    }

    #[test]
    fn linear_solve_stops_at_each_credit_and_yield() {
        let plan = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0., 0.], [20., 0.]], elements: (0..20).map(|copy| Nest2dLinearElement { part_id: "beam".into(), copy, start: [0., 0.], end: [1., 0.], pinned_distance: None }).collect(), gap: 0. };
        let mut job = LinearSolve::new(&plan).unwrap();
        assert_eq!(advance_linear_solve(&mut job, 8, &mut || true), (0, 20));
        let mut spent = 0;
        assert_eq!(advance_linear_solve(&mut job, 8, &mut || { if spent == 3 { true } else { spent += 1; false } }), (3, 20));
        assert_eq!(advance_linear_solve(&mut job, 2, &mut || false), (5, 20));
        assert_eq!(advance_linear_solve(&mut job, 20, &mut || false), (20, 20));
        assert_eq!(job.result(), &crate::inferences::linear::solve(&plan, &mut || false).unwrap().unwrap());
    }

    fn finish_linear_preparation(job: &mut Nest2dNestRunJob) {
        while !job.advance_linear_preparation(8, &mut || false) {}
    }

    #[test]
    fn linear_job_stages_startup_and_resets_held_plan() {
        let mut document = Nest2dSnapshot::default();
        document.rules.linear = Some(Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0., 0.], [20., 0.]], elements: (0..20).map(|copy| Nest2dLinearElement { part_id: "beam".into(), copy, start: [0., 0.], end: [1., 0.], pinned_distance: None }).collect(), gap: 0. });
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [3; 32]);
        let mut job = Nest2dNestRunJob::new(identity, Arc::new(document.clone()), ToolRunJobPort::default(), &[]);
        assert_eq!(job.view().phase, "preparing");
        assert_eq!(job.view().source_revision, Some([3; 32]));
        assert!(job.linear.is_none());
        assert!(!job.advance_linear_preparation(1, &mut || false));
        assert_eq!(job.view().work_units, 1);
        let progress = job.progress(&job.view());
        assert_eq!(progress.stage, NEST_PREPARE_STAGE);
        assert_eq!(progress.total, Some(22));
        let mut newer = document.clone(); newer.rules.work_limit = Some(42);
        let next = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [4; 32]);
        <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::rebind(&mut job, next, Arc::new(newer));
        assert_eq!(job.view().work_units, 1);
        assert_eq!(job.view().source_revision, Some([4; 32]));
        let expected = document.rules.linear.take().unwrap();
        let mut replacement = expected.clone(); replacement.curve[1][0] = 4.;
        let held = Nest2dMutation::ChangeLinear(crate::mutations::change_linear::ChangeLinear { expected, replacement });
        <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::hold(&mut job, &[&held]);
        assert_eq!(job.view().phase, "preparing");
        assert_eq!(job.view().work_units, 0);
        assert!(job.view().linear_provisional);
        assert!(!job.advance_linear_preparation(8, &mut || true));
        assert_eq!(job.view().work_units, 0);
        finish_linear_preparation(&mut job);
        assert!(job.linear.as_mut().unwrap().as_mut().unwrap().advance(20));
        assert_eq!((job.view().placed, job.view().unplaced), (4, 16));
    }

    #[test]
    fn linear_job_retargets_from_partial_result() {
        let mut document = Nest2dSnapshot::default();
        document.rules.linear = Some(Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [10.0, 0.0]], elements: (0..20).map(|copy| Nest2dLinearElement { part_id: "beam".into(), copy, start: [0.0, 0.0], end: [1.0, 0.0], pinned_distance: None }).collect(), gap: 0.0 });
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [0; 32]);
        let mut job = Nest2dNestRunJob::new(identity, Arc::new(document.clone()), ToolRunJobPort::default(), &[]);
        finish_linear_preparation(&mut job);
        assert!(!job.linear.as_mut().unwrap().as_mut().unwrap().advance(8));
        let working = job.view();
        assert_eq!(working.placed, 8);
        assert_eq!(job.progress(&working).stage, 0);
        job.publish();
        assert_eq!(job.last_linear_preview.as_ref().unwrap().placements.len(), 8);
        document.rules.linear.as_mut().unwrap().curve[1][0] = 4.0;
        let next = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [1; 32]);
        <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::rebind(&mut job, next, Arc::new(document));
        assert_eq!(job.view().work_units, 0);
        assert_eq!(job.view().phase, "preparing");
        job.publish();
        let tick = semio_framework_tool_run::ToolRunTick::decode(job.outbox.as_ref().unwrap().test_bytes()).unwrap();
        let json = std::str::from_utf8(tick.payload.as_ref().unwrap()).unwrap();
        let preview: Nest2dRunView = semio_framework_pack_json::from_json_str(json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(preview.source_revision, Some([1; 32]));
        assert!(preview.linear.as_ref().unwrap().placements.is_empty());
        assert_eq!(preview.linear_for_display().unwrap().placements, working.linear.unwrap().placements);
        finish_linear_preparation(&mut job);
        assert!(job.linear.as_mut().unwrap().as_mut().unwrap().advance(20));
        let ready = job.view();
        assert_eq!((ready.placed, ready.unplaced), (4, 16));
        assert_eq!(job.progress(&ready).stage, LINEAR_READY_STAGE);
    }

    #[test]
    fn linear_accept_waits_for_complete_result_and_pending_publication() {
        let mut document = Nest2dSnapshot::default();
        document.rules.linear = Some(Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [10.0, 0.0]], elements: (0..2).map(|copy| Nest2dLinearElement { part_id: "beam".into(), copy, start: [0.0, 0.0], end: [1.0, 0.0], pinned_distance: None }).collect(), gap: 0.0 });
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [0; 32]);
        let mut job = Nest2dNestRunJob::new(identity, Arc::new(document), ToolRunJobPort::default(), &[]);
        let pending = |job: &Nest2dNestRunJob| <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::restating(job);
        assert!(pending(&job));
        finish_linear_preparation(&mut job);
        job.announce = false;
        job.linear.as_mut().unwrap().as_mut().unwrap().advance(1);
        assert!(pending(&job));
        job.linear.as_mut().unwrap().as_mut().unwrap().advance(1);
        job.publish();
        assert!(pending(&job));
        job.outbox = None;
        assert!(job.chunks.is_empty());
        assert!(pending(&job));
        job.linear_sealed = true;
        assert!(!pending(&job));
    }

    #[test]
    fn sheet_fill_batches_share_one_guard_and_reject_peer_changes() {
        use crate::mutations::change_copy_states::CopyStateChange;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/sheet-fill-publication.json")).unwrap();
        let quantity = fixture["copies"].as_u64().unwrap() as u32;
        let mut head = crate::examples::cabinet_panels::document();
        head.rules.linear = None;
        head.parts.truncate(1);
        head.stock.truncate(1);
        head.placements.clear();
        head.waiting_reservations.clear();
        head.parts[0].quantity = quantity;
        let changes = (0..quantity).map(|copy| {
            let placement = Nest2dPlacement {
                part_id: head.parts[0].id.clone(), copy, stock_id: head.stock[0].id.clone(), stock_copy: 0,
                pose: Nest2dPose { x: f64::from(copy), y: 0.0, angle: 0.0, mirrored: false }, pinned: false,
            };
            CopyStateChange { key: placement.key(), expected: CopyState2d::Waiting, replacement: CopyState2d::Placed { placement } }
        }).collect();
        let mut batch = copy_state_batch(&head, changes);
        batch.packing_source = Some(packing_source(&head));
        let encoded = sheet_fill_operations(&head, vec![Nest2dMutation::ChangeCopyStates(batch)]).unwrap();
        assert!(encoded.len() as u64 >= fixture["minimumChunks"].as_u64().unwrap());
        assert!(encoded.iter().all(|op| op.len() as u64 <= fixture["eventLimit"].as_u64().unwrap()));
        let mut ops = encoded.iter().map(|bytes| Nest2dMutation::decode_op(bytes).unwrap()).collect::<Vec<_>>();
        assert!(!sheet_fill_conflicts(&head, &ops));
        let next = ops.iter().fold(head.clone(), |base, operation| protocol::apply_mutation(&base, operation).unwrap().0);
        assert_eq!(next.placements.len(), quantity as usize);
        let mut peer = head.clone();
        peer.rules.seed += 1;
        assert!(sheet_fill_conflicts(&peer, &ops));
        ops.swap(0, 1);
        assert!(sheet_fill_conflicts(&head, &ops));
    }

    #[test]
    fn curve_fill_publishes_only_layouts_that_keep_compatible_accepted_poses() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../⚙️engine/📏️linear/🧪️tests/warm-fill.json")).unwrap();
        let mut plan = Nest2dLinearSnapshot {
            priority: Default::default(),
            curve: vec![[0.0, 0.0], [fixture["oldLength"].as_f64().unwrap(), 0.0]],
            elements: fixture["sizes"].as_array().unwrap().iter().enumerate().map(|(copy, size)| Nest2dLinearElement {
                part_id: "beam".into(), copy: copy as u32, start: [0.0, 0.0],
                end: [size.as_f64().unwrap(), 0.0], pinned_distance: None,
            }).collect(),
            gap: 0.0,
        };
        let accepted = crate::inferences::linear::solve(&plan, &mut || false).unwrap().unwrap();
        let old_source = linear_source_identity(&plan);
        plan.curve[1][0] = fixture["newLength"].as_f64().unwrap();
        let mut document = Nest2dSnapshot::default();
        document.rules.linear = Some(plan.clone());
        document.linear_result = Some(Nest2dStoredLinearResult { run_id: "earlier".into(), source: old_source, result: accepted.clone() });
        let mut fill = linear_solver(&document, None, true).unwrap().unwrap();
        assert_eq!(fill.display_result().placements, accepted.placements);
        assert!(fill.result().placements.is_empty());
        assert!(fill.advance(plan.elements.len()));
        let staged = |result: &Nest2dLinearResult| {
            let mut emission = LinearEmission { run_id: "latest".into(), source: linear_source_identity(&plan), placement: 0, unplaced: 0, began: false, sealed: false };
            let mut ops = Vec::new();
            while let Some((operation, bytes)) = emission.next(&plan, result).unwrap() {
                assert_eq!(operation, Nest2dMutation::decode_op(&bytes).unwrap());
                ops.push(operation);
            }
            ops
        };
        let filled = staged(fill.result());
        assert!(!linear_publication_conflicts(&document, &filled));
        assert!(!curve_fill_conflicts(&document, &filled));
        let regular = crate::inferences::linear::solve(&plan, &mut || false).unwrap().unwrap();
        let moved = staged(&regular);
        assert!(!linear_publication_conflicts(&document, &moved));
        assert!(curve_fill_conflicts(&document, &moved));
        document.linear_result.as_mut().unwrap().result = regular;
        assert!(curve_fill_conflicts(&document, &filled));
    }

    #[test]
    fn ordinary_curve_adopts_a_new_durable_result_from_the_current_plan() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../⚙️engine/📏️linear/🧪️tests/warm-fill.json")).unwrap();
        let mut plan = Nest2dLinearSnapshot {
            curve: vec![[0.0, 0.0], [fixture["oldLength"].as_f64().unwrap(), 0.0]],
            elements: fixture["sizes"].as_array().unwrap().iter().enumerate().map(|(copy, size)| Nest2dLinearElement {
                part_id: "beam".into(), copy: copy as u32, start: [0.0, 0.0],
                end: [size.as_f64().unwrap(), 0.0], pinned_distance: None,
            }).collect(),
            priority: Default::default(), gap: 0.0,
        };
        let warm = crate::inferences::linear::solve(&plan, &mut || false).unwrap().unwrap();
        let old_source = linear_source_identity(&plan);
        plan.curve[1][0] = fixture["newLength"].as_f64().unwrap();
        let mut child = LinearSolve::with_warm(&plan, &warm.placements).unwrap();
        assert!(child.advance(plan.elements.len()));
        let mut document = Nest2dSnapshot::default();
        document.rules.linear = Some(plan.clone());
        let identity = |revision| ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [revision; 32]);
        let mut job = Nest2dNestRunJob::new(identity(0), Arc::new(document.clone()), ToolRunJobPort::default(), &[]);
        finish_linear_preparation(&mut job);
        let rebind = |job: &mut Nest2dNestRunJob, revision, head| {
            <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::rebind(job, identity(revision), Arc::new(head))
        };
        let stored = |run_id: &str, source: String| Nest2dStoredLinearResult { run_id: run_id.into(), source, result: child.result().clone() };
        document.linear_result = Some(stored("stale", old_source));
        rebind(&mut job, 1, document.clone());
        finish_linear_preparation(&mut job);
        assert!(job.view().linear.unwrap().placements.is_empty());
        document.linear_result = Some(stored("filled", linear_source_identity(&plan)));
        rebind(&mut job, 2, document.clone());
        finish_linear_preparation(&mut job);
        assert_eq!(job.writer.identity(), identity(2));
        assert_eq!(job.view().linear.unwrap().placements, child.result().placements);
        document.linear_result = None;
        rebind(&mut job, 3, document);
        finish_linear_preparation(&mut job);
        assert!(job.view().linear.unwrap().placements.is_empty());
    }

    #[test]
    fn sheet_job_announces_retained_preparation_and_blocks_acceptance() {
        let document = Arc::new(crate::examples::cabinet_panels::document());
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [0; 32]);
        let mut job = Nest2dNestRunJob::new(identity, document, ToolRunJobPort::default(), &[]);
        assert_eq!(job.view().phase, "preparing");
        assert!(<Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::restating(&job));
        job.session.step(&mut || true);
        assert_eq!(job.view().work_units, 1);
        assert_eq!(job.view().phase, "preparing");
    }

    #[test]
    fn linear_progress_publishes_bounded_snapshots_and_preserves_unrelated_rebinds() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧬️schema/💡️inferences/📏️linear/🧪️tests/linear-progress.json")).unwrap();
        let quantity = fixture["quantity"].as_u64().unwrap() as usize;
        let mut next = 0;
        let mut publications = 0;
        for completed in (QUANTA_PER_TICK as usize..=quantity).step_by(QUANTA_PER_TICK as usize) {
            if completed >= next || completed == quantity {
                publications += 1;
                next = next_linear_preview(completed);
            }
        }
        assert!(publications < fixture["maxPublications"].as_u64().unwrap() as usize);
        let mut document = Nest2dSnapshot::default();
        document.rules.linear = Some(Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [10.0, 0.0]], elements: (0..20).map(|copy| Nest2dLinearElement { part_id: "beam".into(), copy, start: [0.0, 0.0], end: [1.0, 0.0], pinned_distance: None }).collect(), gap: 0.0 });
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [0; 32]);
        let mut job = Nest2dNestRunJob::new(identity, Arc::new(document.clone()), ToolRunJobPort::default(), &[]);
        finish_linear_preparation(&mut job);
        job.linear.as_mut().unwrap().as_mut().unwrap().advance(8);
        document.rules.work_limit = Some(42);
        let next = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [1; 32]);
        <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::rebind(&mut job, next, Arc::new(document.clone()));
        assert_eq!(job.view().work_units, 8);
        let expected = document.rules.linear.take().unwrap();
        let mut replacement = expected.clone();
        replacement.curve[1][0] = 4.0;
        let held = Nest2dMutation::ChangeLinear(crate::mutations::change_linear::ChangeLinear { expected, replacement });
        <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::hold(&mut job, &[&held]);
        assert_eq!(job.view().work_units, 0);
        finish_linear_preparation(&mut job);
        assert!(job.linear.as_mut().unwrap().as_mut().unwrap().advance(20));
        assert_eq!((job.view().placed, job.view().unplaced), (4, 16));
        <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::hold(&mut job, &[]);
        assert_eq!(job.view().work_units, 0);
        finish_linear_preparation(&mut job);
        assert!(job.linear.as_mut().unwrap().as_mut().unwrap().advance(20));
        assert_eq!((job.view().placed, job.view().unplaced), (10, 10));
    }

    #[test]
    fn sheet_view_never_labels_unapplied_rows_with_the_next_revision() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/sheet-rebind-preview.json")).unwrap();
        let byte = |field: &str| u8::try_from(fixture[field].as_u64().unwrap()).unwrap();
        let revision = |field| [byte(field); 32];
        let run = ToolRunId { app_instance_id: 1, run: 1 };
        let mut document = crate::examples::cabinet_panels::document();
        let old_stock = document.stock[0].id.clone();
        let warm = Nest2dPlacement {
            part_id: document.parts[0].id.clone(), copy: u32::from(byte("partCopy")), stock_id: old_stock.clone(),
            stock_copy: u32::from(byte("stockCopy")), pinned: false,
            pose: crate::schema::snapshot::Nest2dPose { x: fixture["position"][0].as_f64().unwrap(), y: fixture["position"][1].as_f64().unwrap(), ..Default::default() },
        };
        let mut retained_stock = document.stock[0].clone();
        retained_stock.id = "sheet-kept".into();
        let authored = Nest2dPlacement {
            part_id: document.parts[1].id.clone(), stock_id: retained_stock.id.clone(), pinned: true,
            ..warm.clone()
        };
        document.stock.push(retained_stock);
        document.placements = vec![authored.clone()];
        let mut job = Nest2dNestRunJob::new(
            ToolRunIdentity::new(run, revision("previousRevisionByte")), Arc::new(document.clone()),
            ToolRunJobPort::default(), &[Nest2dMutation::SetPlacements(SetPlacements { placements: vec![warm] })],
        );
        assert!(job.view().live.iter().any(|row| row.stock_id == old_stock));
        document.stock.remove(0);
        document.placements.retain(|row| row.stock_id != old_stock);
        let next = ToolRunIdentity::new(run, revision("nextRevisionByte"));
        <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::rebind(&mut job, next, Arc::new(document));
        let waiting = job.view();
        assert_eq!(waiting.source_revision, Some(revision("nextRevisionByte")));
        assert_eq!(waiting.phase, "preparing");
        assert!(waiting.live.is_empty() && waiting.best.is_empty());
        job.publish();
        assert_eq!(job.writer.provisional_len(), 0);
        assert!(job.restate);
        assert!(<Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::restating(&job));
        job.flush_stock_rebind();
        job.session.step(&mut || true);
        assert!(job.view().live.iter().all(|row| row.stock_id != old_stock));
        assert!(job.view().live.contains(&authored));
    }

    #[test]
    fn held_stock_retargets_the_session_and_retracts_on_cancel() {
        let mut document = crate::examples::cabinet_panels::document();
        let initial = Nest2dRectangle { width: 1000.0, height: 900.0 };
        let rectangle = Nest2dRectangle { width: 1250.0, height: 900.0 };
        document.stock[0].outline = Nest2dStockOutline::Rectangle(initial.clone());
        let target = document.stock[0].id.clone();
        let base = Arc::new(document);
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [0; 32]);
        let mut job = Nest2dNestRunJob::new(identity, base.clone(), ToolRunJobPort::default(), &[]);
        let earlier = Nest2dMutation::ResizeStock(ResizeStock { id: target.clone(), expected: initial.clone(), rectangle: Nest2dRectangle { width: 1100.0, height: 900.0 } });
        let taller = Nest2dMutation::ResizeStock(ResizeStock {
            id: target.clone(), expected: initial.clone(), rectangle: Nest2dRectangle { width: 1000.0, height: 1100.0 },
        });
        let resize = Nest2dMutation::ResizeStock(ResizeStock { id: target, expected: initial.clone(), rectangle: rectangle.clone() });
        let hold = |job: &mut Nest2dNestRunJob, mutations: &[&Nest2dMutation]| {
            <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::hold(job, mutations);
            job.flush_stock_rebind();
            job.session.step(&mut || true);
        };
        <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::hold(&mut job, &[&earlier]);
        <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::hold(&mut job, &[&resize]);
        assert!(job.stock_rebind);
        assert!(!job.session.has_pending_base());
        assert!(<Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::restating(&job));
        hold(&mut job, &[&resize]);
        assert_eq!(job.session.base().stock[0].outline, Nest2dStockOutline::Rectangle(rectangle));
        assert_eq!(job.head.stock[0].outline, Nest2dStockOutline::Rectangle(initial));
        hold(&mut job, &[&earlier, &resize, &taller]);
        assert_eq!(job.session.base().stock[0].outline, Nest2dStockOutline::Rectangle(Nest2dRectangle { width: 1250.0, height: 1100.0 }));
        hold(&mut job, &[&taller]);
        assert_eq!(job.session.base().stock[0].outline, Nest2dStockOutline::Rectangle(Nest2dRectangle { width: 1000.0, height: 1100.0 }));
        job.publish();
        assert_eq!(job.writer.provisional_len(), 0);
        hold(&mut job, &[]);
        assert!(Arc::ptr_eq(job.session.base(), &base));
    }

    #[test]
    fn held_rows_invalidate_an_undelivered_preview_and_its_remainder() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️publication-hold.json")).unwrap();
        let base = Arc::new(crate::examples::cabinet_panels::document());
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [0; 32]);
        let mut job = Nest2dNestRunJob::new(identity, base, ToolRunJobPort::default(), &[]);
        let queued = &fixture["queued"];
        job.chunks = std::iter::repeat_with(|| (ToolRunPayloadUpdate::Replace, vec![1])).take(queued["chunks"].as_u64().unwrap() as usize).collect();
        job.operations = std::iter::repeat_with(|| vec![1]).take(queued["operations"].as_u64().unwrap() as usize).collect();
        job.owed = queued["owed"].as_bool().unwrap();
        job.replacing = queued["replacing"].as_bool().unwrap();
        job.outbox = Some(Outbox::new(JobPublicationKind::Preview, vec![1]));
        let held = semio_framework_pack_json::from_json_str(&fixture["held"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let movement = Nest2dMutation::MovePlacements(MovePlacements { placements: vec![held] });
        <Nest2dNestRunJob as ToolRunRetargetableJob<(), Nest2dSnapshot, Nest2dMutation>>::hold(&mut job, &[&movement]);
        let after = &fixture["afterHold"];
        assert_eq!(job.chunks.len() as u64, after["chunks"].as_u64().unwrap());
        assert_eq!(job.operations.len() as u64, after["operations"].as_u64().unwrap());
        assert_eq!(job.owed, after["owed"].as_bool().unwrap());
        assert_eq!(job.replacing, after["replacing"].as_bool().unwrap());
        assert_eq!(job.restate, after["restate"].as_bool().unwrap());
        assert_eq!(job.restating, after["restating"].as_bool().unwrap());
        assert_eq!(job.outbox.as_ref().unwrap().spent(), after["discardUndelivered"].as_bool().unwrap());
        assert!(job.session.has_input());
    }
}
