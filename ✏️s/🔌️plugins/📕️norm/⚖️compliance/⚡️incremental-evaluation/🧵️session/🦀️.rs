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


/// 📦️ One unit run detached from the session lock: the worker takes it, runs it without holding the session, and hands the results back through `complete`.
pub struct Job<D> {
    unit: CheckUnit<D>,
    hash: u64,
    document: D,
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
    document: S::Document,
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
    serial: u64,
    in_flight: bool,
    progress: EvalProgress,
    source: PhantomData<fn() -> S>,
}

impl<S: UnitSource> EvaluationSession<S> {
    pub fn open(document: S::Document) -> Self {
        let mut session = Self {
            value: Arc::new(DslValue::Null),
            hashes: ReadHashes::default(),
            document,
            units: Vec::new(),
            graph: EntityGraph::default(),
            memo: HashMap::new(),
            stale: HashSet::new(),
            foreign_baseline: false,
            handle: CancelHandle::default(),
            report: Arc::new(CheckReport::default()),
            merged: 0,
            revision: 0,
            serial: 0,
            in_flight: false,
            progress: EvalProgress::default(),
            source: PhantomData,
        };
        session.rebuild();
        session
    }

    fn rebuild(&mut self) {
        self.value = shared_value_tree(&self.document);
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
        self.in_flight = false;
        self.document = document;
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
        let current = &self.units[planned.index];
        let hash = self.hashes.of(&self.value, &current.reads);
        let valid = !self.stale.contains(&current.id) && self.memo.get(&current.id).is_some_and(|(known, _)| *known == hash);
        let mut done = UnitDone { id: current.id.clone(), rerun: !valid, checks: Vec::new() };
        if !valid {
            let unit = current.clone();
            self.progress.running = vec![unit.id.clone()];
            sink(SessionEvent::Progress(self.progress.clone()));
            let results = (unit.run)(&self.document, &mut Tick { unit: &unit.id, sink }, &plan.token);
            if plan.token.is_cancelled() {
                return Advance::Cancelled;
            }
            done.checks = results.clone();
            self.memo.insert(unit.id.clone(), (hash, results));
            self.stale.remove(&unit.id);
            self.revision += 1;
        }
        *cursor += 1;
        self.progress.done = *cursor as u32;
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
        self.stale.is_empty() && self.progress.running.is_empty()
    }

    /// ▶️ Runs the plan to completion or until its token is cancelled; finished units are kept, the rest stay stale.
    pub fn run(&mut self, plan: &Plan, sink: &mut dyn FnMut(SessionEvent)) -> RunOutcome {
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


struct SharedTick<'a, S: UnitSource>(&'a std::sync::Mutex<EvaluationSession<S>>);

impl<S: UnitSource> Progress for SharedTick<'_, S> {
    fn report(&mut self, fraction: f32) {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).progress.running_permille = (fraction.clamp(0.0, 1.0) * 1000.0) as u16;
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

