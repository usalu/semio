//! 📡️ `ModelInferenceSession`: the ONE inference path of editor, viewer, imports and exports. It holds the enabled `InferenceCache`, the last node values and the `ModelInference` projected from
//! them. A reference run is stepped and cancellable: [`ModelInferenceSession::begin`] opens a [`SessionRun`], [`ModelInferenceSession::step_cold`] spends a fuel budget of node computes
//! and reports a monotonic progress fraction, [`SessionRun::cancel`] stops it and [`ModelInferenceSession::finish_cold`] adopts a finished run. A cancelled or failed
//! run changes nothing the consumers read (the held inference stays the last complete one) but every node it finished stays in the cache, so the next run only computes what is left.
//! `update`/`refresh`/`sync` are the same run driven to the end; faults are values (`try_*` returns them, the plain calls keep the last inference and report the fault).
//!
//! A consumer that shows something does not wait for the rest: [`ModelInferenceSession::try_toward`] brings only what a [`Demand`] names (and its ancestors) up to the snapshot and leaves the run **open**. While it is open
//! [`ModelInferenceSession::open_progress`] answers how far it is, so counts read "checking…" instead of an old number; [`ModelInferenceSession::step_background`] finishes it in bounded slices under a job, and every
//! full run ([`try_sync`](ModelInferenceSession::try_sync), an [`Analysis`](super::instance::Analysis), an export) finishes it before it answers.

use crate::standards::v1::subsets::any::schema::inferences::model_graph::compute::take_computed;
use crate::standards::v1::subsets::any::schema::inferences::model_graph::projection::{apply, project, rebuild_diagnostics, retract};
use crate::standards::v1::subsets::any::schema::inferences::model_graph::{kinds, Data, ModelGraph, ModelNode, ModelValue, NodeKind, READS};
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::{touched_between, ModelDiff};
use crate::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use protocol::{ColdMutationDiff, DiffRegions, FieldChange, FieldDelta, FieldUpdate, InferenceCache, InferenceCacheConfig, InferenceError, InferenceFault, InferenceSession, InferenceWorkFailure, InferredField, TouchedPaths};
use protocol::os_inference::step_field_cold;
use semio_s_artifact_bim_model_spaces::standards::v1::subsets::any::schema::inferences::spaces::StoreyRooms;
use std::collections::{BTreeMap, BTreeSet, HashSet};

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
#[derive(Clone, Copy, Debug, Default, PartialEq, semio_framework_value::RetireOwned)]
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

/// ⏲️ Node computes a background slice spends at least; a later slice spends a quarter of what the run holds, at most [`FUNDED_STEP_NODES`], so walking the held nodes again never outweighs computing and their number stays small.
pub const BACKGROUND_STEP_NODES: usize = 32;

/// 🎯️ What a consumer shows now: whole kinds (a mask of [`kinds`]) and single nodes (the drawing of the one view a window shows).
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct Demand {
    pub kinds: u64,
    pub nodes: BTreeSet<ModelNode>,
}

impl Demand {
    /// 🧩️ Every node of the kinds in `kinds`.
    pub fn of(kinds: u64) -> Self {
        Self { kinds, nodes: BTreeSet::new() }
    }

    /// 🚨️ What the checks and counts read: everything but the drawings, sheets and tables, which are brought up when a window shows them or a file needs them.
    pub fn checks() -> Self {
        Self::of(kinds::ALL & !(kinds::PLANS | kinds::VIEWS | kinds::SHEETS | kinds::SCHEDULES))
    }

    /// ♾️ Everything: what a file or an acceptance check waits for.
    pub fn all() -> Self {
        Self::of(kinds::ALL)
    }

    /// 🗺️ The plan window: the drawing of its view, the plan of its storey (snapping) and what its handles and rooms stand on.
    pub fn plan(view: &str, storey: &str) -> Self {
        Self::of(kinds::LEVELS | kinds::LAYOUTS | kinds::CURTAINS | kinds::FRAMES | kinds::ROOMS | kinds::OPTIONS).with(ModelNode::View(view.into())).with(ModelNode::Plan(storey.into()))
    }

    /// ✂️ The section window: the drawing of its view and what its handles stand on.
    pub fn section(view: &str) -> Self {
        Self::of(kinds::LEVELS | kinds::LAYOUTS | kinds::CURTAINS | kinds::FRAMES | kinds::OPTIONS).with(ModelNode::View(view.into()))
    }

