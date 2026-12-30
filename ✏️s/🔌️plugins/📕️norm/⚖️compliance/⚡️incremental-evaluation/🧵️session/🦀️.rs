//! 🧵️ Evaluation session: retained memo per unit, merged report, progress and cancellable runs (sync and async).

use super::*;

/// 📊️ In-flight evaluation state for the transient lane.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EvalProgress {
    pub running: Vec<UnitId>,
    pub done: u32,
    pub total: u32,
    pub cancelled: bool,
    pub running_permille: u16,
}

/// ✅️ One finished plan entry; `rerun` is false when the read hash proved the memo still valid.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitDone {
    pub id: UnitId,
    pub rerun: bool,
    pub checks: Vec<CheckResult>,
}

/// 📣️ Events a run emits while it works.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionEvent {
    Tick { unit: UnitId, fraction: f32 },
    Done(UnitDone),
    Progress(EvalProgress),
}

/// 🏁️ How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunOutcome {
    Completed,
    Cancelled,
}

/// 🪪️ The committed Store source observed by a mounted paint and command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvaluationSource { pub app_instance_id: u32, pub generation: u64, pub canonical_revision: [u8; 32] }

/// 🪪️ A selected run borrowing its command-owned ids and carrying the session serial.
struct SelectedSession<'a> {
    cursor: SelectedGeneration<'a>,
    serial: u64,
    token: CancelToken,
    owner_token: CancelToken,
}

enum Advance {
    Continue,
    Finished,
    Cancelled,
}

struct Tick<'a> {
    unit: &'a UnitId,
    sink: &'a mut dyn FnMut(SessionEvent),
}

impl Progress for Tick<'_> {
    fn report(&mut self, fraction: f32) {
        (self.sink)(SessionEvent::Tick { unit: self.unit.clone(), fraction });
    }
}

struct YieldNow(bool);

impl Future for YieldNow {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}


/// 📦️ One unit run detached from the session lock: its shared immutable document owner keeps the captured revision alive until `complete`.
pub struct Job<D> {
    unit: CheckUnit<D>,
    hash: u64,
    document: Arc<D>,
    token: CancelToken,
}

impl<D> Job<D> {
    pub fn id(&self) -> &UnitId {
        &self.unit.id
    }
}

enum Fetched<D> {
    Job(Job<D>),
    Done(RunOutcome),
}

/// 🧠️ Retained incremental evaluator for one open document: `update` plans, `run`/`run_async` execute, `report` is always the ordered merge of all memos.
pub struct EvaluationSession<S: UnitSource> {
    document: Arc<S::Document>,
    committed_source: Option<EvaluationSource>,
    latest_source: Option<EvaluationSource>,
    value: Arc<DslValue>,
    hashes: ReadHashes,
    units: Vec<CheckUnit<S::Document>>,
    graph: EntityGraph,
    memo: HashMap<UnitId, (u64, Vec<CheckResult>)>,
    stale: HashSet<UnitId>,
    foreign_baseline: bool,
    handle: CancelHandle,
    report: Arc<CheckReport>,
    merged: u64,
    revision: u64,
    selected_handoff: Option<(EvaluationSource, u64)>,
    serial: u64,
    selected_active: Option<u64>,
    in_flight: bool,
    progress: EvalProgress,
    source: PhantomData<fn() -> S>,
}

impl<S: UnitSource> EvaluationSession<S> {
    pub fn open(document: S::Document) -> Self {
        let mut session = Self {
            value: Arc::new(DslValue::Null),
            hashes: ReadHashes::default(),
            document: Arc::new(document),
            committed_source: None,
            latest_source: None,
            units: Vec::new(),
            graph: EntityGraph::default(),
            memo: HashMap::new(),
            stale: HashSet::new(),
            foreign_baseline: false,
            handle: CancelHandle::default(),
            report: Arc::new(CheckReport::default()),
            merged: 0,
            revision: 0,
            selected_handoff: None,
            serial: 0,
            selected_active: None,
            in_flight: false,
            progress: EvalProgress::default(),
            source: PhantomData,
        };
        session.rebuild();
        session
    }

    fn rebuild(&mut self) {
        self.value = owned_value_tree(&self.document);
        self.hashes = ReadHashes::default();
        self.units = S::units(&self.document);
        self.graph = EntityGraph::from_edges(S::references(&self.document));
        let live: HashSet<&UnitId> = self.units.iter().map(|unit| &unit.id).collect();
        self.memo.retain(|id, _| live.contains(id));
        self.stale.retain(|id| live.contains(id));
        let missing: Vec<UnitId> = self.units.iter().filter(|unit| !self.memo.contains_key(&unit.id)).map(|unit| unit.id.clone()).collect();
        self.stale.extend(missing);
        self.merge();
    }

    fn paint_plan(&mut self, document: &S::Document) -> Plan {
        if self.document() == document && self.stale.is_empty() && self.merged != self.revision {
            Plan { units: Vec::new(), token: self.handle.token() }
        } else {
            self.update(document.clone(), &ChangedSet::all(), &[])
        }
    }

    fn merge(&mut self) {
        let mut report = CheckReport::default();
        for unit in &self.units {
            if let Some((_, results)) = self.memo.get(&unit.id) {
                report.extend(results.iter().cloned());
            }
        }
        let summary = S::summarise(&self.document, &report);
        report.extend(summary);
        S::OWNERS.file(&self.value, &mut report);
        self.report = Arc::new(report);
        self.merged = self.revision;
    }

    pub fn cancel_handle(&self) -> CancelHandle {
        self.handle.clone()
    }

    pub fn document(&self) -> &S::Document {
        &self.document
    }

    fn allows_source(&self, source: EvaluationSource) -> bool {
        self.latest_source.is_none_or(|held| held == source || held.app_instance_id == source.app_instance_id && source.generation > held.generation)
    }

    fn bind_source(&mut self, document: &S::Document, source: EvaluationSource) -> bool {
        if self.document() != document || !self.allows_source(source) { return false; }
        if self.committed_source != Some(source) { self.supersede_selected(); }
        self.committed_source = Some(source);
        self.latest_source = Some(source);
        true
    }

    pub fn report(&self) -> &CheckReport {
        &self.report
    }

