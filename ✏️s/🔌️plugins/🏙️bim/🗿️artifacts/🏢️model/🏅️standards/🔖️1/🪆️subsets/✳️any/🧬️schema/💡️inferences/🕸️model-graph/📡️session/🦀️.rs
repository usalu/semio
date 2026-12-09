//! 📡️ `ModelInferenceSession`: the ONE inference path of editor, viewer, imports and exports. It holds the enabled `InferenceCache`, the last node values and the `ModelInference` projected from
//! them. A reference run is stepped and cancellable: [`ModelInferenceSession::begin`] opens a [`SessionRun`], [`ModelInferenceSession::step_cold`] spends a fuel budget of node computes
//! and reports a monotonic progress fraction, [`SessionRun::cancel`] stops it and [`ModelInferenceSession::finish_cold`] adopts a finished run. A cancelled or failed
//! run changes nothing the consumers read (the held inference stays the last complete one) but every node it finished stays in the cache, so the next run only computes what is left.
//! `update`/`refresh`/`sync` are the same run driven to the end; faults are values (`try_*` returns them, the plain calls keep the last inference and report the fault).

use crate::standards::v1::subsets::any::schema::inferences::model_graph::compute::take_computed;
use crate::standards::v1::subsets::any::schema::inferences::model_graph::projection::{apply, project, rebuild_diagnostics, retract};
use crate::standards::v1::subsets::any::schema::inferences::model_graph::{kinds, ModelGraph, ModelNode, ModelValue, READS};
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use crate::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use protocol::{ColdMutationDiff, DiffRegions, FieldChange, FieldDelta, FieldUpdate, InferenceCache, InferenceCacheConfig, InferenceError, InferenceFault, InferenceSession, InferenceWorkFailure, TouchedPaths};
use protocol::os_inference::step_field_cold;
use std::collections::BTreeMap;

/// 📊️ What the last run did: the proof an edit recomputed only what it touched.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[derive(semio_framework_value::RetireOwned)]
pub struct UpdateReport {
    pub gated: bool,
    pub cancelled: bool,
    pub fault: Option<InferenceError>,
    pub nodes: usize,
    pub computed: usize,
    pub reused: usize,
    pub carried: usize,
    pub confirmed: usize,
    pub computed_by_kind: BTreeMap<&'static str, usize>,
    pub compared: usize,
    pub cloned: usize,
}

/// 🪪️ The identity of the document revision a snapshot is the committed state of: two syncs with the same stamp are the same snapshot without looking at it. Callers that cannot name a revision sync unstamped and are compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct SnapshotStamp(pub [u8; 32]);

/// 📈️ Where a run stands: finished nodes of the plan and a fraction that never decreases.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RunProgress {
    pub completed: usize,
    pub total: usize,
    pub fraction: f32,
    pub done: bool,
}

struct Everything;

impl DiffRegions for Everything {
    fn touches(&self) -> TouchedPaths {
        TouchedPaths::new(READS.iter().copied())
    }
}

struct Touches(TouchedPaths);

impl DiffRegions for Touches {
    fn touches(&self) -> TouchedPaths {
        self.0.clone()
    }
}

/// ⏩️ Graph nodes one funded step may finish.
pub const FUNDED_STEP_NODES: usize = 256;

type Update = FieldUpdate<ModelNode, ModelValue>;
type Delta = FieldDelta<ModelNode, ModelValue>;

/// 🧷️ One resumable update of a session: the engine update (the held node values with their dependency links, moved into the run while it walks the plan, carrying every node the diff and its parents did not move) and the counters of what it
/// computed. It borrows nothing, so a job can hold it across steps.
pub struct SessionRun {
    pub(crate) instance_access:semio_plugin::ArtifactInferenceSessionAccess<ModelInferenceSession>,
    touches: Touches,
    update: Option<Update>,
    cancelled: bool,
    gated: bool,
    fault: Option<InferenceError>,
    failed:bool,
    computed_by_kind: BTreeMap<&'static str, usize>,
    epoch: u64,
    stamp: Option<SnapshotStamp>,
    held: bool,
    changed: bool,
    compared: usize,
}

impl SessionRun {
    fn new(gated: bool, touches: TouchedPaths, epoch: u64) -> Self {
        Self { instance_access:Default::default(),touches: Touches(touches), update: None, cancelled: false, gated, fault: None,failed:false, computed_by_kind: BTreeMap::new(), epoch, stamp: None, held: false, changed: true, compared: 0 }
    }