    /// 🌐️ The 3D window: the solids and their visibility, plus the overlays that are switched on.
    pub fn world(structure: bool, envelope: bool) -> Self {
        let solids = kinds::LEVELS | kinds::LAYOUTS | kinds::CURTAINS | kinds::FRAMES | kinds::SOLIDS | kinds::PHASES | kinds::OPTIONS;
        Self::of(solids | if structure { kinds::STRUCTURE } else { 0 } | if envelope { NodeKind::Envelope.bit() } else { 0 })
    }

    /// 📋️ The schedule window: one table, or all of them for the list.
    pub fn schedule(id: Option<&str>) -> Self {
        match id {
            Some(id) => Self::default().with(ModelNode::Schedule(id.into())),
            None => Self::of(kinds::SCHEDULES),
        }
    }

    /// 📄️ The sheet window: the layout of its sheet and the views placed on it.
    pub fn sheet(id: &str) -> Self {
        Self::default().with(ModelNode::Sheet(id.into()))
    }

    /// 🔍️ What the fields of the one element `id` show without the checks of the whole model: its own layouts, quantities and properties, and those of what it is drawn or placed on.
    pub fn element(snapshot: &ModelSnapshot, id: &str) -> Self {
        let own: [fn(String) -> ModelNode; 12] = [ModelNode::Storey, ModelNode::WallLayout, ModelNode::CurtainLayout, ModelNode::OpeningFrame, ModelNode::StairRun, ModelNode::RampRun, ModelNode::Quantity, ModelNode::Properties, ModelNode::Zone, ModelNode::Scheme, ModelNode::Sheet, ModelNode::Family];
        let drawn_on = snapshot.dimensions.get(id).map(|row| &row.on).or_else(|| snapshot.tags.get(id).map(|row| &row.on)).and_then(|on| on.storey()).map(|storey| ModelNode::Annotation(storey.to_string()));
        let placed_on = snapshot.viewports.get(id).map(|row| ModelNode::Sheet(row.sheet.clone()));
        let family = snapshot.components.get(id).map(|row| &row.family).or_else(|| snapshot.family_solids.get(id).map(|row| &row.family)).map(|family| ModelNode::Family(family.clone()));
        let anchored = snapshot.dimensions.get(id).filter(|row| row.on.view().is_some()).into_iter().flat_map(|row| row.anchors.iter().filter_map(|anchor| anchor.element()).map(|wall| ModelNode::WallLayout(wall.to_string())));
        own.into_iter().map(|node| node(id.to_string())).chain(drawn_on).chain(placed_on).chain(family).chain(anchored).fold(Self::default(), Self::with)
    }

    /// ➕️ The same plus the one node `node`.
    pub fn with(mut self, node: ModelNode) -> Self {
        self.nodes.insert(node);
        self
    }

    /// ❓️ Whether `node` is demanded itself (its ancestors come with it).
    pub fn wants(&self, node: &ModelNode) -> bool {
        self.kinds & node.kind().bit() != 0 || self.nodes.contains(node)
    }

    /// 🫂️ Whether everything `other` demands is demanded here.
    pub fn covers(&self, other: &Demand) -> bool {
        other.kinds & !self.kinds == 0 && other.nodes.iter().all(|node| self.wants(node))
    }

    /// 🔗️ Adds what `other` demands.
    pub fn add(&mut self, other: &Demand) {
        self.kinds |= other.kinds;
        self.nodes.extend(other.nodes.iter().cloned());
    }
}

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
    demand: Option<Demand>,
}

impl SessionRun {
    fn new(gated: bool, touches: TouchedPaths, epoch: u64) -> Self {
        Self { instance_access:Default::default(),touches: Touches(touches), update: None, cancelled: false, gated, fault: None,failed:false, computed_by_kind: BTreeMap::new(), epoch, stamp: None, held: false, changed: true, compared: 0, demand: None }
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
    open: Option<RunProgress>,
    ready: Demand,
    hidden: BTreeSet<ModelNode>,
    background: Option<[u8; 32]>,
    first: Demand,
    panels: Demand,
    unanswered: Option<[u8; 32]>,
    computed_total: usize,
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
        Self { cache, engine, nodes: 0, inference: ModelInference::default(), report: UpdateReport::default(), previous: None, settled: None, rendered_revision: None, pending: None, stale: false, epoch: 0, open: None, ready: Demand::default(), hidden: BTreeSet::new(), background: None, first: Demand::default(), panels: Demand::default(), unanswered: None, computed_total: 0 }
    }