    /// 🔗️ The merged report as one shared handle: every reader of the same revision holds the same allocation, nothing is copied per paint or tick.
    pub fn shared_report(&self) -> Arc<CheckReport> {
        self.report.clone()
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn progress(&self) -> &EvalProgress {
        &self.progress
    }

    pub fn stale(&self) -> &HashSet<UnitId> {
        &self.stale
    }

    pub fn is_stale(&self, id: &UnitId) -> bool {
        self.stale.contains(id)
    }

    /// 📥️ Adopts the mutated document, supersedes any in-flight run (latest wins) and returns the plan for the changed set. `changed` is relative to the session's last-settled document and is trusted (only the planned units are hash-checked, so a keystroke costs the changed units, not all of them); after `mark_foreign_baseline` the one next update sweeps every unit by read hash instead, so a changed set relative to another caller's previous document never serves a stale unit.
    pub fn update(&mut self, document: S::Document, changed: &ChangedSet, focus: &[EntityRef]) -> Plan {
        let token = self.handle.supersede();
        self.serial += 1;
        self.selected_active = None;
        self.in_flight = false;
        self.document = Arc::new(document);
        self.committed_source = None;
        self.rebuild();
        let plan = self.plan(changed, focus, token.clone());
        let sweep = std::mem::take(&mut self.foreign_baseline);
        let indexes: Vec<usize> = if sweep { (0..self.units.len()).collect() } else { plan.units.iter().map(|planned| planned.index).collect() };
        for index in indexes {
            let unit = &self.units[index];
            let hash = self.hashes.of(&self.value, &unit.reads);
            if self.memo.get(&unit.id).is_none_or(|(known, _)| *known != hash) {
                self.stale.insert(unit.id.clone());
            }
        }
        if sweep { self.plan(changed, focus, token) } else { plan }
    }

    /// 🏷️ Records that the session document was swapped for one the caller's next changed set is not relative to (a `report_for` of another document): the next `update` rehashes every unit instead of trusting `changed`.
    pub fn mark_foreign_baseline(&mut self) {
        self.foreign_baseline = true;
    }

    /// 🗺️ Plans without adopting a new document (initial full run: `ChangedSet::all()`).
    pub fn plan(&self, changed: &ChangedSet, focus: &[EntityRef], token: CancelToken) -> Plan {
        plan_units(&self.units, &self.graph, changed, &self.stale, focus, token)
    }

    pub fn token(&self) -> CancelToken {
        self.handle.token()
    }

    fn advance(&mut self, plan: &Plan, cursor: &mut usize, sink: &mut dyn FnMut(SessionEvent)) -> Advance {
        if plan.token.is_cancelled() {
            return Advance::Cancelled;
        }
        let Some(planned) = plan.units.get(*cursor) else {
            return Advance::Finished;
        };
        let result = self.advance_unit(planned.index, &plan.token, false, &|| true, sink);
        if matches!(result, Advance::Continue) { *cursor += 1; }
        result
    }

    fn advance_unit(&mut self, index: usize, token: &CancelToken, force: bool, source_current: &dyn Fn() -> bool, sink: &mut dyn FnMut(SessionEvent)) -> Advance {
        if token.is_cancelled() { return Advance::Cancelled; }
        let current = &self.units[index];
        let hash = self.hashes.of(&self.value, &current.reads);
        let valid = !force && !self.stale.contains(&current.id) && self.memo.get(&current.id).is_some_and(|(known, _)| *known == hash);
        let mut done = UnitDone { id: current.id.clone(), rerun: !valid, checks: Vec::new() };
        if !valid {
            let unit = current.clone();
            self.progress.running = vec![unit.id.clone()];
            sink(SessionEvent::Progress(self.progress.clone()));
            let results = (unit.run)(&self.document, &mut Tick { unit: &unit.id, sink }, token);
            if token.is_cancelled() || !source_current() {
                return Advance::Cancelled;
            }
            done.checks = results.clone();
            self.memo.insert(unit.id.clone(), (hash, results));
            self.stale.remove(&unit.id);
            self.revision += 1;
        }
        self.progress.done = self.progress.done.saturating_add(1);
        self.progress.running.clear();
        sink(SessionEvent::Done(done));
        sink(SessionEvent::Progress(self.progress.clone()));
        Advance::Continue
    }

    fn begin(&mut self, plan: &Plan) {
        self.progress = EvalProgress { running: Vec::new(), done: 0, total: plan.units.len() as u32, cancelled: false, running_permille: 0 };
    }

    fn finish(&mut self, outcome: RunOutcome, sink: &mut dyn FnMut(SessionEvent)) -> RunOutcome {
        self.progress.running.clear();
        self.progress.cancelled = outcome == RunOutcome::Cancelled;
        if self.merged != self.revision {
            self.merge();
        }
        sink(SessionEvent::Progress(self.progress.clone()));
        outcome
    }


    fn begin_cheap(&mut self, plan: &Plan, cursor: &mut usize, sink: &mut dyn FnMut(SessionEvent)) -> Option<RunOutcome> {
        self.begin(plan);
        while plan.units.get(*cursor).is_some_and(|planned| planned.tier != CostTier::T2) {
            match self.advance(plan, cursor, sink) {
                Advance::Continue => {}
                Advance::Finished => return Some(RunOutcome::Completed),
                Advance::Cancelled => return Some(RunOutcome::Cancelled),
            }
        }
        None
    }

    fn fetch(&mut self, plan: &Plan, cursor: &mut usize) -> Fetched<S::Document> {
        loop {
            if plan.token.is_cancelled() {
                return Fetched::Done(RunOutcome::Cancelled);
            }
            let Some(planned) = plan.units.get(*cursor) else {
                return Fetched::Done(RunOutcome::Completed);
            };
            let current = &self.units[planned.index];
            let hash = self.hashes.of(&self.value, &current.reads);
            if !self.stale.contains(&current.id) && self.memo.get(&current.id).is_some_and(|(known, _)| *known == hash) {
                *cursor += 1;
                self.progress.done = *cursor as u32;
                continue;
            }
            let unit = current.clone();
            self.progress.running = vec![unit.id.clone()];
            self.progress.running_permille = 0;
            return Fetched::Job(Job { unit, hash, document: self.document.clone(), token: plan.token.clone() });
        }
    }

    fn complete(&mut self, job: &Job<S::Document>, results: Vec<CheckResult>, cursor: &mut usize) -> bool {
        if job.token.is_cancelled() {
            return false;
        }
        self.memo.insert(job.unit.id.clone(), (job.hash, results));
        self.stale.remove(&job.unit.id);
        self.revision += 1;
        *cursor += 1;
        self.progress.done = *cursor as u32;
        self.progress.running.clear();
        self.merge();
        true
    }

    /// 🔄️ Whether every unit is current, so the merged report is exactly the full evaluation of the document.
    pub fn is_settled(&self) -> bool {
        self.selected_active.is_none() && self.stale.is_empty() && self.progress.running.is_empty() && self.merged == self.revision
    }

    /// 🎟️ Admits a borrowed selection only on the already-held document and current source authority.
    fn admit_selected<'a>(&mut self, document: &S::Document, selected: Option<&'a [String]>, token: &CancelToken, current: &dyn Fn() -> bool) -> Result<SelectedSession<'a>, &'static str> {
        if self.document() != document || !current() { return Err("evaluation-document-stale"); }
        let serial = self.serial.checked_add(1).ok_or("evaluation-serial-exhausted")?;
        let cursor = SelectedGeneration::new(&self.units, selected, serial)?;
        Ok(self.start_selected(cursor, serial, token))
    }