    fn spent(epoch: u64) -> Self {
        Self { cancelled: true, failed: true, ..Self::new(false, TouchedPaths::default(), epoch) }
    }

    /// 🛑️ Stops the run: later steps refuse with `InferenceError::Cancelled`; the nodes finished so far stay in the session's cache.
    pub fn cancel(&mut self) {
        self.cancelled = true;
        if let Some(update) = self.update.as_mut() {
            update.cancel();
        }
    }

    /// 🛑️ Whether the run was cancelled.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled
    }

    /// 🧮️ The nodes this run finished (computed, served by the cache, confirmed or carried).
    pub fn finished(&self) -> usize {
        self.update.as_ref().map_or(0, Update::completed)
    }

    /// 📈️ Where the run stands.
    pub fn progress(&self) -> RunProgress {
        if self.gated {
            return RunProgress { completed: 0, total: 0, fraction: 1.0, done: true };
        }
        match self.update.as_ref() {
            None => RunProgress::default(),
            Some(update) => {
                let done = update.is_done();
                RunProgress { completed: update.completed(), total: update.total(), fraction: if done { 1.0 } else { update.fraction() }, done }
            }
        }
    }
}

/// 🧠️ The inference state of one open document.
#[derive(semio_framework_value::RetireOwned)]
pub struct ModelInferenceSession {
    cache: InferenceCache,
    engine: InferenceSession,
    nodes: usize,
    inference: ModelInference,
    report: UpdateReport,
    previous: Option<ModelSnapshot>,
    settled: Option<SnapshotStamp>,
    rendered_revision: Option<[u8; 32]>,
    pending: Option<ModelDiff>,
    stale: bool,
    epoch: u64,
}

impl Default for ModelInferenceSession {
    fn default() -> Self {
        Self::new()
    }
}