    /// 🧵️ Non-blocking edit: cheap units settle inline, T2 units continue on a worker thread that holds the session only between units; `report_now` serves the partially settled report meanwhile and the next `commit*`/`report_for`/`cancel` supersedes the worker (latest wins).
    pub fn commit_background(self: &Arc<Self>, document: S::Document, changed: &ChangedSet, focus: &[EntityRef]) -> Worker
    where
        S: 'static,
        S::Document: 'static,
    {
        let (plan, serial) = {
            let mut session = self.lock();
            let plan = session.update(document, changed, focus);
            session.in_flight = true;
            (plan, session.serial)
        };
        let shared = self.clone();
        Worker::spawn(move || {
            let mut cursor = 0;
            let early = {
                let mut session = shared.lock();
                (session.serial == serial).then(|| session.begin_cheap(&plan, &mut cursor, &mut |_| {})).flatten()
            };
            let outcome = early.unwrap_or_else(|| loop {
                let fetched = shared.lock().fetch(&plan, &mut cursor);
                let job = match fetched {
                    Fetched::Done(outcome) => break outcome,
                    Fetched::Job(job) => job,
                };
                let results = (job.unit.run)(&job.document, &mut SharedTick(&shared.0), &job.token);
                if !shared.lock().complete(&job, results, &mut cursor) {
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
        S::Document: 'static,
    {
        let current = {
            let session = self.lock();
            session.document() == document && (session.is_settled() || session.in_flight)
        };
        (!current).then(|| self.commit_background(document.clone(), &ChangedSet::all(), &[]))
    }

    /// 🪜️ Cooperative background catch-up for a target without threads: advances the retained plan unit by unit until `budget` has elapsed and keeps the rest for the next call, so one call never runs the whole slow evaluation; returns whether the session is settled on `document`. A unit is the granule: one slow unit still runs to its end.
    pub fn step_background(&self, document: &S::Document, budget: std::time::Duration) -> bool
    where
        S::Document: PartialEq,
    {
        let deadline = std::time::Instant::now() + budget;
        let mut stepping = self.1.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        {
            let mut session = self.lock();
            if stepping.is_some() && session.document() != document {
                *stepping = None;
                session.in_flight = false;
            }
            if stepping.is_none() {
                if session.document() == document && (session.is_settled() || session.in_flight) {
                    return session.is_settled();
                }
                let plan = session.update(document.clone(), &ChangedSet::all(), &[]);
                session.in_flight = true;
                let serial = session.serial;
                let mut cursor = 0;
                if let Some(outcome) = session.begin_cheap(&plan, &mut cursor, &mut |_| {}) {
                    session.in_flight = false;
                    session.finish(outcome, &mut |_| {});
                    return session.is_settled();
                }
                *stepping = Some(Stepping { plan, cursor, serial });
            }
        }
        while let Some(run) = stepping.as_mut() {
            let fetched = self.lock().fetch(&run.plan, &mut run.cursor);
            match fetched {
                Fetched::Done(outcome) => {
                    let mut session = self.lock();
                    session.in_flight = false;
                    if session.serial == run.serial {
                        session.finish(outcome, &mut |_| {});
                    }
                    *stepping = None;
                }
                Fetched::Job(job) => {
                    let results = (job.unit.run)(&job.document, &mut SharedTick(&self.0), &job.token);
                    if !self.lock().complete(&job, results, &mut run.cursor) {
                        self.lock().in_flight = false;
                        *stepping = None;
                    }
                }
            }
            if std::time::Instant::now() >= deadline {
                break;
            }
        }
        self.lock().is_settled()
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

    /// 📊️ Progress of the latest run, for the transient lane.
    pub fn progress(&self) -> EvalProgress {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).progress().clone()
    }

    /// 🔢️ Number of unit runs the session has finished.
    pub fn revision(&self) -> u64 {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).revision()
    }
}


/// 🪪️ Who asks for a live evaluation and how it can be stopped: the `owner` (the framework window id of a paint, a reserved `instance:` key where no window exists) leases its own retained session, and `token` stops that request alone.
#[derive(Clone, Debug)]
pub struct LiveRequest {
    owner: Arc<str>,
    token: CancelToken,
}

impl LiveRequest {
    /// 🔑️ Prefix of the owner of work that belongs to no window (history, tools, commands).
    pub const INSTANCE_PREFIX: &'static str = "instance:";

    pub fn new(owner: impl AsRef<str>, token: CancelToken) -> Self {
        Self { owner: Arc::from(owner.as_ref()), token }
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
        Self { owner: self.owner.clone(), token }
    }
}

struct OwnedSession<S: UnitSource> {
    owner: Arc<str>,
    session: Arc<SharedEvaluation<S>>,
    used: u64,
}

/// 🏊️ The retained sessions of one family, one per owner: a window leases its own session by its owner key, never by comparing documents, so two windows never evict each other and a long evaluation of one holds only its own session. The pool is bounded by [`SessionPool::MAX_OWNERS`]: past it the least recently used idle owner is dropped (a closing window drops its own through [`SessionPool::retire`]).
pub struct SessionPool<S: UnitSource> {
    owners: std::sync::Mutex<Vec<OwnedSession<S>>>,
    clock: AtomicU64,
}

impl<S: UnitSource> SessionPool<S>
where
    S::Document: PartialEq,
{
    /// 🔢️ Owners kept at once.
    pub const MAX_OWNERS: usize = 16;

    pub fn new() -> Self {
        Self { owners: std::sync::Mutex::new(Vec::new()), clock: AtomicU64::new(0) }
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
        owners.push(OwnedSession { owner: Arc::from(owner), session: session.clone(), used });
        session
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