    fn admit_selected_owned(&mut self, source: EvaluationSource, selected: Option<Vec<String>>, token: &CancelToken, current: &dyn Fn() -> bool) -> Result<SelectedSession<'static>, (&'static str, Option<Vec<String>>)> {
        if self.committed_source != Some(source) || !current() { return Err(("evaluation-document-stale", selected)); }
        let Some(serial) = self.serial.checked_add(1) else { return Err(("evaluation-serial-exhausted", selected)); };
        let cursor = SelectedGeneration::new_owned(&self.units, selected, serial)?;
        Ok(self.start_selected(cursor, serial, token))
    }

    fn start_selected<'a>(&mut self, cursor: SelectedGeneration<'a>, serial: u64, token: &CancelToken) -> SelectedSession<'a> {
        let (owner_token, token) = self.handle.supersede_for(token);
        self.serial = serial; self.selected_active = Some(serial); self.in_flight = true;
        self.progress = EvalProgress { total: cursor.len().min(u32::MAX as usize) as u32, ..EvalProgress::default() };
        SelectedSession { cursor, serial, token, owner_token }
    }

    fn finish_selected(&mut self, serial: u64, outcome: RunOutcome, sink: &mut dyn FnMut(SessionEvent)) {
        if self.selected_active == Some(serial) { self.selected_active = None; self.in_flight = false; self.finish(outcome, sink); }
    }

    /// 🚧️ Ends the evaluation of every stale unit with an open row saying that it could not be finished.
    fn abandon_stale(&mut self) {
        for unit in &self.units {
            if !self.stale.remove(&unit.id) { continue; }
            let hash = self.hashes.of(&self.value, &unit.reads);
            self.memo.insert(unit.id.clone(), (hash, vec![unfinished_check(unit)]));
            self.revision += 1;
        }
        self.progress.running.clear();
        self.in_flight = false;
        self.merge();
    }

    fn supersede_selected(&mut self) {
        if self.selected_active.take().is_some() { self.serial += 1; self.in_flight = false; }
    }

    /// ▶️ Executes at most one unit after rechecking the session serial and source authority.
    fn step_selected(&mut self, run: &mut SelectedSession<'_>, current: &dyn Fn() -> bool, sink: &mut dyn FnMut(SessionEvent)) -> SelectionAdvance {
        if self.serial != run.serial { return run.cursor.next(&self.units, self.serial, false); }
        if !current() { let outcome = run.cursor.supersede(); self.finish_selected(run.serial, RunOutcome::Cancelled, sink); return outcome; }
        let next = run.cursor.next(&self.units, self.serial, run.token.is_cancelled() || run.owner_token.is_cancelled());
        match next {
            SelectionAdvance::Unit(index) => {
                self.stale.insert(self.units[index].id.clone());
                let still_current = || current() && !run.owner_token.is_cancelled();
                if matches!(self.advance_unit(index, &run.token, true, &still_current, sink), Advance::Cancelled) {
                    let outcome = if current() { run.cursor.cancel() } else { run.cursor.supersede() }; self.finish_selected(run.serial, RunOutcome::Cancelled, sink); outcome
                } else { next }
            }
            SelectionAdvance::Finished => { self.finish_selected(run.serial, RunOutcome::Completed, sink); next }
            SelectionAdvance::Cancelled | SelectionAdvance::Superseded => { self.finish_selected(run.serial, RunOutcome::Cancelled, sink); next }
        }
    }

    /// 🎯️ Explicitly reruns exactly the selected units, or all units when the selection is absent.
    pub fn run_selected(&mut self, selected: Option<&[String]>, token: &CancelToken, sink: &mut dyn FnMut(SessionEvent)) -> Result<RunOutcome, &'static str> {
        let document = self.document.clone();
        let mut run = self.admit_selected(&document, selected, token, &|| true)?;
        if run.token.is_cancelled() { self.step_selected(&mut run, &|| true, sink); return Ok(RunOutcome::Cancelled); }
        for unit in &self.units {
            if selected.is_none_or(|ids| ids.contains(&unit.id.0)) { self.stale.insert(unit.id.clone()); }
        }
        let outcome = loop {
            match self.step_selected(&mut run, &|| true, sink) {
                SelectionAdvance::Unit(_) => {},
                SelectionAdvance::Finished => break RunOutcome::Completed,
                SelectionAdvance::Superseded | SelectionAdvance::Cancelled => break RunOutcome::Cancelled,
            }
        };
        Ok(outcome)
    }

    /// ▶️ Runs the plan to completion or until its token is cancelled; finished units are kept, the rest stay stale.
    pub fn run(&mut self, plan: &Plan, sink: &mut dyn FnMut(SessionEvent)) -> RunOutcome {
        self.supersede_selected();
        self.begin(plan);
        let mut cursor = 0;
        let outcome = loop {
            match self.advance(plan, &mut cursor, sink) {
                Advance::Continue => {}
                Advance::Finished => break RunOutcome::Completed,
                Advance::Cancelled => break RunOutcome::Cancelled,
            }
        };
        self.finish(outcome, sink)
    }

    /// ⏩️ Async variant of [`Self::run`]: yields to the executor between units so a runtime stays responsive.
    pub async fn run_async(&mut self, plan: &Plan, sink: &mut (dyn FnMut(SessionEvent) + Send)) -> RunOutcome {
        self.supersede_selected();
        self.begin(plan);
        let mut cursor = 0;
        let outcome = loop {
            match self.advance(plan, &mut cursor, sink) {
                Advance::Continue => YieldNow(false).await,
                Advance::Finished => break RunOutcome::Completed,
                Advance::Cancelled => break RunOutcome::Cancelled,
            }
        };
        self.finish(outcome, sink)
    }
}