impl ModelInferenceSession {
    /// 🎟️ Admits the defining empty typed session without retained container allocation.
    pub fn new_funded(cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<Self>,semio_framework_job::OriginalTurnFailure>{
        cx.original_source_parent()?;
        let grant=cx.retained_grant();
        if cx.is_cancelled()||cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(None)}
        cx.consume_fuel(1);cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress{copied_items:1,..Default::default()})?;
        Ok(Some(Self::new()))
    }
    /// 🆕️ A session with an enabled cache of 256 MiB.
    pub fn new() -> Self {
        Self::with_cache_budget(256 * 1024 * 1024)
    }

    /// 🆕️ A session whose cache holds at most `bytes`; evicted nodes are recomputed, never wrong.
    pub fn with_cache_budget(bytes: usize) -> Self {
        let cache = ::semio_framework_async::poll::resolve_ready(InferenceCache::new(InferenceCacheConfig { enabled: true, budget_bytes: bytes, ..InferenceCacheConfig::default() }));
        let engine = ::semio_framework_async::poll::resolve_ready(InferenceSession::new());
        Self { cache, engine, nodes: 0, inference: ModelInference::default(), report: UpdateReport::default(), previous: None, settled: None, rendered_revision: None, pending: None, stale: false, epoch: 0 }
    }

    /// 💡️ What the last complete run produced (the default inference before the first).
    pub fn inference(&self) -> &ModelInference {
        &self.inference
    }

    /// 📊️ What the last run did, finished or not.
    pub fn report(&self) -> &UpdateReport {
        &self.report
    }

    pub(super) fn record_rendered_revision(&mut self, revision: [u8; 32]) {
        self.rendered_revision = Some(revision);
    }

    pub(super) fn has_rendered_revision(&self, revision: [u8; 32]) -> bool {
        !self.stale && self.rendered_revision == Some(revision)
    }

    /// 📝️ Adds the concrete diff of mutations emitted since the last run to the pending sum that [`sync`](Self::sync) trusts, and carries the held snapshot to what the diff leads to in place (the cost of the diff, never a clone), so the next sync verifies against it.
    pub fn record(&mut self, diff: ModelDiff) {
        if let Some(previous) = self.previous.as_mut() {
            if protocol::apply_diff_cold_into(&diff, previous).is_err() {
                if let Some(broken) = self.previous.take() {
                    <ModelDiff as protocol::MutationDiff<ModelSnapshot>>::retire_projection(broken);
                }
            }
        }
        match self.pending.as_mut() {
            Some(pending) => pending.absorb(diff),
            None => self.pending = Some(diff),
        }
    }

    /// 🚪️ Opens a run whose diff is `diff`: a diff that touches none of the graph's reads on a settled session is gated, the stored result stands and the plan is not walked.
    pub fn begin(&self, diff: &impl DiffRegions) -> SessionRun {
        take_computed();
        let touches = diff.touches();
        SessionRun::new(!self.stale && self.nodes > 0 && !touches.intersects_any(READS), touches, self.epoch)
    }

    /// 🚪️ Opens a run that always walks the plan, so it is correct without any diff (the cache keeps it incremental).
    pub fn begin_full(&self) -> SessionRun {
        self.begin(&Everything)
    }

    /// 🚪️ Opens the run that brings the session to `snapshot` from the diffs [`record`](Self::record)ed since the last run, for a snapshot nobody can name a revision of: the held snapshot (which already carries the recorded diffs) is compared once, equal
    /// means gated or the recorded diff, any other change (undo, a peer's edit, a load, a cancelled run) walks the plan.
    pub fn begin_sync(&mut self, snapshot: &ModelSnapshot) -> SessionRun {
        self.begin_sync_at(None, snapshot)
    }

    /// 🚪️ [`begin_sync`](Self::begin_sync) for the committed snapshot of revision `stamp`: the revision the session settled at is answered without looking at the snapshot (no compare, no clone, the recorded diffs stay for the commit that follows).
    pub fn begin_sync_at(&mut self, stamp: Option<SnapshotStamp>, snapshot: &ModelSnapshot) -> SessionRun {
        if !self.stale && self.nodes > 0 && stamp.is_some() && stamp == self.settled {
            let mut run = self.begin(&ModelDiff::default());
            run.stamp = stamp;
            run.held = true;
            run.changed = false;
            return run;
        }
        let pending = self.pending.take();
        let (mut run, compared, held, changed) = match self.previous.as_ref() {
            Some(previous) if !self.stale && previous == snapshot => {
                let changed = pending.is_some();
                (self.begin(&pending.unwrap_or_default()), 1, true, changed)
            }
            Some(_) if !self.stale => (self.begin_full(), 1, false, true),
            _ => (self.begin_full(), 0, false, true),
        };
        run.stamp = stamp;
        run.compared = compared;
        run.held = held;
        run.changed = changed;
        run
    }

    /// 🎟️ Admits the original run: the revision the session settled at is gated, any other walks the whole plan (a stepped, cancellable walk; the unbounded snapshot compare of the cold path is never paid under a funded caller).
    pub fn begin_sync_funded(&mut self,stamp:Option<SnapshotStamp>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<SessionRun>,InferenceWorkFailure>{
        cx.original_source_parent()?;
        let grant=cx.retained_grant();
        if cx.is_cancelled()||cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(None)}
        cx.consume_fuel(1);cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress{copied_items:1,..Default::default()})?;
        if !self.stale&&self.nodes>0&&stamp.is_some()&&stamp==self.settled{
            let mut run=self.begin(&ModelDiff::default());
            run.stamp=stamp;run.held=true;run.changed=false;
            return Ok(Some(run))
        }
        self.pending=None;
        let mut run=self.begin_full();
        run.stamp=stamp;
        Ok(Some(run))
    }

    /// 🎟️ Drives the funded run by at most [`FUNDED_STEP_NODES`] node computes and the fuel the caller has left, charging what it finished; a cancelled caller cancels the run, a refused step is handed over once.
    pub fn step(&mut self,run:&mut SessionRun,snapshot:&ModelSnapshot,cx:&mut semio_framework_job::StepContext<'_>)->Result<RunProgress,InferenceWorkFailure> {
        if run.failed{return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original model graph already handed its complete failure to the caller").into())}
        if run.gated {
            return Ok(run.progress());
        }
        if run.cancelled||cx.is_cancelled(){run.cancel();return Err(InferenceError::Cancelled.into())}
        cx.original_source_parent()?;
        let fuel=usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(FUNDED_STEP_NODES);
        if cx.should_yield()||fuel==0{return Ok(run.progress())}
        let before=run.finished();
        match self.step_cold(run,snapshot,fuel){
            Ok(progress)=>{cx.consume_fuel(progress.completed.saturating_sub(before).max(1) as u64);Ok(progress)}
            Err(error)=>{run.failed=true;Err(error.into())}
        }
    }

    /// ⏩️ Advances an unpublished reference run by up to `fuel` uncached node computations.
    pub fn step_cold(&mut self, run: &mut SessionRun, snapshot: &ModelSnapshot, fuel: usize) -> Result<RunProgress, InferenceError> {
        if run.cancelled || run.epoch != self.epoch {
            return Err(InferenceError::Cancelled);
        }
        if run.gated {
            return Ok(run.progress());
        }
        let update = run.update.get_or_insert_with(|| self.engine.begin_update::<ModelSnapshot, ModelGraph<{ kinds::ALL }>, _>(&run.touches, self.cache.enabled()));
        let outcome = step_field_cold::<ModelSnapshot, ModelGraph<{ kinds::ALL }>>(snapshot, &mut self.cache, update, fuel);
        for (kind, count) in take_computed() {
            *run.computed_by_kind.entry(kind).or_insert(0) += count;
        }
        match outcome {
            Ok(_) => Ok(run.progress()),
            Err(InferenceWorkFailure::Driver(error)) => {
                run.fault = Some(error.clone());
                Err(error)
            }
            Err(_) => unreachable!("reference inference does not invoke an original caller producer"),
        }
    }

    /// 🏁️ Ends a funded `run`: a finished run is adopted and the held inference moves to `snapshot`; a cancelled or failed run changes nothing the consumers read and the nodes it finished stay cached. The run is spent either way.
    pub fn finish(&mut self,run:&mut SessionRun,snapshot:&ModelSnapshot,cx:&mut semio_framework_job::StepContext<'_>)->Result<&ModelInference,InferenceWorkFailure>{
        cx.original_source_parent()?;
        if cx.is_cancelled(){run.cancel();}
        let ended=std::mem::replace(run,SessionRun::spent(self.epoch));
        self.finish_cold(ended,snapshot).map_err(InferenceWorkFailure::from)
    }

    /// 🏁️ Publishes a completed reference run while retaining the last complete inference on cancellation.
    pub fn finish_cold(&mut self, run: SessionRun, snapshot: &ModelSnapshot) -> Result<&ModelInference, InferenceError> {
        let SessionRun { update, cancelled, gated, fault, computed_by_kind, epoch, stamp, held, changed, compared, .. } = run;
        let computed: usize = computed_by_kind.values().sum();
        if epoch != self.epoch {
            return Ok(&self.inference);
        }
        let ended = if cancelled {
            Some(InferenceError::Cancelled)
        } else if gated || update.as_ref().is_some_and(Update::is_done) {
            None
        } else {
            Some(fault.unwrap_or_else(|| InferenceError::Compute { key: "model-graph".into(), fault: InferenceFault::new("model-session-unfinished", "the run was finished before it was done") }))
        };
        if let Some(error) = ended {
            if update.is_some() {
                self.stale = true;
                self.engine = ::semio_framework_async::poll::resolve_ready(InferenceSession::new());
            }
            self.report = UpdateReport { cancelled: matches!(error, InferenceError::Cancelled), fault: Some(error.clone()), nodes: self.nodes, computed, reused: update.as_ref().map_or(0, Update::completed).saturating_sub(computed), computed_by_kind, compared, ..UpdateReport::default() };
            return Err(error);
        }
        if !gated {
            self.epoch += 1;
        }
        let delta = update.map(|update| self.engine.finish_update(update)).filter(|delta| !delta.gated);
        let (carried, confirmed) = delta.as_ref().map_or((0, 0), |delta| (delta.carried, delta.confirmed));
        if let Some(delta) = delta {
            self.adopt(delta);
        }
        let mut cloned = 0;
        if !held {
            self.previous = Some(snapshot.clone());
            cloned = 1;
        }
        if changed || !gated {
            self.rendered_revision = None;
        }
        self.settled = stamp.or(if changed { None } else { self.settled });
        self.stale = false;
        self.report = UpdateReport { gated, cancelled: false, fault: None, nodes: self.nodes, computed, reused: self.nodes.saturating_sub(computed), carried, confirmed, computed_by_kind, compared, cloned };
        Ok(&self.inference)
    }

    /// 🔁️ Brings the held inference up to `snapshot`, which `diff` produced from the snapshot of the previous run, driving the run to the end.
    pub fn try_update(&mut self, snapshot: &ModelSnapshot, diff: &ModelDiff) -> Result<&ModelInference, InferenceError> {
        let run = self.begin(diff);
        self.complete(run, snapshot)
    }

    /// 🔁️ The same without a diff: always walks the plan, so it is always correct.
    pub fn try_refresh(&mut self, snapshot: &ModelSnapshot) -> Result<&ModelInference, InferenceError> {
        let run = self.begin_full();
        self.complete(run, snapshot)
    }

    /// 🔁️ The same from the recorded diffs (see [`begin_sync`](Self::begin_sync)).
    pub fn try_sync(&mut self, snapshot: &ModelSnapshot) -> Result<&ModelInference, InferenceError> {
        let run = self.begin_sync(snapshot);
        self.complete(run, snapshot)
    }

    /// 🔁️ The same for the committed snapshot of revision `stamp` (see [`begin_sync_at`](Self::begin_sync_at)).
    pub fn try_sync_at(&mut self, stamp: Option<SnapshotStamp>, snapshot: &ModelSnapshot) -> Result<&ModelInference, InferenceError> {
        let run = self.begin_sync_at(stamp, snapshot);
        self.complete(run, snapshot)
    }

    /// 🔁️ [`try_update`](Self::try_update) that keeps the last complete inference when the run fails; the fault is in [`report`](Self::report).
    pub fn update(&mut self, snapshot: &ModelSnapshot, diff: &ModelDiff) -> &ModelInference {
        let _ = self.try_update(snapshot, diff);
        &self.inference
    }

    /// 🔁️ [`try_refresh`](Self::try_refresh) that keeps the last complete inference when the run fails; the fault is in [`report`](Self::report).
    pub fn refresh(&mut self, snapshot: &ModelSnapshot) -> &ModelInference {
        let _ = self.try_refresh(snapshot);
        &self.inference
    }

    /// 🔁️ [`try_sync`](Self::try_sync) that keeps the last complete inference when the run fails; the fault is in [`report`](Self::report).
    pub fn sync(&mut self, snapshot: &ModelSnapshot) -> &ModelInference {
        let _ = self.try_sync(snapshot);
        &self.inference
    }

    /// 🔭️ The kinds `WANT` selects of a model that is not the document (a probe), over this session's cache; the held state is untouched.
    pub fn probe<const WANT: u64>(&mut self, snapshot: &ModelSnapshot) -> Result<ModelInference, InferenceError> {
        protocol::try_infer_field::<ModelSnapshot, ModelGraph<WANT>>(snapshot, Some(&mut self.cache)).map(project)
    }

    /// 🎛️ Lets the original IO caller inspect cancellation between slices of a selective reference probe.
    pub fn probe_checked<const WANT: u64, E>(&mut self, snapshot: &ModelSnapshot, mut checkpoint: impl FnMut() -> Result<(), E>) -> Result<Result<ModelInference, InferenceError>, E> {
        let mut update = self.engine.begin_update::<ModelSnapshot, ModelGraph<WANT>, _>(&Everything, self.cache.enabled());
        loop {
            checkpoint()?;
            match step_field_cold::<ModelSnapshot, ModelGraph<WANT>>(snapshot, &mut self.cache, &mut update, 16) {
                Ok(report) if report.done => {
                    checkpoint()?;
                    return Ok(Ok(project(update.values().clone())));
                }
                Ok(_) => (),
                Err(InferenceWorkFailure::Driver(error)) => return Ok(Err(error)),
                Err(_) => unreachable!("reference inference does not invoke an original caller producer"),
            }
        }
    }

    fn complete(&mut self,mut run:SessionRun,snapshot:&ModelSnapshot)->Result<&ModelInference,InferenceError>{
        let _ = self.step_cold(&mut run, snapshot, usize::MAX);
        self.finish_cold(run,snapshot)
    }

    fn adopt(&mut self, delta: Delta) {
        let Some(values) = self.engine.field_values::<ModelSnapshot, ModelGraph<{ kinds::ALL }>>() else { return };
        self.nodes = values.len();
        if self.stale || self.previous.is_none() {
            self.inference = project(values.clone());
            return;
        }
        let mut diagnostics_moved = false;
        for FieldChange { key, old } in delta.changes {
            let Some(value) = values.get(&key) else {
                diagnostics_moved |= matches!(key, ModelNode::Diagnostics(_));
                if let Some(old) = old {
                    retract(&mut self.inference, &old);
                }
                continue;
            };
            if old.as_ref().is_some_and(|old| old.same(value)) {
                continue;
            }
            if let Some(old) = old.filter(|_| matches!(key, ModelNode::Room(_))) {
                retract(&mut self.inference, &old);
            }
            diagnostics_moved |= matches!(key, ModelNode::Diagnostics(_));
            apply(&mut self.inference, value.clone());
        }
        if diagnostics_moved {
            self.inference.diagnostics = rebuild_diagnostics(values.values());
        }
    }
}