    /// 💡️ What the last complete run produced (the default inference before the first).
    pub fn inference(&self) -> &ModelInference {
        &self.inference
    }

    /// 📊️ What the last run did, finished or not.
    pub fn report(&self) -> &UpdateReport {
        &self.report
    }

    /// 🖋️ Names the revision a mounted view rendered the held values for, which the jobs that lend them by revision require.
    pub fn record_rendered_revision(&mut self, revision: [u8; 32]) {
        self.rendered_revision = Some(revision);
    }

    /// 🔏️ Whether the held values of `revision` can be lent: a view rendered it, and no edit changed the snapshot an open run would be finished over.
    pub fn has_rendered_revision(&self, revision: [u8; 32]) -> bool {
        !self.stale && (self.open.is_none() || self.pending.is_none()) && self.rendered_revision == Some(revision)
    }

    /// ⏳️ How far the open run is: `None` once every value belongs to the snapshot of the last run.
    pub fn open_progress(&self) -> Option<RunProgress> {
        self.open
    }

    /// ✅️ Whether what `demand` names belongs to the snapshot of the last run.
    pub fn is_current(&self, demand: &Demand) -> bool {
        self.open.is_none() || self.ready.covers(demand)
    }

    /// 🥇️ What the background slices bring up before the rest: what a view shows without having waited for it.
    pub fn prefer(&mut self, demand: &Demand) {
        self.first.add(demand);
    }

    /// 🥈️ What an open panel shows without having waited for it: brought up after what the windows show, together with the findings the status line counts.
    pub fn prefer_panel(&mut self, demand: &Demand) {
        self.panels.add(demand);
    }

    /// 🚨️ How far the checks are: `None` once everything that findings and counts read is current, whatever drawing nobody shows is still open.
    pub fn check_progress(&self) -> Option<RunProgress> {
        self.open.filter(|_| !self.ready.covers(&Demand::checks()))
    }

    /// 🚦️ How far the checks of revision `revision` are, computing nothing: `None` once the held findings are those of that revision. A question left unanswered makes a background job due.
    pub fn answer_checks(&mut self, revision: [u8; 32]) -> Option<RunProgress> {
        let reached = !self.stale && self.nodes > 0 && self.settled == Some(SnapshotStamp(revision));
        let missing = if reached { self.check_progress() } else { Some(RunProgress::default()) };
        self.unanswered = missing.map(|_| revision);
        missing
    }

    /// 🗂️ Everything demanded of this session that is current since the last change.
    pub fn ready(&self) -> &Demand {
        &self.ready
    }

    /// 🧮️ The nodes this session has computed since it was created.
    pub fn computed_total(&self) -> usize {
        self.computed_total
    }

    /// 🪜️ What the background job brings up, in its order.
    fn stages(&self) -> [Demand; 3] {
        let mut panels = self.panels.clone();
        panels.add(&Demand::of(kinds::DIAGNOSTIC_INDEX));
        [self.first.clone(), panels, Demand::checks()]
    }

    /// 🎟️ Whether a background job is due for `revision`: answers `true` once while something of its stages is missing or a question is unanswered; a job that ran to its end can be claimed again, for a window opened afterwards.
    pub fn claim_background(&mut self, revision: [u8; 32]) -> bool {
        let open = self.settled == Some(SnapshotStamp(revision)) && self.stages().iter().any(|stage| !self.is_current(stage));
        let due = (open || self.unanswered == Some(revision)) && self.background != Some(revision);
        if due {
            self.background = Some(revision);
        }
        due
    }