thread_local! {
    static NEWEST_SOURCES: std::cell::RefCell<Vec<EvaluationSource>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 🆕️ Remembers the newest committed source a paint of its app instance observed.
fn observe_source(source: EvaluationSource) {
    NEWEST_SOURCES.with_borrow_mut(|newest| match newest.iter_mut().find(|known| known.app_instance_id == source.app_instance_id) {
        Some(known) if source.generation >= known.generation => *known = source,
        Some(_) => {}
        None => newest.push(source),
    });
}

/// 🕰️ Whether another paint of the same app instance has observed a newer revision than `source`.
fn outdated_source(source: EvaluationSource) -> bool {
    NEWEST_SOURCES.with_borrow(|newest| newest.iter().any(|known| known.app_instance_id == source.app_instance_id && known.generation > source.generation && known.canonical_revision != source.canonical_revision))
}

/// 🚧️ The open row of a unit whose evaluation could not be finished.
fn unfinished_check<D>(unit: &CheckUnit<D>) -> CheckResult {
    let subject = unit.subjects.first().map_or_else(
        || SubjectRef::whole(LocalizedCopy::new("Document", "Dokument")),
        |entity| SubjectRef::new(entity.id.clone(), format!("{}[id={}]", entity.kind, entity.id), LocalizedCopy::new(entity.id.clone(), entity.id.clone())),
    );
    CheckResult::assess(format!("evaluation.unfinished:{}", unit.id.0), "evaluation", ClauseId::new("evaluation", "", ""), subject, LocalizedCopy::new("Check not evaluated", "Nachweis nicht berechnet"))
        .evidence_only(CheckStatus::UnverifiedBasis)
        .explanation(LocalizedCopy::new(format!("{}: the calculation could not be finished.", unit.id.0), format!("{}: Die Berechnung konnte nicht abgeschlossen werden.", unit.id.0)))
        .build()
}

struct SharedTick<'a, S: UnitSource>(&'a std::sync::Mutex<EvaluationSession<S>>, &'a CancelToken, u64);

impl<S: UnitSource> Progress for SharedTick<'_, S> {
    fn report(&mut self, fraction: f32) {
        let mut session = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if !self.1.is_cancelled() && session.serial == self.2 {
            session.progress.running_permille = (fraction.clamp(0.0, 1.0) * 1000.0) as u16;
        }
    }
}

/// 🧵️ Handle of a background evaluation: the slow (T2) units run on a worker thread where the target has threads, the editor never waits for them; on a thread-less target (wasm32) the same run settles inline and the handle is already finished. `cancel` supersedes the run, `join` waits for its outcome.
pub enum Worker {
    Thread(std::thread::JoinHandle<RunOutcome>),
    Settled(RunOutcome),
}

impl Worker {
    pub fn join(self) -> RunOutcome {
        match self {
            Self::Thread(handle) => handle.join().unwrap_or(RunOutcome::Cancelled),
            Self::Settled(outcome) => outcome,
        }
    }

    pub fn is_finished(&self) -> bool {
        match self {
            Self::Thread(handle) => handle.is_finished(),
            Self::Settled(_) => true,
        }
    }

    fn spawn(run: impl FnOnce() -> RunOutcome + Send + 'static) -> Self {
        if cfg!(target_arch = "wasm32") {
            Self::Settled(run())
        } else {
            Self::Thread(std::thread::spawn(run))
        }
    }
}

/// 🪢️ Single evaluation path shared by editor and viewer: every read of a document goes through `report_for`, which re-evaluates incrementally when the retained session is behind, so no manual evaluate step exists.
pub struct SharedEvaluation<S: UnitSource>(std::sync::Mutex<EvaluationSession<S>>, std::sync::Mutex<Option<Stepping>>, CancelHandle);

/// 🪢️ A borrowed command selection whose advances enter its shared session one at a time.
pub struct SharedSelectedSession<'a, S: UnitSource> { session: &'a SharedEvaluation<S>, run: SelectedSession<'a> }

impl<S: UnitSource> SharedSelectedSession<'_, S> {
    /// ▶️ Rechecks authority while holding the session before and after one synchronous unit. The unit receives the caller token; an owner cancellation is observed before the next unit and before committing its result.
    pub fn step(&mut self, current: &dyn Fn() -> bool, sink: &mut dyn FnMut(SessionEvent)) -> SelectionAdvance {
        self.session.lock().step_selected(&mut self.run, current, sink)
    }
}

impl<S: UnitSource> Drop for SharedSelectedSession<'_, S> {
    fn drop(&mut self) { self.session.lock().finish_selected(self.run.serial, RunOutcome::Cancelled, &mut |_| {}); }
}

/// 📦️ A move-only selected run holding the exact command IDs and an owned session alias.
pub struct OwnedSharedSelectedSession<S: UnitSource> {
    session: std::mem::ManuallyDrop<Option<Arc<SharedEvaluation<S>>>>,
    run: std::mem::ManuallyDrop<Option<SelectedSession<'static>>>,
}

impl<S: UnitSource> OwnedSharedSelectedSession<S> {
    /// ▶️ Advances the same serial-fenced state machine as a borrowed selected run.
    pub fn step(&mut self, current: &dyn Fn() -> bool, sink: &mut dyn FnMut(SessionEvent)) -> SelectionAdvance {
        self.session.as_ref().expect("selected owner was closed").lock().step_selected(self.run.as_mut().expect("selected run was closed"), current, sink)
    }

    /// 📤️ Returns the actual session alias, selected IDs and tokens to their caller's custody.
    pub fn close(mut self) -> OwnedSelectedCustody<S> {
        let session = self.session.take().expect("selected owner was closed");
        let run = self.run.take().expect("selected run was closed");
        session.lock().finish_selected(run.serial, RunOutcome::Cancelled, &mut |_| {});
        OwnedSelectedCustody { session, run }
    }
}

impl<S: UnitSource> Drop for OwnedSharedSelectedSession<S> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.session.is_none() && self.run.is_none(), "owned selected run requires explicit custody return");
    }
}

/// 🎒️ The original owners returned by an explicitly closed selected run; host retirement still belongs to the caller.
pub struct OwnedSelectedCustody<S: UnitSource> { session: Arc<SharedEvaluation<S>>, run: SelectedSession<'static> }

impl<S: UnitSource> OwnedSelectedCustody<S> {
    /// 📤️ Transfers each original owner without cloning the selected IDs.
    pub fn into_parts(self) -> (Arc<SharedEvaluation<S>>, Option<Vec<String>>, CancelToken, CancelToken) {
        let SelectedSession { mut cursor, token, owner_token, .. } = self.run;
        let selected = cursor.take_owned();
        (self.session, selected, token, owner_token)
    }
}

impl<S: UnitSource> DeferredWork for SharedEvaluation<S>
where
    S::Document: PartialEq,
{
    fn advance(&self, budget: std::time::Duration) -> DeferredStep {
        let serial = self.1.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().map(|run| run.serial);
        let held = {
            let mut session = self.lock();
            let current = serial == Some(session.serial) && !session.committed_source.is_some_and(outdated_source);
            if !current && serial == Some(session.serial) {
                session.in_flight = false;
            }
            current.then(|| session.document.clone())
        };
        let Some(document) = held else {
            *self.1.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            return DeferredStep::Ended;
        };
        let _ = self.step_background(&document, budget);
        if self.1.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_none() {
            return DeferredStep::Ended;
        }
        let session = self.lock();
        DeferredStep::Running(session.revision.wrapping_add(u64::from(session.progress.done) << 32))
    }

    fn abandon(&self) {
        *self.1.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.lock().abandon_stale();
    }
}

/// 🪜️ The retained plan and cursor of a cooperative background run on a thread-less target.
struct Stepping {
    plan: Plan,
    cursor: usize,
    serial: u64,
}

impl<S: UnitSource> SharedEvaluation<S>
where
    S::Document: PartialEq,
{
    pub fn new(document: S::Document) -> Self {
        let session = EvaluationSession::open(document);
        let handle = session.cancel_handle();
        Self(std::sync::Mutex::new(session), std::sync::Mutex::new(None), handle)
    }

    fn settle(session: &mut EvaluationSession<S>, plan: &Plan) -> Arc<CheckReport> {
        session.run(plan, &mut |_| {});
        session.shared_report()
    }

    /// ✍️ Committed edit: supersedes in-flight work, re-runs only the affected units under the caller's own `token` (the shared cancel handle cannot truncate it; cancelling `token` stops it and leaves the unfinished units stale) and returns the report.
    pub fn commit(&self, document: S::Document, changed: &ChangedSet, focus: &[EntityRef], token: &CancelToken) -> Arc<CheckReport> {
        let mut session = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut plan = session.update(document, changed, focus);
        plan.token = token.clone();
        Self::settle(&mut session, &plan)
    }

    /// 🖼️ Report for exactly `document`: served from the memo when the session is current, otherwise caught up with a full-change plan whose unchanged units are skipped by read hash. It runs under the caller's own `token` (`CancelToken::never()` only where nothing can cancel, such as a test), so cancelling that token stops it and leaves the unfinished units stale, while a `cancel` of the shared handle (the live paint, another window) never reaches it.
    pub fn report_for(&self, document: &S::Document, token: &CancelToken) -> Arc<CheckReport> {
        let mut session = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut plan = if session.document() == document {
            session.plan(&ChangedSet::default(), &[], token.clone())
        } else {
            let plan = session.update(document.clone(), &ChangedSet::all(), &[]);
            session.mark_foreign_baseline();
            plan
        };
        plan.token = token.clone();
        Self::settle(&mut session, &plan)
    }


    fn lock(&self) -> std::sync::MutexGuard<'_, EvaluationSession<S>> {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn try_paint_lock(&self) -> Option<std::sync::MutexGuard<'_, EvaluationSession<S>>> {
        match self.0.try_lock() {
            Ok(session) => Some(session),
            Err(std::sync::TryLockError::Poisoned(error)) => Some(error.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => None,
        }
    }

    /// 🎟️ Admits a selected run on the held document while the caller proves source authority.
    pub fn admit_selected<'a>(&'a self, document: &S::Document, selected: Option<&'a [String]>, token: &CancelToken, current: &dyn Fn() -> bool) -> Result<SharedSelectedSession<'a, S>, &'static str> {
        let run = self.lock().admit_selected(document, selected, token, current)?;
        Ok(SharedSelectedSession { session: self, run })
    }

    /// 🎟️ Moves command-owned IDs into an owned selected run; refusal returns the same IDs to the caller.
    pub fn admit_selected_owned(self: &Arc<Self>, source: EvaluationSource, selected: Option<Vec<String>>, token: &CancelToken, current: &dyn Fn() -> bool) -> Result<OwnedSharedSelectedSession<S>, (&'static str, Option<Vec<String>>)> {
        let run = self.lock().admit_selected_owned(source, selected, token, current)?;
        Ok(OwnedSharedSelectedSession { session: std::mem::ManuallyDrop::new(Some(self.clone())), run: std::mem::ManuallyDrop::new(Some(run)) })
    }

    /// 🧵️ Non-blocking edit: cheap units settle inline, T2 units continue on a worker thread that holds the session only between units; `report_now` serves the partially settled report meanwhile and the next `commit*`/`report_for`/`cancel` supersedes the worker (latest wins).
    pub fn commit_background(self: &Arc<Self>, document: S::Document, changed: &ChangedSet, focus: &[EntityRef]) -> Worker
    where
        S: 'static,
        S::Document: Sync + 'static,
    {
        let (plan, serial) = {
            let mut session = self.lock();
            let plan = session.update(document, changed, focus);
            session.in_flight = true;
            (plan, session.serial)
        };
        self.spawn_background(plan, serial)
    }

    fn spawn_background(self: &Arc<Self>, plan: Plan, serial: u64) -> Worker
    where
        S: 'static,
        S::Document: Sync + 'static,
    {
        let shared = self.clone();
        Worker::spawn(move || {
            let mut cursor = 0;
            let early = {
                let mut session = shared.lock();
                (session.serial == serial).then(|| session.begin_cheap(&plan, &mut cursor, &mut |_| {})).flatten()
            };
            let outcome = early.unwrap_or_else(|| loop {
                let fetched = {
                    let mut session = shared.lock();
                    if session.serial != serial { break RunOutcome::Cancelled; }
                    session.fetch(&plan, &mut cursor)
                };
                let job = match fetched {
                    Fetched::Done(outcome) => break outcome,
                    Fetched::Job(job) => job,
                };
                let results = (job.unit.run)(&job.document, &mut SharedTick(&shared.0, &job.token, serial), &job.token);
                let mut session = shared.lock();
                if session.serial != serial || !session.complete(&job, results, &mut cursor) {
                    break RunOutcome::Cancelled;
                }
            });
            let mut session = shared.lock();
            if session.serial == serial {
                session.in_flight = false;
                session.finish(outcome, &mut |_| {})
            } else {
                RunOutcome::Cancelled
            }
        })
    }

    /// 🧵️ Background catch-up for exactly `document`: `None` when the session is already settled on it or a worker is already settling it (repeated paints never restart a running worker).
    pub fn background(self: &Arc<Self>, document: &S::Document) -> Option<Worker>
    where
        S: 'static,
        S::Document: Sync + 'static,
    {
        let current = {
            let session = self.lock();
            session.document() == document && (session.is_settled() || session.in_flight)
        };
        (!current).then(|| self.commit_background(document.clone(), &ChangedSet::all(), &[]))
    }

    /// 🪪️ Atomically adopts a committed paint and binds its source, refusing an older conflicting observation.
    pub fn background_from_source(self: &Arc<Self>, document: &S::Document, source: EvaluationSource) -> Result<Option<Worker>, &'static str>
    where
        S: 'static,
        S::Document: Sync + 'static,
    {
        let (plan, serial) = {
            let Some(mut session) = self.try_paint_lock() else { return Ok(None); };
            if !session.allows_source(source) || session.committed_source == Some(source) && session.document() != document { return Err("evaluation-source-stale"); }
            if session.document() == document && (session.is_settled() || session.in_flight) {
                session.bind_source(document, source); return Ok(None);
            }
            let plan = session.paint_plan(document);
            session.bind_source(document, source); session.in_flight = true;
            (plan, session.serial)
        };
        Ok(Some(self.spawn_background(plan, serial)))
    }

    /// 🪜️ Cooperative background catch-up for a target without threads: advances the retained plan unit by unit until `budget` has elapsed and keeps the rest for the next call, so one call never runs the whole slow evaluation; returns whether the session is settled on `document`. A unit is the granule: one slow unit still runs to its end.
    pub fn step_background(&self, document: &S::Document, budget: std::time::Duration) -> bool
    where
        S::Document: PartialEq,
    {
        self.step_background_from_source(document, budget, None).unwrap_or(false)
    }

    /// 🪪️ Advances cooperative paint under an optional committed source, refusing older conflicting observations.
    pub fn step_background_from_source(&self, document: &S::Document, budget: std::time::Duration, source: Option<EvaluationSource>) -> Result<bool, &'static str> {
        let deadline = std::time::Instant::now() + budget;
        let mut stepping = self.1.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        {
            let mut session = self.lock();
            if let Some(source) = source {
                if !session.allows_source(source) || session.committed_source == Some(source) && session.document() != document { return Err("evaluation-source-stale"); }
                if session.document() == document { session.bind_source(document, source); }
                observe_source(source);
            }
            if stepping.as_ref().is_some_and(|run| run.serial != session.serial || session.document() != document) {
                if stepping.as_ref().is_some_and(|run| run.serial == session.serial) { session.in_flight = false; }
                *stepping = None;
            }
            if stepping.is_none() {
                if session.document() == document && (session.is_settled() || session.in_flight) {
                    return Ok(session.is_settled());
                }
                let plan = session.paint_plan(document);
                if let Some(source) = source { session.bind_source(document, source); }
                session.in_flight = true;
                let serial = session.serial;
                let mut cursor = 0;
                if let Some(outcome) = session.begin_cheap(&plan, &mut cursor, &mut |_| {}) {
                    session.in_flight = false;
                    session.finish(outcome, &mut |_| {});
                    return Ok(session.is_settled());
                }
                *stepping = Some(Stepping { plan, cursor, serial });
            }
        }
        while let Some(run) = stepping.as_mut() {
            let fetched = {
                let mut session = self.lock();
                if session.serial != run.serial { *stepping = None; return Ok(session.is_settled()); }
                session.fetch(&run.plan, &mut run.cursor)
            };
            match fetched {
                Fetched::Done(outcome) => {
                    let mut session = self.lock();
                    if session.serial == run.serial {
                        session.in_flight = false;
                        session.finish(outcome, &mut |_| {});
                    }
                    *stepping = None;
                }
                Fetched::Job(job) => {
                    let results = (job.unit.run)(&job.document, &mut SharedTick(&self.0, &job.token, run.serial), &job.token);
                    let completed = {
                        let mut session = self.lock();
                        if session.serial != run.serial { false }
                        else if session.complete(&job, results, &mut run.cursor) { true }
                        else { session.in_flight = false; session.finish(RunOutcome::Cancelled, &mut |_| {}); false }
                    };
                    if !completed {
                        *stepping = None;
                    }
                }
            }
            if std::time::Instant::now() >= deadline {
                break;
            }
        }
        Ok(self.lock().is_settled())
    }