    /// 🏁️ Finishes the open run of the rendered revision by one bounded slice under a funded caller; `true` once nothing is open. An edit recorded since makes the revision unreadable until it is rendered.
    pub(super) fn settle_rendered(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, InferenceError> {
        if self.open.is_none() {
            return Ok(true);
        }
        let fuel = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(FUNDED_STEP_NODES);
        if cx.should_yield() || fuel == 0 {
            return Ok(false);
        }
        let Some(snapshot) = self.previous.take() else { return Ok(false) };
        let mut run = self.begin(&ModelDiff::default());
        run.stamp = self.settled;
        run.held = true;
        run.changed = false;
        run.demand = Some(Demand::all());
        let stepped = self.step_cold(&mut run, &snapshot, fuel).map(|progress| progress.completed);
        let finished = stepped.and_then(|_| self.finish_cold(run, &snapshot).map(|_| ()));
        self.previous = Some(snapshot);
        cx.consume_fuel(self.report.computed.max(1) as u64);
        finished.map(|()| self.open.is_none())
    }

    /// 🎯️ Brings what `demand` names up to `snapshot` with at most `fuel` node computes and leaves the rest open; `true` once everything demanded is current. A settled revision that already covers the demand is answered without looking at the snapshot.
    pub fn try_toward(&mut self, stamp: Option<SnapshotStamp>, snapshot: &ModelSnapshot, demand: &Demand, fuel: usize) -> Result<bool, InferenceError> {
        if !self.stale && self.nodes > 0 && stamp.is_some() && stamp == self.settled && self.pending.is_none() && (self.open.is_none() || self.ready.covers(demand)) {
            return Ok(true);
        }
        self.forget_lost_values();
        let mut run = self.begin_sync_at(stamp, snapshot);
        run.demand = Some(demand.clone());
        self.step_cold(&mut run, snapshot, fuel)?;
        let ready = run.gated || run.update.as_ref().is_some_and(Update::is_ready);
        self.finish_cold(run, snapshot)?;
        if ready {
            self.ready.add(demand);
        }
        Ok(ready)
    }

    /// 🛑️ Records that the job finishing the open run was cancelled; the run stays open and its finished nodes stay.
    pub fn report_cancelled(&mut self) {
        self.report = UpdateReport { cancelled: true, fault: Some(InferenceError::Cancelled), nodes: self.nodes, ..UpdateReport::default() };
    }

    /// 🌒️ One background slice for the job of `revision`, in this order: what open windows wait for, then what open panels wait for and the findings, then the other checks. `None` once nothing of that is open for it, because it finished or because an edit superseded it (`first` marks the job's first slice, which may itself bring the session to the revision).
    pub fn step_background(&mut self, revision: [u8; 32], snapshot: &ModelSnapshot, first: bool) -> Result<Option<RunProgress>, InferenceError> {
        let stamp = Some(SnapshotStamp(revision));
        if !first && (stamp != self.settled || self.pending.is_some()) {
            self.background = self.background.filter(|claimed| *claimed != revision);
            return Ok(None);
        }
        let current = !self.stale && stamp == self.settled && self.pending.is_none();
        let stages = self.stages();
        let Some(next) = stages.iter().find(|stage| !current || !self.is_current(stage)) else {
            (self.background, self.unanswered) = (None, None);
            return Ok(None);
        };
        let fuel = self.open.map_or(0, |run| run.completed / 4).clamp(BACKGROUND_STEP_NODES, FUNDED_STEP_NODES);
        self.try_toward(stamp, snapshot, next, fuel)?;
        let left = self.open.filter(|_| !stages.iter().all(|stage| self.ready.covers(stage)));
        if left.is_none() {
            (self.background, self.unanswered) = (None, None);
            if !self.stale {
                self.rendered_revision = Some(revision);
            }
        }
        Ok(left)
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

    /// 🕳️ Marks the session stale when the engine no longer holds the node values: a run that took them and the recorded change over was dropped, or is still walking.
    fn forget_lost_values(&mut self) {
        if self.nodes > 0 && self.engine.field_values::<ModelSnapshot, ModelGraph<{ kinds::ALL }>>().is_none() {
            self.stale = true;
        }
    }

    /// 🚪️ Opens a run whose diff is `diff`: a diff that touches none of the graph's reads on a settled session is gated, the stored result stands and the plan is not walked.
    pub fn begin(&self, diff: &impl DiffRegions) -> SessionRun {
        take_computed();
        let touches = diff.touches();
        SessionRun::new(!self.stale && self.open.is_none() && self.nodes > 0 && !touches.intersects_any(READS), touches, self.epoch)
    }

    /// 🚪️ Opens a run that always walks the plan, so it is correct without any diff (the cache keeps it incremental).
    pub fn begin_full(&self) -> SessionRun {
        self.begin(&Everything)
    }

    /// 🚪️ Opens the run that brings the session to `snapshot` from the diffs [`record`](Self::record)ed since the last run, for a snapshot nobody can name a revision of: the held snapshot (which already carries the recorded diffs) is compared once, equal
    /// means gated or the recorded diff, any other change (undo, a peer's edit, a load, a cancelled run) is walked by the rows it differs in.
    pub fn begin_sync(&mut self, snapshot: &ModelSnapshot) -> SessionRun {
        self.begin_sync_at(None, snapshot)
    }

    /// 🚪️ [`begin_sync`](Self::begin_sync) for the committed snapshot of revision `stamp`: the revision the session settled at is answered without looking at the snapshot (no compare, no clone, the recorded diffs stay for the commit that follows).
    pub fn begin_sync_at(&mut self, stamp: Option<SnapshotStamp>, snapshot: &ModelSnapshot) -> SessionRun {
        if !self.stale && self.nodes > 0 && stamp.is_some() && stamp == self.settled && (self.open.is_none() || self.pending.is_none()) {
            let mut run = self.begin(&ModelDiff::default());
            run.stamp = stamp;
            run.held = true;
            run.changed = false;
            return run;
        }
        self.forget_lost_values();
        let pending = self.pending.as_ref();
        let (mut run, compared, held, changed) = match self.previous.as_ref() {
            Some(previous) if !self.stale && previous == snapshot => {
                let changed = pending.is_some();
                (self.begin(&Touches(TouchedPaths::new(pending.into_iter().flat_map(|diff| diff.touches().paths)))), 1, true, changed)
            }
            Some(previous) if !self.stale => {
                let mut paths = touched_between(previous, snapshot);
                paths.extend(pending.into_iter().flat_map(|diff| diff.touches().paths));
                (self.begin(&Touches(TouchedPaths::new(paths))), 1, false, true)
            }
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
        if !self.stale&&self.open.is_none()&&self.nodes>0&&stamp.is_some()&&stamp==self.settled{
            let mut run=self.begin(&ModelDiff::default());
            run.stamp=stamp;run.held=true;run.changed=false;
            return Ok(Some(run))
        }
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
        if let Some(pending) = run.update.is_none().then(|| self.pending.take()).flatten() {
            let mut paths = std::mem::take(&mut run.touches.0.paths);
            paths.extend(pending.touches().paths);
            run.touches = Touches(TouchedPaths::new(paths));
            run.changed = true;
        }
        let update = run.update.get_or_insert_with(|| {
            let mut update = self.engine.begin_update::<ModelSnapshot, ModelGraph<{ kinds::ALL }>, _>(&run.touches, self.cache.enabled());
            if let Some(demand) = &run.demand {
                update.demand::<ModelSnapshot, ModelGraph<{ kinds::ALL }>>(snapshot, |node| demand.wants(node));
            }
            update
        });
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
        let SessionRun { update, cancelled, gated, fault, computed_by_kind, epoch, stamp, held, changed, compared, demand, .. } = run;
        let computed: usize = computed_by_kind.values().sum();
        self.computed_total += computed;
        if epoch != self.epoch {
            return Ok(&self.inference);
        }
        let ended = if cancelled {
            Some(InferenceError::Cancelled)
        } else if gated || update.as_ref().is_some_and(Update::is_done) || (demand.is_some() && fault.is_none()) {
            None
        } else {
            Some(fault.unwrap_or_else(|| InferenceError::Compute { key: "model-graph".into(), fault: InferenceFault::new("model-session-unfinished", "the run was finished before it was done") }))
        };
        if let Some(error) = ended {
            if update.is_some() {
                self.stale = true;
                self.engine = ::semio_framework_async::poll::resolve_ready(InferenceSession::new());
                self.open = None;
                self.ready = Demand::default();
                self.hidden.clear();
            }
            self.report = UpdateReport { cancelled: matches!(error, InferenceError::Cancelled), fault: Some(error.clone()), nodes: self.nodes, computed, reused: update.as_ref().map_or(0, Update::completed).saturating_sub(computed), computed_by_kind, compared, ..UpdateReport::default() };
            return Err(error);
        }
        if !gated {
            self.epoch += 1;
        } else if self.pending.as_ref().is_some_and(|diff| !diff.touches().intersects_any(READS)) {
            self.pending = None;
        }
        let was_open = self.open.is_some();
        let open = update.as_ref().filter(|update| !update.is_done()).map(|update| RunProgress { completed: update.completed(), total: update.total(), fraction: update.fraction(), done: false });
        let delta = update.map(|update| self.engine.finish_update(update)).filter(|delta| !delta.gated);
        let (carried, confirmed) = delta.as_ref().map_or((0, 0), |delta| (delta.carried, delta.confirmed));
        if !gated {
            self.open = open;
            if changed || open.is_none() {
                self.ready = Demand::default();
            }
        }
        if let Some(delta) = delta {
            let whole = self.stale || (!held && self.previous.is_none());
            let live: Option<HashSet<ModelNode>> = open.map(|_| <ModelGraph<{ kinds::ALL }> as InferredField<ModelSnapshot>>::plan(snapshot).into_iter().map(|step| step.key).collect());
            self.adopt(delta, whole, live.as_ref());
        }
        let mut cloned = 0;
        if !held {
            self.previous = Some(snapshot.clone());
            cloned = 1;
        }
        if changed || !(gated || was_open) {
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

    fn adopt(&mut self, delta: Delta, whole: bool, live: Option<&HashSet<ModelNode>>) {
        let Some(values) = self.engine.field_values::<ModelSnapshot, ModelGraph<{ kinds::ALL }>>() else { return };
        self.nodes = values.len();
        let dead = |key: &ModelNode| live.is_some_and(|live| !live.contains(key));
        if whole {
            self.hidden = values.keys().filter(|key| dead(key)).cloned().collect();
            self.inference = project(values.iter().filter(|(key, _)| !self.hidden.contains(*key)).map(|(key, value)| (key.clone(), value.clone())).collect());
            return;
        }
        let rooms: Vec<&StoreyRooms> = values.iter().filter(|(key, _)| !dead(key)).filter_map(|(_, value)| if let Data::Rooms(rooms) = &value.data { Some(&**rooms) } else { None }).collect();
        let mut diagnostics_moved = false;
        for FieldChange { key, old } in delta.changes {
            if dead(&key) {
                continue;
            }
            let Some(value) = values.get(&key) else {
                diagnostics_moved |= matches!(key, ModelNode::Diagnostics(_));
                if let Some(old) = old {
                    vacate(&mut self.inference, &old, &rooms);
                }
                continue;
            };
            if old.as_ref().is_some_and(|old| old.same(value)) {
                continue;
            }
            if let Some(old) = old.filter(|_| matches!(key, ModelNode::Room(_))) {
                vacate(&mut self.inference, &old, &rooms);
            }
            diagnostics_moved |= matches!(key, ModelNode::Diagnostics(_));
            apply(&mut self.inference, value.clone());
        }
        for (key, value) in values.iter().filter(|(key, _)| dead(key)) {
            if self.hidden.insert(key.clone()) {
                diagnostics_moved |= matches!(key, ModelNode::Diagnostics(_));
                vacate(&mut self.inference, value, &rooms);
            }
        }
        let revived: Vec<ModelNode> = self.hidden.iter().filter(|key| !dead(key)).cloned().collect();
        for key in revived {
            self.hidden.remove(&key);
            if let Some(value) = values.get(&key) {
                diagnostics_moved |= matches!(key, ModelNode::Diagnostics(_));
                apply(&mut self.inference, value.clone());
            }
        }
        if diagnostics_moved {
            self.inference.diagnostics = rebuild_diagnostics(values.iter().filter(|(key, _)| !self.hidden.contains(*key)).map(|(_, value)| value));
        }
    }
}

/// 🚚️ Retracts `old`; a space of it that the current `rooms` of another storey hold moved there and is written back from them, whichever of the two was adopted first.
fn vacate(inference: &mut ModelInference, old: &ModelValue, rooms: &[&StoreyRooms]) {
    retract(inference, old);
    let Data::Rooms(vacated) = &old.data else { return };
    for id in vacated.keys() {
        if let Some(room) = rooms.iter().find_map(|held| held.get(id)) {
            inference.spaces.insert(id.clone(), room.clone());
        }
    }
}