    /// 🌙️ Hands an unfinished cooperative run to the deferred work of this thread, so it continues without another paint.
    pub fn defer_unsettled(self: &Arc<Self>)
    where
        S: 'static,
        S::Document: 'static,
    {
        if self.1.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_some() {
            let work: Arc<dyn DeferredWork> = self.clone();
            semio_framework_job::deferred::defer_work(Arc::downgrade(&work));
        }
    }

    /// 🪪️ Returns a partial or settled report only for the committed source held by this session.
    pub fn report_from_source(&self, source: EvaluationSource) -> Option<(Arc<CheckReport>, bool)> {
        let session = self.try_paint_lock()?;
        (session.committed_source == Some(source)).then(|| (session.shared_report(), session.is_settled()))
    }

    /// 👀️ The merged report as it stands, without running anything (units still pending keep their previous results).
    pub fn report_now(&self) -> Arc<CheckReport> {
        self.lock().shared_report()
    }

    /// ✅️ Whether the retained report is the full evaluation of the latest document.
    pub fn settled(&self) -> bool {
        self.lock().is_settled()
    }

    /// 💤️ Whether no evaluation holds the session right now.
    pub fn is_idle(&self) -> bool {
        self.0.try_lock().is_ok()
    }

    /// 🛑️ The cancel handle of the session, read without the session lock: a cancel never waits behind the evaluation it is meant to stop.
    pub fn cancel_handle(&self) -> CancelHandle {
        self.2.clone()
    }

    /// 📊️ Observes progress without blocking a paint behind a running aggregate merge.
    pub fn progress_for_paint(&self) -> EvalProgress {
        self.try_paint_lock().map_or_else(EvalProgress::default, |session| session.progress().clone())
    }

    /// 📊️ Progress of the latest run, for the transient lane.
    pub fn progress(&self) -> EvalProgress {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).progress().clone()
    }

    /// 🔢️ Number of unit runs the session has finished.
    pub fn revision(&self) -> u64 {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).revision()
    }

    /// 🧪️ Observes one memo only when it belongs to the exact committed source.
    #[cfg(feature = "test-support")]
    pub fn test_memo(&self, source: EvaluationSource, id: &str) -> Option<(u64, u64, Vec<CheckResult>)> {
        let session = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if session.committed_source != Some(source) { return None; }
        let (_, (hash, rows)) = session.memo.iter().find(|(unit, _)| unit.0 == id)?;
        Some((session.revision, *hash, rows.clone()))
    }
}


/// 🪪️ Who asks for a live evaluation and how it can be stopped: the `owner` (the framework window id of a paint, a reserved `instance:` key where no window exists) leases its own retained session, and `token` stops that request alone.
#[derive(Clone, Debug)]
pub struct LiveRequest {
    owner: Arc<str>,
    token: CancelToken,
    source: Option<EvaluationSource>,
}

impl LiveRequest {
    /// 🔑️ Prefix of the owner of work that belongs to no window (history, tools, commands).
    pub const INSTANCE_PREFIX: &'static str = "instance:";

    pub fn new(owner: impl AsRef<str>, token: CancelToken) -> Self {
        Self { owner: Arc::from(owner.as_ref()), token, source: None }
    }

    /// 🪟️ The request of a paint of the window `window_id` (the panel when it has none); a paint is bounded by its budget and superseded through [`LiveRequest::owner`], so its token never cancels.
    pub fn painting(window_id: Option<&str>) -> Self {
        Self::new(window_id.map_or_else(|| "panel".to_owned(), |id| format!("window:{id}")), CancelToken::never())
    }

    /// 🧵️ The label of the calling thread (its name, else its id): the window id of a headless caller, such as a test, that owns its evaluation by thread.
    pub fn thread_label() -> String {
        let thread = std::thread::current();
        thread.name().map_or_else(|| format!("{:?}", thread.id()), str::to_owned)
    }

    /// 🧵️ The request of a paint owned by the calling thread (see [`LiveRequest::thread_label`]), so headless callers running in parallel never share a session.
    pub fn of_thread(token: CancelToken) -> Self {
        Self::new(format!("window:{}", Self::thread_label()), token)
    }

    /// 🧷️ The request of work that belongs to no window.
    pub fn instance(token: CancelToken) -> Self {
        Self::new(format!("{}main", Self::INSTANCE_PREFIX), token)
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn token(&self) -> &CancelToken {
        &self.token
    }

    /// 🪞️ The same owner under another token.
    pub fn with_token(&self, token: CancelToken) -> Self {
        Self { owner: self.owner.clone(), token, source: self.source }
    }

    /// 🪪️ Attaches the committed source of a mounted paint.
    pub fn with_source(mut self, source: Option<EvaluationSource>) -> Self { self.source = source; self }

    pub fn source(&self) -> Option<EvaluationSource> { self.source }
}

struct OwnedSession<S: UnitSource> {
    owner: Arc<str>,
    session: Arc<SharedEvaluation<S>>,
    used: u64,
    incarnation: u64,
}

/// 🎫️ A non-owning reservation. The caller retains the selected identifiers.
pub struct SelectionReservation {
    source: EvaluationSource,
    incarnation: u64,
    serial: u64,
    cancellation: u64,
    selected: Option<Vec<String>>,
    id: usize,
    unit: usize,
    terminal: Option<ReservationPoll>,
    tier: usize,
    next: usize,
    selected_index: usize,
    outstanding: Option<usize>,
}

/// 🔐️ Exact one-use inventory capability minted by a validated reservation.
pub struct PendingSelectedUnit { source: EvaluationSource, incarnation: u64, serial: u64, index: usize }

/// 🚦️ Bounded selection scanning or an exact unit ready for its trusted producer.
pub enum CandidatePoll { Busy, Pending, Ready(PendingSelectedUnit), Finished, Unsupported, Superseded, Cancelled, Unknown }

/// 📤️ The untouched producer or the exact displaced memo allocation.
pub enum Handoff<P> { Busy(P), Refused(P), Accepted(Vec<CheckResult>) }

/// 🚦️ One bounded metadata validation step; ready does not execute a check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReservationPoll { Busy, Pending, Ready, Unknown, Superseded, Cancelled }

impl SelectionReservation {
    /// 📤️ Returns the exact selected identifier allocation to its caller.
    pub fn close(self) -> Option<Vec<String>> { self.selected }
}

/// 🏊️ The retained sessions of one family, one per owner: a window leases its own session by its owner key, never by comparing documents, so two windows never evict each other and a long evaluation of one holds only its own session. The pool is bounded by [`SessionPool::MAX_OWNERS`]: past it the least recently used idle owner is dropped (a closing window drops its own through [`SessionPool::retire`]).
pub struct SessionPool<S: UnitSource> {
    owners: std::sync::Mutex<Vec<OwnedSession<S>>>,
    clock: AtomicU64,
    incarnations: AtomicU64,
}

impl<S: UnitSource> SessionPool<S>
where
    S::Document: PartialEq,
{
    /// 🔢️ Owners kept at once.
    pub const MAX_OWNERS: usize = 16;

    pub fn new() -> Self {
        Self { owners: std::sync::Mutex::new(Vec::new()), clock: AtomicU64::new(0), incarnations: AtomicU64::new(0) }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<OwnedSession<S>>> {
        self.owners.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// 🎫️ The session of `owner`, opened on `fresh` when the owner is new.
    pub fn session_of(&self, owner: &str, fresh: impl FnOnce() -> S::Document) -> Arc<SharedEvaluation<S>> {
        let used = self.clock.fetch_add(1, Ordering::Relaxed);
        let mut owners = self.lock();
        if let Some(known) = owners.iter_mut().find(|known| &*known.owner == owner) {
            known.used = used;
            return known.session.clone();
        }
        if owners.len() >= Self::MAX_OWNERS {
            if let Some(oldest) = owners.iter().enumerate().filter(|(_, known)| known.session.is_idle()).min_by_key(|(_, known)| known.used).map(|(index, _)| index) {
                owners.swap_remove(oldest).session.cancel_handle().cancel();
            }
        }
        let session = Arc::new(SharedEvaluation::new(fresh()));
        let incarnation = self.incarnations.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| value.checked_add(1)).expect("session incarnation exhausted");
        owners.push(OwnedSession { owner: Arc::from(owner), session: session.clone(), used, incarnation });
        session
    }

    /// 🎟️ Reserves an existing window without cloning or exporting its session owner.
    pub fn reserve_window(&self, window: &str, source: EvaluationSource, selected: Option<Vec<String>>, current: &dyn Fn() -> bool) -> Result<SelectionReservation, (ReservationPoll, Option<Vec<String>>)> {
        let owners = match self.owners.try_lock() { Ok(owners) => owners, Err(_) => return Err((ReservationPoll::Busy, selected)) };
        let Some(owner) = owners.iter().find(|owner| owner.owner.strip_prefix("window:") == Some(window)) else { return Err((ReservationPoll::Superseded, selected)); };
        let mut session = match owner.session.0.try_lock() { Ok(session) => session, Err(_) => return Err((ReservationPoll::Busy, selected)) };
        if session.committed_source != Some(source) || !current() { return Err((ReservationPoll::Superseded, selected)); }
        if session.in_flight || !session.stale.is_empty() || !session.progress.running.is_empty() { return Err((ReservationPoll::Busy, selected)); }
        let Some(serial) = session.serial.checked_add(1) else { return Err((ReservationPoll::Superseded, selected)); };
        let cancellation = session.handle.supersede_generation();
        session.serial = serial;
        session.selected_active = None;
        session.in_flight = false;
        Ok(SelectionReservation { source, incarnation: owner.incarnation, serial, cancellation, selected, id: 0, unit: 0, terminal: None, tier: 0, next: 0, selected_index: 0, outstanding: None })
    }

    /// 🔎️ Rechecks pool membership and validates at most one inventory entry without executing a unit.
    pub fn poll_window(&self, window: &str, reservation: &mut SelectionReservation, cancelled: bool) -> ReservationPoll {
        let owners = match self.owners.try_lock() { Ok(owners) => owners, Err(_) => return ReservationPoll::Busy };
        let Some(owner) = owners.iter().find(|owner| owner.owner.strip_prefix("window:") == Some(window) && owner.incarnation == reservation.incarnation) else { return ReservationPoll::Superseded; };
        let session = match owner.session.0.try_lock() { Ok(session) => session, Err(_) => return ReservationPoll::Busy };
        if session.committed_source != Some(reservation.source) || session.serial != reservation.serial { return ReservationPoll::Superseded; }
        if let Some(terminal) = reservation.terminal { return terminal; }
        if cancelled || session.handle.generation() != reservation.cancellation {
            reservation.terminal = Some(ReservationPoll::Cancelled);
            return ReservationPoll::Cancelled;
        }
        let Some(ids) = reservation.selected.as_ref() else { return ReservationPoll::Ready; };
        let Some(id) = ids.get(reservation.id) else { return ReservationPoll::Ready; };
        let Some(unit) = session.units.get(reservation.unit) else {
            reservation.terminal = Some(ReservationPoll::Unknown);
            return ReservationPoll::Unknown;
        };
        if unit.id.0 == *id { reservation.id += 1; reservation.unit = 0; } else { reservation.unit += 1; }
        ReservationPoll::Pending
    }

    /// 🔎️ Mints only the next selected inventory entry, in stable tier order, for the named registered producer.
    pub fn candidate_window(&self, window: &str, reservation: &mut SelectionReservation, expected: &str, cancelled: bool, current: &dyn Fn() -> bool) -> CandidatePoll {
        match self.poll_window(window, reservation, cancelled) {
            ReservationPoll::Busy => return CandidatePoll::Busy,
            ReservationPoll::Pending => return CandidatePoll::Pending,
            ReservationPoll::Unknown => return CandidatePoll::Unknown,
            ReservationPoll::Superseded => return CandidatePoll::Superseded,
            ReservationPoll::Cancelled => return CandidatePoll::Cancelled,
            ReservationPoll::Ready => {}
        }
        let owners = match self.owners.try_lock() { Ok(owners) => owners, Err(_) => return CandidatePoll::Busy };
        let Some(owner) = owners.iter().find(|owner| owner.owner.strip_prefix("window:") == Some(window) && owner.incarnation == reservation.incarnation) else { return CandidatePoll::Superseded; };
        let session = match owner.session.0.try_lock() { Ok(session) => session, Err(_) => return CandidatePoll::Busy };
        if session.committed_source != Some(reservation.source) || session.serial != reservation.serial || !current() { return CandidatePoll::Superseded; }
        if cancelled || session.handle.generation() != reservation.cancellation { return CandidatePoll::Cancelled; }
        if reservation.outstanding.is_some() { return CandidatePoll::Pending; }
        let tiers = [CostTier::T0, CostTier::T1, CostTier::T2];
        let Some(tier) = tiers.get(reservation.tier) else { return CandidatePoll::Finished; };
        let Some(unit) = session.units.get(reservation.next) else { reservation.tier += 1; reservation.next = 0; reservation.selected_index = 0; return CandidatePoll::Pending; };
        if unit.tier != *tier { reservation.next += 1; reservation.selected_index = 0; return CandidatePoll::Pending; }
        if let Some(ids) = reservation.selected.as_ref() {
            let Some(id) = ids.get(reservation.selected_index) else { reservation.next += 1; reservation.selected_index = 0; return CandidatePoll::Pending; };
            if unit.id.0 != *id { reservation.selected_index += 1; return CandidatePoll::Pending; }
        }
        if unit.id.0 != expected { return CandidatePoll::Unsupported; }
        reservation.outstanding = Some(reservation.next);
        CandidatePoll::Ready(PendingSelectedUnit { source: reservation.source, incarnation: reservation.incarnation, serial: reservation.serial, index: reservation.next })
    }

    /// 🫴️ Trusted registered Work transfers a completed typed producer in one nonallocating move; no producer work runs here.
    pub fn handoff_window<P>(&self, window: &str, reservation: &mut SelectionReservation, pending: &PendingSelectedUnit, producer: P, cancelled: bool, current: &dyn Fn() -> bool, transfer: impl FnOnce(P) -> Result<Vec<CheckResult>, P>) -> Handoff<P> {
        let owners = match self.owners.try_lock() { Ok(owners) => owners, Err(_) => return Handoff::Busy(producer) };
        let Some(owner) = owners.iter().find(|owner| owner.owner.strip_prefix("window:") == Some(window) && owner.incarnation == reservation.incarnation) else { return Handoff::Refused(producer); };
        let mut session = match owner.session.0.try_lock() { Ok(session) => session, Err(_) => return Handoff::Busy(producer) };
        if pending.source != reservation.source || pending.incarnation != reservation.incarnation || pending.serial != reservation.serial || reservation.outstanding != Some(pending.index) || session.committed_source != Some(reservation.source) || session.serial != reservation.serial || cancelled || session.handle.generation() != reservation.cancellation || !current() { return Handoff::Refused(producer); }
        let Some(revision) = session.revision.checked_add(1) else { return Handoff::Refused(producer); };
        let EvaluationSession { units, memo, stale, .. } = &mut *session;
        let Some(unit) = units.get(pending.index) else { return Handoff::Refused(producer); };
        if stale.contains(&unit.id) { return Handoff::Refused(producer); }
        let Some((_, previous)) = memo.get_mut(&unit.id) else { return Handoff::Refused(producer); };
        let produced = match transfer(producer) { Ok(produced) => produced, Err(producer) => return Handoff::Refused(producer) };
        let displaced = std::mem::replace(previous, produced);
        session.revision = revision;
        session.selected_handoff = Some((reservation.source, revision));
        reservation.outstanding = None;
        reservation.next += 1;
        reservation.selected_index = 0;
        Handoff::Accepted(displaced)
    }

    /// ✅️ Reads an accepted selected handoff after its exact committed report has been merged.
    pub fn selected_revision(&self, request: &LiveRequest, report: &CheckReport) -> Option<u64> {
        let source = request.source()?;
        let owners = self.owners.try_lock().ok()?;
        let owner = owners.iter().find(|owner| &*owner.owner == request.owner())?;
        let session = owner.session.0.try_lock().ok()?;
        let (accepted_source, revision) = session.selected_handoff?;
        (accepted_source == source && session.committed_source == Some(source) && session.revision == revision && session.merged == revision && std::ptr::eq(session.report.as_ref(), report)).then_some(revision)
    }

    /// 👀️ The session of `owner` if it has one; the document-less reads (`report_now`, `settled`, `progress`) never open a session.
    pub fn peek(&self, owner: &str) -> Option<Arc<SharedEvaluation<S>>> {
        self.lock().iter().find(|known| &*known.owner == owner).map(|known| known.session.clone())
    }

    /// 🛑️ Cancels the background work of `owner` alone.
    pub fn cancel(&self, owner: &str) {
        if let Some(session) = self.peek(owner) {
            session.cancel_handle().cancel();
        }
    }

    /// 🚪️ Drops the session of a closed window and stops its work.
    pub fn retire(&self, owner: &str) {
        let dropped = {
            let mut owners = self.lock();
            owners.iter().position(|known| &*known.owner == owner).map(|index| owners.swap_remove(index))
        };
        if let Some(known) = dropped {
            known.session.cancel_handle().cancel();
        }
    }

    /// 🔢️ Owners holding a session.
    pub fn len(&self) -> usize {
        self.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }
}

impl<S: UnitSource> Default for SessionPool<S>
where
    S::Document: PartialEq,
{
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod reservation_lock_tests;
