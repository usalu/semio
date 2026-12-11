//! ⚙️ The publish and follow core of a replica in Rust: local changes of explicit paths become journal events, journal events of other origins become files of the worktree; the same scenarios as the TypeScript daemon (`🧬️schema/🔣️.json`) play against both.
//! @see ./🧪️tests/🧫️fixtures/🌐️scenarios.json

use semio_framework_replica_boundary::{hash::hash_file, ignore::Ignore, policy::{link_refusal, refuse_path, shared}};
use semio_framework_replica_packgate::loose::loose_object_id;
use semio_framework_replica_journal::{append::append_events, blob::{store_blob, StoreOptions}, event::{Entry, Event, Kind, Operation}, hlc::{self, Clock}, read::read_event_spans, store::{ensure_directory, list_origins, store_paths}, Cancelled, Error as JournalError};
use semio_framework_replica_tiers::{fallback_code, held_stays_held, jump_leftover, ring_depth, ring_holds, ring_paths, ring_push, ring_save_seconds, ring_saved, JUMP_MEMO, RING_MEMO, echo_revert_verdict, echo_revert_window_seconds, minimum_publish_code, publish_check_seconds, publish_gate_verdict, stale_base_horizon_seconds, stale_base_is_stale, stale_base_slack_seconds, EchoRecord, EchoVerdict, PublishGate, PublishObservation};
use semio_framework_watch_policy::{Admit, ChurnGate};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet, HashMap, HashSet}, fs, io, path::{Path, PathBuf}, rc::Rc, sync::LazyLock};

#[path = "🛬️follow/🦀️.rs"]
pub mod follow;
#[path = "🧬️lineage/🦀️.rs"]
pub mod lineage;
#[path = "🔏️rules/🦀️.rs"]
pub mod rules;
#[path = "🌿️stage/🦀️.rs"]
pub mod stage;
#[path = "🧯️gate/🦀️.rs"]
pub mod gate;
#[path = "💽️persist/🦀️.rs"]
pub mod persist;
#[path = "../⚓️durable/🦀️.rs"]
pub mod durable;
#[path = "🚧️faults/🦀️.rs"]
pub mod faults;
#[path = "../🧵️module-hold/🦀️.rs"]
pub mod module_hold;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const CASE_TEXTS: &str = include_str!("../🔠️case-guard/📖️texts/🔣️.json");

/// 🔠️ The case-insensitive key of a path: the checked-in fold of the boundary (NFC, the Unicode case-fold table, NFC again); twin of `foldPathV1`.
pub fn fold_path(path: &str) -> String { semio_framework_replica_boundary::fold::fold_name(path) }

/// 🥇️ Tells whether the entry `path` at `hlc` ranks above the clashing entry `other` at `other_hlc`: a composed (NFC) spelling always ranks above a decomposed one, otherwise the newer hlc ranks higher; twin of `outranksV1`.
pub fn spelling_outranks(path: &str, hlc: &str, other: &str, other_hlc: &str) -> bool {
    use semio_framework_replica_boundary::normalize::nfc;
    let composed = nfc(path) == path;
    if composed != (nfc(other) == other) { composed } else { hlc > other_hlc }
}

/// 🔠️ The finding for a refused put of `path` beside its live `twin`, in English and German; twin of `caseCollisionFindingV1`.
pub fn case_collision_finding(path: &str, twin: &str) -> (String, String) {
    let texts: Value = serde_json::from_str(CASE_TEXTS).unwrap_or(Value::Null);
    let message = &texts["messages"]["finding.case-collision"];
    let fill = |language: &str| message[language].as_str().unwrap_or_default().replace("{path}", path).replace("{twin}", twin);
    (fill("en"), fill("de"))
}

/// 🔠️ One rename of a case-only plan: in `directory` (relative, empty for the root) the entry `from` becomes `to`; twin of `CaseRenameStepV1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseRenameStep { pub directory: String, pub from: String, pub to: String }

/// 🔠️ The renames that make the disk spell `target` exactly as given: a component listed under another spelling of its fold is renamed (a directory takes its subtree along), one listed exactly is kept, one nothing lists ends the walk; twin of `caseRenamePlanV1`, the same vectors.
pub fn case_rename_plan(target: &str, listing: &dyn Fn(&str) -> Vec<String>) -> Vec<CaseRenameStep> {
    let (mut steps, mut directory, mut held) = (Vec::new(), String::new(), String::new());
    let below = |base: &str, name: &str| if base.is_empty() { name.to_owned() } else { format!("{base}/{name}") };
    for component in target.split('/') {
        let names = listing(&held);
        let mut name = component.to_owned();
        if !names.iter().any(|item| item == component) {
            let key = fold_path(component);
            let Some(found) = names.iter().find(|item| fold_path(item) == key) else { break };
            steps.push(CaseRenameStep { directory: directory.clone(), from: found.clone(), to: component.to_owned() });
            name = found.clone();
        }
        directory = below(&directory, component);
        held = below(&held, &name);
    }
    steps
}

/// 🔠️ Renames what the disk holds under another spelling of `target` to its spelling, every step through a temporary name in the same directory; returns the steps done; twin of `renameCaseV1`.
pub fn rename_case(root: &Path, target: &str) -> io::Result<Vec<CaseRenameStep>> {
    let at = |directory: &str| directory.split('/').filter(|part| !part.is_empty()).fold(root.to_path_buf(), |path, part| path.join(part));
    let plan = case_rename_plan(target, &|directory| fs::read_dir(at(directory)).map(|entries| entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).collect()).unwrap_or_default());
    for step in &plan {
        let parent = at(&step.directory);
        let temporary = parent.join(format!(".{}-{}.case-rename", std::process::id(), step.from.len()));
        fs::rename(parent.join(&step.from), &temporary)?;
        fs::rename(&temporary, parent.join(&step.to))?;
    }
    Ok(plan)
}

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("engine schema")["definitions"]["Policy"]["const"].clone());

/// 📐️ One number of the engine policy.
pub fn policy(key: &str) -> u64 { POLICY[key].as_u64().unwrap_or_else(|| panic!("engine policy {key}")) }

/// 🚫️ Why an engine step did not complete.
#[derive(Debug)]
pub enum Error { Journal(JournalError), Io(io::Error), ClockAhead(u64), OriginTaken(String), Killed }

impl From<JournalError> for Error { fn from(error: JournalError) -> Self { Self::Journal(error) } }
impl From<io::Error> for Error { fn from(error: io::Error) -> Self { Self::Io(error) } }

/// 💥️ Numbers the mutations of an engine and lets a test kill the process at one of them, before it happened or right after it happened; once dead every further mutation fails.
#[derive(Default)]
pub struct Kill { count: std::cell::Cell<usize>, armed: std::cell::Cell<Option<(usize, bool)>>, dead: std::cell::Cell<bool>, names: std::cell::RefCell<Vec<String>> }

impl Kill {
    /// 💥️ Restarts the count at zero and forgets the death.
    pub fn reset(&self) { self.count.set(0); self.armed.set(None); self.dead.set(false); self.names.borrow_mut().clear(); }
    /// 💥️ Kills at mutation `index`, after it when `after`.
    pub fn arm(&self, index: usize, after: bool) { self.armed.set(Some((index, after))); }
    /// 🔢️ How many mutations ran since the reset.
    pub fn counted(&self) -> usize { self.count.get() }
    /// 📜️ The names of the mutations since the reset.
    pub fn named(&self) -> Vec<String> { self.names.borrow().clone() }
    /// 🔌️ Lets the process live again, as a restart does.
    pub fn revive(&self) { self.armed.set(None); self.dead.set(false); }
    pub(crate) fn point<T>(&self, name: &str, run: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> {
        if self.dead.get() { return Err(Error::Killed); }
        let index = self.count.get();
        self.count.set(index + 1);
        self.names.borrow_mut().push(name.to_owned());
        if self.armed.get() == Some((index, false)) { self.dead.set(true); return Err(Error::Killed); }
        let value = run()?;
        if self.armed.get() == Some((index, true)) { self.dead.set(true); return Err(Error::Killed); }
        Ok(value)
    }
}

/// 🔧️ The settings of one replica.
#[derive(Clone)]
pub struct Settings { pub worktree: PathBuf, pub store: PathBuf, pub origin: String, pub group: String, pub key: Option<String>, pub modeless: bool, pub now: Rc<dyn Fn() -> u64>, pub kill: Option<Rc<Kill>> }

impl Settings {
    pub(crate) fn mutate<T>(&self, name: &str, run: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> { match &self.kill { Some(kill) => kill.point(name, run), None => run() } }
}

/// 🧾️ What a replica knows of one path it applied or published.
#[derive(Clone, Debug, PartialEq)]
pub struct Known { pub entry: Entry, pub mtime_ms: f64, pub seen_ms: Option<f64> }

impl Known {
    fn racy(&self) -> bool { self.seen_ms.is_none_or(|seen| seen - self.mtime_ms < policy("racyMilliseconds") as f64) }
}

/// 📋️ What one publish turn did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report { pub scanned: u64, pub published: u64, pub deleted: u64, pub touched: u64, pub bytes: u64, pub restored: u64, pub retry: Vec<String>, pub echo: Vec<(String, String, String)>, pub stale: Vec<(String, String)>, pub collisions: Vec<(String, String)> }

/// 🪞️ One replica: its files, the manifest folded from every origin, the read cursors and the clock.
pub struct Replica {
    pub settings: Settings,
    pub files: BTreeMap<String, Known>,
    pub manifest: HashMap<String, Entry>,
    pub cursors: BTreeMap<String, semio_framework_replica_journal::event::Cursor>,
    pub clock: Clock,
    pub memos: BTreeMap<String, Vec<u8>>,
    pub ignore: Ignore,
    pub(crate) churn: ChurnGate,
    pub(crate) home: bool,
    pub(crate) dropped: HashMap<String, String>,
    pub queue: BTreeSet<String>,
    pub(crate) bases: HashMap<String, String>,
    pub(crate) lineage: lineage::Lineage,
    pub stale_refused: u64,
    pub(crate) reassert: BTreeSet<String>,
    pub(crate) reasserted: HashSet<String>,
    pub(crate) reassert_prior: HashMap<String, (Known, String)>,
    pub(crate) follow_cursor: Option<(String, String)>,
    pub gate: gate::Gate,
    pub generation: u32,
    pub paused: bool,
    pub capped: Vec<String>,
    pub latency: semio_framework_replica_tiers::Latency,
    pub sampling: bool,
    pub started_ms: u64,
    pub durability: durable::Durability,
    pub torn: durable::TornLedger,
    pub faults: faults::Faults,
    pub(crate) reader: Option<Reader>,
    pub loose: stage::LooseDrainState,
    pub echoes: HashMap<String, EchoRecord>,
    pub echo_held: HashMap<String, String>,
    pub echo_restores: HashSet<String>,
    pub publish_gates: HashMap<String, (u64, PublishGate, Option<u64>)>,
    pub module_hold: module_hold::Hold,
    pub(crate) module_cursor: Option<String>,
    pub(crate) module_stamps: HashMap<String, (u64, u64)>,
    pub(crate) ring: HashMap<String, RingState>,
    pub(crate) ring_tick: u64,
    pub(crate) ring_saved_ms: Option<(u64, bool)>,
    pub jump_ms: Option<u64>,
}

/// 🗃️ The recent-hash ring of one path: the head last seen and the contents it replaced, oldest first (schema `RecentHashRingPolicy`), with a touch counter that orders the paths for the bound and for the persist.
#[derive(Clone, Debug, Default)]
pub(crate) struct RingState { pub head: Option<String>, pub ring: Vec<String>, pub touched: u64, pub vouched: BTreeSet<String> }

/// 🪪️ The origin a hlc (`ms-counter-origin`) was minted by.
pub(crate) fn hlc_origin(hlc: &str) -> &str { hlc.splitn(3, '-').nth(2).unwrap_or("") }

/// ⏱️ The wall clock of the settings.
pub fn wall(settings: &Settings) -> u64 { (settings.now)() }

/// 🛣️ The absolute path of a worktree-relative path.
pub fn absolute(root: &Path, path: &str) -> PathBuf { path.split('/').fold(root.to_owned(), |base, part| base.join(part)) }

pub(crate) fn mtime_of(meta: &fs::Metadata) -> f64 {
    meta.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |span| span.as_secs() as f64 * 1000.0 + f64::from(span.subsec_nanos()) / 1e6)
}

impl Replica {
    /// 🧵️ Reads one bounded slice of the published modules into the importer index of the module hold, resuming where the last turn stopped and starting again after the last row.
    fn warm_modules(&mut self) {
        let policy = module_hold::Policy::standard();
        let range = match &self.module_cursor { Some(path) => self.files.range::<String, _>((std::ops::Bound::Excluded(path), std::ops::Bound::Unbounded)), None => self.files.range::<String, _>(..) };
        let (mut visited, mut last, mut rows, mut broke) = (0usize, None, Vec::new(), false);
        for (path, known) in range {
            visited += 1;
            last = Some(path.clone());
            if let Operation::Put { bytes, .. } = &known.entry.operation {
                if policy.eligible(path, *bytes) && self.module_stamps.get(path) != Some(&(known.mtime_ms as u64, *bytes)) { rows.push((path.clone(), *bytes, known.mtime_ms)); }
            }
            if visited >= policy.warm_visits || rows.len() >= policy.warm_files { broke = true; break; }
        }
        self.module_cursor = if broke { last } else { None };
        for (path, bytes, mtime_ms) in rows {
            let target = absolute(&self.settings.worktree, &path);
            let Ok(text) = fs::read_to_string(&target) else { continue };
            let facts = module_hold::parse(&text);
            self.module_hold.index.observe(&path, &facts);
            if fs::metadata(&target).is_ok_and(|meta| mtime_of(&meta) == mtime_ms) { self.module_hold.index.commit(&path, &facts); }
            self.module_stamps.insert(path, (mtime_ms as u64, bytes));
        }
    }

    /// 🗑️ Tells whether the delete of a module is held back this turn: a module that still exists on disk imports it and the hold bound has not passed; the importers that may have been fixed a moment ago are read again first.
    fn module_delete_blocks(&mut self, path: &str) -> bool {
        if !module_hold::Policy::standard().eligible(path, 0) { return false; }
        let now = wall(&self.settings);
        let Self { module_hold, settings, .. } = self;
        let exists = |candidate: &str| fs::symlink_metadata(absolute(&settings.worktree, candidate)).is_ok();
        let mut previous: Option<module_hold::Verdict> = None;
        for _ in 0..8 {
            let decision = module_hold.decide_delete(path, &exists, now);
            if decision.action != "hold" { return false; }
            let Some(importer) = decision.verdict.importer.clone() else { return true };
            if previous.as_ref() == Some(&decision.verdict) { return true; }
            previous = Some(decision.verdict);
            if let Ok(text) = fs::read_to_string(absolute(&settings.worktree, &importer)) { module_hold.index.observe(&importer, &module_hold::parse(&text)); } else { return true; }
        }
        true
    }

    /// 🧵️ Tells whether a changed module is held back this turn: it lost an export another module still imports, or imports a relative target that does not exist, and the hold bound has not passed.
    fn module_blocks(&mut self, path: &str, bytes: u64) -> bool {
        let policy = module_hold::Policy::standard();
        let (is_module, checked) = (policy.eligible(path, bytes), module_hold::syntax_eligible(policy, path, bytes));
        if !is_module && !checked { return false; }
        let Ok(text) = fs::read_to_string(absolute(&self.settings.worktree, path)) else { return false };
        let now = wall(&self.settings);
        let error = if checked { module_hold::syntax_error(policy, path, &text) } else { None };
        if error.is_some() || !is_module { return self.module_hold.decide_syntax(path, error.as_deref(), now).action == "hold"; }
        let facts = module_hold::parse(&text);
        let Self { module_hold, settings, .. } = self;
        let exists = |candidate: &str| fs::symlink_metadata(absolute(&settings.worktree, candidate)).is_ok();
        let mut previous: Option<module_hold::Verdict> = None;
        for _ in 0..8 {
            let decision = module_hold.decide(path, &facts, &exists, now);
            if decision.action != "hold" { return false; }
            let Some(importer) = decision.verdict.importer.clone().filter(|_| decision.verdict.reason == "lost-export") else { return true };
            if previous.as_ref() == Some(&decision.verdict) { return true; }
            previous = Some(decision.verdict);
            if let Ok(text) = fs::read_to_string(absolute(&settings.worktree, &importer)) { module_hold.index.observe(&importer, &module_hold::parse(&text)); } else { return true; }
        }
        true
    }
}

#[cfg(unix)]
fn executable_of(meta: &fs::Metadata) -> bool { use std::os::unix::fs::PermissionsExt; meta.permissions().mode() & 0o111 != 0 }
#[cfg(not(unix))]
fn executable_of(_: &fs::Metadata) -> bool { false }

/// 🎚️ Gives the executable bit back to a file whose content changed while the fleet records it as executable: an editor that saves atomically drops the bit, a content change alone never clears it.
#[cfg(unix)]
fn restore_executable(target: &Path) { use std::os::unix::fs::PermissionsExt; let _ = fs::set_permissions(target, fs::Permissions::from_mode(0o755)); }
#[cfg(not(unix))]
fn restore_executable(_: &Path) {}

fn never() -> bool { false }

type Read = (String, Option<semio_framework_replica_journal::event::Cursor>, Result<semio_framework_replica_journal::read::Spans, JournalError>);

/// 📖️ Reads the new events of every origin of the store behind its cursor, up to 16 origins at once: the heads sit on a share whose every stat is slow, so the rounds overlap.
fn read_all(store: &Path, cursors: BTreeMap<String, semio_framework_replica_journal::event::Cursor>) -> Result<Vec<Read>, JournalError> {
    let origins = list_origins(store)?;
    let limit = policy("readEvents") as usize;
    let jobs: Vec<(String, Option<semio_framework_replica_journal::event::Cursor>)> = origins.into_iter().map(|origin| { let cursor = cursors.get(&origin).copied(); (origin, cursor) }).collect();
    let slots: Vec<std::sync::Mutex<Option<Result<semio_framework_replica_journal::read::Spans, JournalError>>>> = jobs.iter().map(|_| std::sync::Mutex::new(None)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..jobs.len().clamp(1, 16) {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((origin, cursor)) = jobs.get(index) else { break };
                *slots[index].lock().unwrap() = Some(read_event_spans(store, origin, *cursor, None, None, Some(limit), &never as Cancelled<'_>));
            });
        }
    });
    Ok(jobs.into_iter().zip(slots).map(|((origin, cursor), slot)| (origin, cursor, slot.into_inner().unwrap().expect("every origin was read"))).collect())
}

struct Mailbox { request: std::sync::Mutex<Option<BTreeMap<String, semio_framework_replica_journal::event::Cursor>>>, wake: std::sync::Condvar, ready: std::sync::Mutex<Option<Result<Vec<Read>, JournalError>>>, stop: std::sync::atomic::AtomicBool }

/// 🔭️ The thread that reads the journals of the store while the replica serves: it reads one round per request and keeps its result until the replica takes it.
pub(crate) struct Reader { mailbox: std::sync::Arc<Mailbox>, asked: bool }

impl Reader {
    fn start(store: PathBuf) -> Self {
        let mailbox = std::sync::Arc::new(Mailbox { request: std::sync::Mutex::new(None), wake: std::sync::Condvar::new(), ready: std::sync::Mutex::new(None), stop: std::sync::atomic::AtomicBool::new(false) });
        let own = mailbox.clone();
        std::thread::spawn(move || loop {
            let cursors = {
                let mut held = own.request.lock().unwrap();
                loop {
                    if own.stop.load(std::sync::atomic::Ordering::Relaxed) { return; }
                    if let Some(cursors) = held.take() { break cursors; }
                    held = own.wake.wait(held).unwrap();
                }
            };
            let round = read_all(&store, cursors);
            *own.ready.lock().unwrap() = Some(round);
        });
        Self { mailbox, asked: false }
    }

    fn take(&mut self, cursors: &BTreeMap<String, semio_framework_replica_journal::event::Cursor>) -> Option<Result<Vec<Read>, JournalError>> {
        let round = self.mailbox.ready.lock().unwrap().take();
        if round.is_some() || !self.asked {
            self.asked = true;
            *self.mailbox.request.lock().unwrap() = Some(cursors.clone());
            self.mailbox.wake.notify_one();
        }
        round
    }
}

impl Drop for Reader {
    fn drop(&mut self) { self.mailbox.stop.store(true, std::sync::atomic::Ordering::Relaxed); self.mailbox.wake.notify_one(); }
}

impl Replica {
    /// 🔭️ From now on `refresh` reads the store on a thread of its own and folds what that thread found, so a slow store never stalls the loop.
    pub fn read_in_background(&mut self) { self.reader = Some(Reader::start(self.settings.store.clone())); }
}

impl Replica {
    /// 🚪️ Opens a replica: clears the staging directory, folds the journal of every origin into the manifest (the cursors end behind the folded events), takes the clock from the own head and adopts every path whose file already equals its manifest entry.
    pub fn open(settings: Settings) -> Result<Self, Error> {
        let tmp = settings.worktree.join(".cache").join("f").join("tmp");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp)?;
        let text = fs::read_to_string(settings.worktree.join(".gitignore")).unwrap_or_default();
        let (now, started_ms) = (settings.now.clone(), (settings.now)());
        let mut replica = Self { files: BTreeMap::new(), manifest: HashMap::new(), cursors: BTreeMap::new(), clock: Clock { ms: 0, counter: 0 }, memos: BTreeMap::new(), lineage: lineage::Lineage::default(), stale_refused: 0, reassert: BTreeSet::new(), reasserted: HashSet::new(), reassert_prior: HashMap::new(), follow_cursor: None, ignore: Ignore::compile(&text, false), churn: ChurnGate::new(move || now()), home: false, dropped: HashMap::new(), queue: BTreeSet::new(), bases: HashMap::new(), gate: gate::Gate::default(), generation: 0, paused: false, capped: Vec::new(), latency: semio_framework_replica_tiers::Latency::new(), sampling: true, started_ms, durability: durable::Durability::new(settings.worktree.join(".cache").join("f")), torn: durable::TornLedger::default(), faults: faults::Faults::default(), reader: None, loose: stage::LooseDrainState::default(), echoes: HashMap::new(), echo_held: HashMap::new(), echo_restores: HashSet::new(), publish_gates: HashMap::new(), module_hold: module_hold::Hold::default(), module_cursor: None, module_stamps: HashMap::new(), ring: HashMap::new(), ring_tick: 0, ring_saved_ms: None, jump_ms: None, settings };
        let restored = persist::load_state(&replica.settings.worktree).map_err(|text| Error::Io(io::Error::other(text)))?;
        let loaded = restored.is_some();
        if let Some(state) = restored { (replica.files, replica.manifest, replica.cursors, replica.clock, replica.memos, replica.generation) = (state.files, state.manifest, state.cursors, state.clock, state.memos, state.generation); }
        replica.load_ring();
        replica.refresh()?;
        if let Some(head) = semio_framework_replica_journal::read::read_head(&replica.settings.store, &replica.settings.origin)? {
            replica.clock = hlc::merge(replica.clock, &head.hlc, wall(&replica.settings).saturating_add(policy("futureMilliseconds")))?;
        }
        if !loaded { replica.adopt(); }
        replica.requeue();
        Ok(replica)
    }

    /// 📥️ Reads every new event of every origin behind its cursor into the manifest and returns how many events won; with a background reader (`read_in_background`) it folds what the reader found since the last call and asks it for the next round, so the call never waits for the store.
    pub fn refresh(&mut self) -> Result<usize, Error> {
        let mut won = 0;
        let batch = match &mut self.reader {
            None => Some(read_all(&self.settings.store, self.cursors.clone())?),
            Some(reader) => reader.take(&self.cursors).transpose()?,
        };
        let mut batch: Vec<_> = batch.into_iter().flatten().collect();
        let held: Vec<bool> = batch.iter().map(|(origin, _, _)| self.publisher_held(origin)).collect();
        let mut order: Vec<usize> = (0..batch.len()).collect();
        order.sort_by_key(|index| held[*index]);
        let mut slots: Vec<Option<_>> = batch.drain(..).map(Some).collect();
        for (origin, used, read) in order.into_iter().filter_map(|index| slots[index].take()) {
            if self.gate.full(&self.settings, &origin) || self.cursors.get(&origin).copied() != used { continue; }
            let spans = match read { Ok(spans) => spans, Err(JournalError::Cancelled) => return Err(Error::Journal(JournalError::Cancelled)), Err(error) => { self.read_failed(&origin, &error); continue; } };
            self.faults.resolve_reads(&origin);
            let cap = spans.events.len() >= policy("readEvents") as usize;
            self.capped.retain(|held| *held != origin);
            if cap { self.capped.push(origin.clone()); }
            let events = self.hold_stale_publisher(&origin, spans.events);
            self.fold(&origin, events)?;
            won += 1;
            self.cursors.insert(origin, spans.cursor);
        }
        if self.manifest.contains_key(".gitignore") { self.reload_ignore(); }
        Ok(won)
    }

    /// 🚪️ The minimum-publisher-code gate (schema `PublishFloorPolicy`): the events of an origin whose attestation carries a publish level below the floor are not applied and a `publish-held` finding names the origin; the attestation is read at most every `checkSeconds`, a store that cannot be read or an origin without attestation holds nothing.
    fn hold_stale_publisher(&mut self, origin: &str, events: Vec<Event>) -> Vec<Event> {
        if events.is_empty() || origin == self.settings.origin { return events; }
        let now = wall(&self.settings);
        self.refresh_publish_gate(origin, now);
        let (_, gate, level) = self.publish_gates[origin];
        if gate.admit {
            self.faults.resolve_publish_held(origin);
            return events;
        }
        let total = events.len();
        let (released, held) = self.partition_held(origin, events);
        let reason = format!("level {} below the floor {} ({} of {} events held, {} genuine puts released)", level.unwrap_or(0), minimum_publish_code(), held, total, released.len());
        self.faults.note(faults::Fault { kind: "publish-held", origin: origin.to_owned(), path: None, segment: None, byte: None, event: None, reason, since_ms: now, last_ms: now, count: 0 }, now);
        released
    }

    /// 🚪️ Whether the publish gate holds `origin` (never this origin); a held origin is folded after every other origin of a read, so its puts are judged against the heads of the others (a rebuild from empty cursors would otherwise let its base-less stale tree win).
    fn publisher_held(&mut self, origin: &str) -> bool {
        if origin == self.settings.origin { return false; }
        let now = wall(&self.settings);
        self.refresh_publish_gate(origin, now);
        !self.publish_gates[origin].1.admit
    }

    fn refresh_publish_gate(&mut self, origin: &str, now: u64) {
        let fresh = self.publish_gates.get(origin).is_some_and(|(at, _, _)| now.saturating_sub(*at) < publish_check_seconds() * 1000);
        if !fresh {
            let (observation, level) = match fs::read_to_string(self.settings.store.join("v1").join("origins").join(origin).join("attest.json")) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => (PublishObservation::Missing, None),
                Err(_) => (PublishObservation::Unreadable, None),
                Ok(text) => match serde_json::from_str::<Value>(&text) {
                    Ok(value) if value["originId"] == origin => { let level = value["publishCode"].as_u64(); (PublishObservation::Attested(level), level) }
                    _ => (PublishObservation::Unreadable, None),
                },
            };
            let (was_held, level) = match self.publish_gates.get(origin) { Some((_, gate, known)) => (!gate.admit, if matches!(observation, PublishObservation::Unreadable) { *known } else { level }), None => (false, level) };
            self.publish_gates.insert(origin.to_owned(), (now, publish_gate_verdict(observation, minimum_publish_code(), was_held, fallback_code()), level));
        }
    }

    fn audit_held(&self, row: Value) {
        let directory = self.settings.worktree.join(".cache").join("f");
        if fs::create_dir_all(&directory).is_ok() { if let Ok(mut handle) = fs::OpenOptions::new().append(true).create(true).open(directory.join("held-stale.jsonl")) { use std::io::Write; let _ = writeln!(handle, "{row}"); } }
    }

    /// 🔓️ Splits the events of an origin the publish gate holds into the puts that are released (not a stale tree, `held_stays_held`) and the number that stay held (stale puts, deletes, links, Git objects), audited in `.cache/f/held-stale.jsonl` (twin of `partitionHeldV1`).
    fn partition_held(&mut self, origin: &str, events: Vec<Event>) -> (Vec<Event>, usize) {
        let (mut release, mut held) = (Vec::new(), 0usize);
        let now = wall(&self.settings);
        for event in events {
            let plain = matches!(event.operation, Operation::Put { .. }) && !event.path.starts_with(".git/") && !event.path.starts_with(".cache/f/");
            let head = match self.manifest.get(&event.path) { Some(Entry { operation: Operation::Put { sha256, .. }, .. }) if plain => Some(sha256.clone()), _ => None };
            let ring = match head.as_deref() { Some(head) => self.ring_of(&event.path, head).ring.clone(), None => Vec::new() };
            let sha = match &event.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None };
            if plain && !held_stays_held(&ring, head.as_deref(), sha.as_deref().unwrap_or(""), event.base.as_deref()) { release.push(event); continue; }
            held += 1;
            if !event.path.starts_with(".git/") { self.audit_held(json!({"version": 1, "wallMs": now, "origin": origin, "hlc": event.hlc, "path": event.path, "operation": match event.operation { Operation::Put { .. } => "put", Operation::Delete => "delete", Operation::Link { .. } => "link" }, "sha256": sha, "base": event.base, "head": head, "reason": "publish-held"})); }
        }
        (release, held)
    }

    /// 🔓️ Applies the puts a release sweep queued in `.cache/f/release-queue.jsonl` (`{origin,event}` rows): they enter like any event of that origin and each row is audited as `released` (twin of `drainReleases`).
    pub(crate) fn drain_releases(&mut self) -> Result<(), Error> {
        let directory = self.settings.worktree.join(".cache").join("f");
        let (file, taking) = (directory.join("release-queue.jsonl"), directory.join(format!("release-queue.jsonl.{}.taking", std::process::id())));
        if fs::rename(&file, &taking).is_err() { return Ok(()); }
        let mut by_origin: BTreeMap<String, Vec<Event>> = BTreeMap::new();
        for line in fs::read_to_string(&taking).unwrap_or_default().lines() {
            let Ok(row) = serde_json::from_str::<Value>(line) else { continue };
            let (Some(origin), event) = (row["origin"].as_str(), &row["event"]) else { continue };
            let (Some(hlc), Some(path), Some(sha), Some(bytes), Some(executable)) = (event["hlc"].as_str(), event["path"].as_str(), event["sha256"].as_str(), event["bytes"].as_u64(), event["executable"].as_bool()) else { continue };
            if event["operation"] != "put" { continue; }
            by_origin.entry(origin.to_owned()).or_default().push(Event { hlc: hlc.to_owned(), path: path.to_owned(), operation: Operation::Put { sha256: sha.to_owned(), bytes, executable }, base: event["base"].as_str().map(str::to_owned), kind: Some(Kind::File { executable: None }) });
        }
        let now = wall(&self.settings);
        for (origin, events) in by_origin {
            for event in &events { self.audit_held(json!({"version": 1, "wallMs": now, "origin": origin, "hlc": event.hlc, "path": event.path, "operation": "put", "reason": "released"})); }
            self.fold(&origin, events)?;
        }
        let _ = fs::remove_file(&taking);
        Ok(())
    }

    /// 🚧️ One origin could not be read: the fault is published and the other origins and the queue go on. A line that is of a newer event version is never skipped (the origin waits for newer code); a line that stays corrupt for `quarantineCorruptAfterMilliseconds` and `quarantineCorruptAfterTurns` turns is set aside byte for byte and the read continues behind it.
    fn read_failed(&mut self, origin: &str, error: &JournalError) {
        let now = wall(&self.settings);
        let (kind, segment, byte, newer) = match error { JournalError::Corrupt { segment, byte, newer, .. } => (if *newer { "newer-code" } else { "read-failed" }, Some(segment.clone()), Some(*byte), *newer), _ => ("read-failed", None, None, false) };
        let fault = faults::Fault { kind, origin: origin.to_owned(), path: None, segment: segment.clone(), byte, event: None, reason: error.message(semio_framework_replica_journal::Language::En), since_ms: now, last_ms: now, count: 0 };
        let (since, count) = { let noted = self.faults.note(fault, now); (noted.since_ms, noted.count) };
        let (Some(segment), Some(byte), false) = (segment, byte, newer) else { return };
        if now.saturating_sub(since) < policy("quarantineCorruptAfterMilliseconds") || count < policy("quarantineCorruptAfterTurns") { return; }
        if let Err(reason) = self.quarantine_line(origin, &segment, byte) {
            let fault = faults::Fault { kind: "read-failed", origin: origin.to_owned(), path: None, segment: Some(segment), byte: Some(byte), event: None, reason: format!("quarantine failed: {reason}"), since_ms: now, last_ms: now, count: 0 };
            self.faults.note(fault, now);
        }
    }

    /// 🧺️ Folds the good events in front of the bad line, keeps the line byte for byte in `.cache/f/quarantine/<origin>.corrupt.jsonl` and moves the cursor behind it.
    fn quarantine_line(&mut self, origin: &str, segment_name: &str, byte: u64) -> Result<(), String> {
        let segment: u64 = segment_name.trim_end_matches(".jsonl").parse().map_err(|_| format!("segment name {segment_name}"))?;
        let file = semio_framework_replica_journal::store::store_paths(&self.settings.store).origins.join(origin).join("segments").join(segment_name);
        let data = fs::read(&file).map_err(|error| error.to_string())?;
        let start = byte as usize;
        let end = data.get(start..).and_then(|tail| tail.iter().position(|each| *each == b'\n')).map(|at| start + at).ok_or("no complete line")?;
        let cursor = self.cursors.get(origin).copied();
        if cursor.is_none_or(|held| (held.segment, held.bytes) < (segment, byte)) {
            let clip = semio_framework_replica_journal::event::Head { segment, bytes: byte, events: 0, hlc: String::new() };
            let good = semio_framework_replica_journal::read::read_event_spans(&self.settings.store, origin, cursor, None, Some(clip), None, &never).map_err(|error| error.message(semio_framework_replica_journal::Language::En))?;
            let events = self.hold_stale_publisher(origin, good.events);
            self.fold(origin, events).map_err(|error| format!("{error:?}"))?;
        }
        let directory = self.settings.worktree.join(".cache").join("f").join("quarantine");
        fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        let record = json!({"origin": origin, "segment": segment_name, "byte": byte, "bytes": end - start, "sha256": semio_framework_hash::sha256_hex(&data[start..end]), "line": String::from_utf8_lossy(&data[start..end]), "atMs": wall(&self.settings)});
        { use std::io::Write; let mut handle = fs::OpenOptions::new().append(true).create(true).open(directory.join(format!("{origin}.corrupt.jsonl"))).map_err(|error| error.to_string())?; writeln!(handle, "{record}").map_err(|error| error.to_string())?; handle.sync_all().map_err(|error| error.to_string())?; }
        self.cursors.insert(origin.to_owned(), semio_framework_replica_journal::event::Cursor { segment, bytes: end as u64 + 1 });
        let now = wall(&self.settings);
        self.faults.note(faults::Fault { kind: "event-quarantined", origin: origin.to_owned(), path: None, segment: Some(segment_name.to_owned()), byte: Some(byte), event: None, reason: "unreadable line".into(), since_ms: now, last_ms: now, count: 0 }, now);
        Ok(())
    }

    /// 🗃️ Loads the recent-hash ring and the snapshot jump time from the replica state memos (the format the TypeScript replica writes).
    fn load_ring(&mut self) {
        if let Some(Ok(value)) = self.memos.get(RING_MEMO).map(|bytes| serde_json::from_slice::<Value>(bytes)) {
            if value["version"] == 1 {
                for row in value["paths"].as_array().into_iter().flatten() {
                    let (Some(path), Some(ring)) = (row[0].as_str(), row[2].as_array()) else { continue };
                    let ring: Vec<String> = ring.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect();
                    let skip = ring.len().saturating_sub(ring_depth());
                    let vouched: BTreeSet<String> = row[3].as_array().into_iter().flatten().filter_map(|item| item.as_str().map(str::to_owned)).collect();
                    self.ring_tick += 1;
                    self.ring.insert(path.to_owned(), RingState { head: row[1].as_str().map(str::to_owned), ring: ring[skip..].to_vec(), touched: self.ring_tick, vouched });
                }
            }
        }
        self.jump_ms = self.memos.get(JUMP_MEMO).and_then(|bytes| String::from_utf8_lossy(bytes).trim().parse::<u64>().ok());
    }

    /// 🗃️ The recent-hash ring of one path (twin of `ringOf`): a head that moved since the last look pushes the content it replaced.
    fn ring_of(&mut self, path: &str, head: &str) -> &mut RingState {
        self.ring_tick += 1;
        let tick = self.ring_tick;
        let state = self.ring.entry(path.to_owned()).or_default();
        let mut changed = false;
        if let Some(known) = state.head.clone() { if known != head { state.ring = ring_push(&state.ring, &known, ring_depth()); changed = true; } }
        if state.head.as_deref() != Some(head) { state.head = Some(head.to_owned()); state.vouched.clear(); changed = true; }
        state.touched = tick;
        if changed { let at = self.ring_saved_ms.map_or(0, |(at, _)| at); self.ring_saved_ms = Some((at, true)); }
        self.ring.get_mut(path).expect("ring state")
    }

    /// 🗃️ Writes the ring into the replica state memo, at most every `saveSeconds`: the newest `saved` paths (twin of `keepRing`).
    fn keep_ring(&mut self) {
        let Some((at, true)) = self.ring_saved_ms else { return };
        let now = wall(&self.settings);
        if now.saturating_sub(at) < ring_save_seconds() * 1000 { return; }
        if self.ring.len() > ring_paths() + 1000 {
            let mut order: Vec<(u64, String)> = self.ring.iter().map(|(path, state)| (state.touched, path.clone())).collect();
            order.sort();
            for (_, path) in order.into_iter().take(self.ring.len() - ring_paths()) { self.ring.remove(&path); }
        }
        let mut rows: Vec<(&u64, &String, &RingState)> = self.ring.iter().map(|(path, state)| (&state.touched, path, state)).collect();
        rows.sort_by_key(|row| *row.0);
        let skip = rows.len().saturating_sub(ring_saved());
        let paths: Vec<Value> = rows[skip..].iter().map(|(_, path, state)| json!([path, state.head, state.ring, state.vouched])).collect();
        self.memos.insert(RING_MEMO.to_owned(), json!({"version": 1, "paths": paths}).to_string().into_bytes());
        self.ring_saved_ms = Some((now, false));
    }

    /// 🗃️ Holds the incoming puts that republish an older content of their path on an older base (`ring_holds`): not applied, audited in `.cache/f/held-stale.jsonl` and named by a `stale-put-held` finding; nothing is dropped.
    fn hold_stale_puts(&mut self, origin: &str, events: Vec<Event>) -> Vec<Event> {
        let mut kept = Vec::with_capacity(events.len());
        for event in events {
            let Operation::Put { sha256, .. } = &event.operation else { kept.push(event); continue };
            let (head, head_author) = match self.manifest.get(&event.path) { Some(Entry { hlc, operation: Operation::Put { sha256: head, .. } }) if *hlc < event.hlc && !event.path.starts_with(".git/") && !event.path.starts_with(".cache/f/") => (head.clone(), hlc_origin(hlc).to_owned()), _ => { kept.push(event); continue } };
            let state = self.ring_of(&event.path, &head).clone();
            let saw = state.vouched.contains(hlc_origin(&event.hlc)) || head_author == hlc_origin(&event.hlc);
            if !ring_holds(&state.ring, &head, sha256, event.base.as_deref(), saw, matches!(event.kind, Some(Kind::Reassert))) { kept.push(event); continue; }
            self.stale_refused += 1;
            let now = wall(&self.settings);
            let row = json!({"version": 1, "wallMs": now, "origin": origin, "hlc": event.hlc, "path": event.path, "sha256": sha256, "base": event.base, "head": head});
            let directory = self.settings.worktree.join(".cache").join("f");
            if fs::create_dir_all(&directory).is_ok() { if let Ok(mut handle) = fs::OpenOptions::new().append(true).create(true).open(directory.join("held-stale.jsonl")) { use std::io::Write; let _ = writeln!(handle, "{row}"); } }
            let reason = format!("content {} on base {} while the head is {}", &sha256[..12.min(sha256.len())], event.base.as_deref().map_or("-", |base| &base[..12.min(base.len())]), &head[..12.min(head.len())]);
            self.reassert_head(&event, &head);
            self.faults.note(faults::Fault { kind: "stale-put-held", origin: origin.to_owned(), path: Some(event.path.clone()), segment: None, byte: None, event: Some(event.hlc.clone()), reason, since_ms: now, last_ms: now, count: 0 }, now);
        }
        kept
    }

    /// 🧲️ Makes the fleet converge on the head after a stale put was held: a holder whose tree is in sync with the head takes the held put as its known state with an unknown stamp (as `keep_newer` does) and merges its clock with the held hlc, so the next publish writes the head again with a newer hlc on top of the held put and every origin, the stale publisher included, folds back to it. Once per held put and path; the republished head never holds, and once folded the held put is older than the head, so two holders cannot ping-pong (twin of `reassertHead` in the TS replica).
    fn reassert_head(&mut self, event: &Event, head: &str) {
        let Operation::Put { sha256, bytes, executable } = &event.operation else { return };
        let key = format!("{}\0{}", event.path, event.hlc);
        if self.reasserted.contains(&key) || self.queue.contains(&event.path) { return }
        let Some(Entry { hlc: head_hlc, .. }) = self.manifest.get(&event.path).cloned() else { return };
        if !self.files.get(&event.path).is_some_and(|known| matches!(&known.entry.operation, Operation::Put { sha256: known_sha, .. } if known_sha == head) && known.entry.hlc == head_hlc) { return }
        let limit = wall(&self.settings).saturating_add(policy("futureMilliseconds"));
        let Ok(clock) = hlc::merge(self.clock, &event.hlc, limit) else { return };
        self.reasserted.insert(key);
        self.clock = clock;
        if let Some(prior) = self.files.get(&event.path).cloned() { self.reassert_prior.insert(event.path.clone(), (prior, sha256.clone())); }
        self.files.insert(event.path.clone(), Known { entry: Entry { hlc: head_hlc, operation: Operation::Put { sha256: sha256.clone(), bytes: *bytes, executable: *executable } }, mtime_ms: 0.0, seen_ms: None });
        self.reassert.insert(event.path.clone());
    }

    /// 🗃️ Teaches the ring every content a head is about to replace, own publishes and every put of a batch included (twin of the history evidence of `replacedContents`): a head that moves several times between two looks of `hold_stale_puts` still leaves each of its contents behind.
    fn learn_heads(&mut self, events: &[Event]) {
        let mut running: BTreeMap<String, (String, String)> = BTreeMap::new();
        let mut ordered: Vec<&Event> = events.iter().filter(|event| matches!(event.operation, Operation::Put { .. }) && !event.path.starts_with(".git/") && !event.path.starts_with(".cache/f/")).collect();
        ordered.sort_by(|left, right| left.hlc.cmp(&right.hlc));
        for event in ordered {
            let Operation::Put { sha256, .. } = &event.operation else { continue };
            let head = running.get(&event.path).cloned().or_else(|| match self.manifest.get(&event.path) { Some(Entry { hlc, operation: Operation::Put { sha256, .. } }) => Some((hlc.clone(), sha256.clone())), _ => None });
            let by = hlc_origin(&event.hlc).to_owned();
            if let Some((hlc, head)) = head {
                if hlc < event.hlc && (head == *sha256 || event.base.as_deref() == Some(head.as_str())) { self.ring_of(&event.path, &head).vouched.insert(by.clone()); }
                if hlc < event.hlc && head != *sha256 { self.ring_of(&event.path, &head); } else { continue }
            }
            self.ring_of(&event.path, sha256).vouched.insert(by);
            running.insert(event.path.clone(), (event.hlc.clone(), sha256.clone()));
        }
    }

    pub(crate) fn fold(&mut self, origin: &str, events: Vec<Event>) -> Result<usize, Error> {
        let events = if origin == self.settings.origin { events } else { self.gate.quarantine_incoming(&self.settings, origin, events)? };
        let events = if origin == self.settings.origin { events } else { self.hold_stale_puts(origin, events) };
        self.keep_ring();
        let limit = wall(&self.settings).saturating_add(policy("futureMilliseconds"));
        let events: Vec<Event> = events.into_iter().filter(|event| hlc::merge(self.clock, &event.hlc, limit).map(|clock| self.clock = clock).is_ok()).collect();
        let (events, refused) = lineage::admit(&mut self.lineage, &self.manifest, &self.bases, events);
        self.stale_refused += refused.len() as u64;
        self.learn_heads(&events);
        let won = semio_framework_replica_journal::fold::fold_events(&mut self.manifest, &events);
        for index in &won {
            let path = &events[*index].path;
            if let Some((prior, held)) = self.reassert_prior.remove(path) {
                if hlc_origin(&events[*index].hlc) != self.settings.origin && self.files.get(path).is_some_and(|known| known.mtime_ms == 0.0 && matches!(&known.entry.operation, Operation::Put { sha256, .. } if *sha256 == held)) { self.files.insert(path.clone(), prior); self.reassert.remove(path); }
            }
            match &events[*index].base { Some(base) => { self.bases.insert(path.clone(), base.clone()); } None => { self.bases.remove(path); } }
            if self.manifest.get(path).is_some_and(|entry| self.files.get(path).is_none_or(|known| known.entry.hlc != entry.hlc)) { self.queue.insert(path.clone()); }
        }
        Ok(won.len())
    }

    pub(crate) fn requeue(&mut self) {
        let (mut matched, mut queue) = (0usize, BTreeSet::new());
        for (path, known) in &self.files {
            if let Some(entry) = self.manifest.get(path) {
                matched += 1;
                if known.entry.hlc != entry.hlc { queue.insert(path.clone()); }
            }
        }
        if matched < self.manifest.len() { queue.extend(self.manifest.keys().filter(|path| !self.files.contains_key(*path)).cloned()); }
        self.queue = queue;
    }

    pub(crate) fn reload_ignore(&mut self) {
        let text = fs::read_to_string(self.settings.worktree.join(".gitignore")).unwrap_or_default();
        self.ignore = Ignore::compile(&text, false);
    }

    fn adopt(&mut self) {
        let wall = wall(&self.settings) as f64;
        for (path, entry) in self.manifest.clone() {
            let target = absolute(&self.settings.worktree, &path);
            let meta = fs::symlink_metadata(&target).ok();
            let same = match (&entry.operation, &meta) {
                (Operation::Delete, None) => true,
                (Operation::Put { sha256, bytes, .. }, Some(meta)) if meta.is_file() && meta.len() == *bytes => hash_file(&target).is_ok_and(|hashed| hashed.stable && hashed.sha256 == *sha256),
                (Operation::Link { target: link }, Some(meta)) if meta.file_type().is_symlink() => fs::read_link(&target).is_ok_and(|read| read.to_string_lossy() == *link),
                _ => false,
            };
            let own = hlc::parse_hlc(&entry.hlc).is_ok_and(|parsed| parsed.origin == self.settings.origin);
            if same { self.files.insert(path, Known { mtime_ms: meta.as_ref().map_or(0.0, mtime_of), seen_ms: Some(wall), entry }); }
            else if own { self.files.insert(path, Known { mtime_ms: 0.0, seen_ms: None, entry }); }
        }
    }

    fn mint(&mut self) -> Result<String, Error> {
        let wall = wall(&self.settings);
        if self.clock.ms > wall + policy("futureMilliseconds") { return Err(Error::ClockAhead((self.clock.ms - wall).div_ceil(1000))); }
        self.clock = hlc::tick(self.clock, wall)?;
        Ok(hlc::format_hlc(self.clock, &self.settings.origin)?)
    }

    /// 🪪️ Refuses to run as an origin whose `home.json` records the key of another machine.
    pub fn check_home(&self) -> Result<(), Error> {
        let (Some(key), Ok(text)) = (&self.settings.key, fs::read_to_string(store_paths(&self.settings.store).origins.join(&self.settings.origin).join("home.json"))) else { return Ok(()) };
        match serde_json::from_str::<Value>(&text).ok().and_then(|home| home["key"].as_str().map(str::to_owned)) { Some(held) if held != *key => Err(Error::OriginTaken(self.settings.origin.clone())), _ => Ok(()) }
    }

    fn ensure_home(&mut self) -> Result<(), Error> {
        if self.home { return Ok(()); }
        self.check_home()?;
        let directory = store_paths(&self.settings.store).origins.join(&self.settings.origin);
        ensure_directory(&self.settings.store, &directory)?;
        let file = directory.join("home.json");
        let key = self.settings.key.clone().unwrap_or_else(|| format!("{:032x}", u128::from(std::process::id()) << 64 | u128::from(wall(&self.settings))));
        let record = json!({"version": 1, "group": self.settings.group, "key": key}).to_string();
        let opened = self.settings.mutate("home", || Ok(fs::OpenOptions::new().write(true).create_new(true).open(&file)))?;
        match opened {
            Ok(mut handle) => { use io::Write; handle.write_all(record.as_bytes())?; handle.sync_all()?; }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.into()),
        }
        self.home = true;
        Ok(())
    }

    /// 📤️ Publishes the given paths: a changed file or link becomes a put or link event, a vanished one a delete event; an unchanged one is skipped, a file whose bytes did not change but whose stamp did is only touched.
    pub fn publish_paths(&mut self, paths: &[String]) -> Result<Report, Error> {
        self.reload_ignore();
        self.warm_modules();
        let reasserting: BTreeSet<String> = std::mem::take(&mut self.reassert);
        let all: Vec<String> = paths.iter().cloned().chain(reasserting.iter().cloned()).collect();
        let paths = all.as_slice();
        let mut report = Report { scanned: paths.len() as u64, ..Report::default() };
        self.paused = false;
        let (mut events, mut updates, mut deletions): (Vec<Event>, Vec<(String, Known)>, Vec<String>) = (vec![], vec![], vec![]);
        let wall_ms = wall(&self.settings) as f64;
        let mut folded: Option<HashMap<String, String>> = None;
        let mut ordered: Vec<&String> = paths.iter().collect();
        ordered.sort();
        ordered.dedup();
        ordered.retain(|path| !semio_framework_replica_git::index_realm(path));
        let mut metas: Vec<Option<fs::Metadata>> = Vec::with_capacity(ordered.len());
        for path in &ordered {
            metas.push(match fs::symlink_metadata(absolute(&self.settings.worktree, path)) { Ok(meta) => Some(meta), Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => None, Err(error) => return Err(error.into()) });
        }
        let admitted: Vec<bool> = { let rules = self.rules(); ordered.iter().zip(&metas).map(|(path, meta)| meta.as_ref().is_some_and(|meta| !meta.is_dir() && !self.unchanged(path, meta)) && shared(path, false, &rules)).collect() };
        for (index, path) in ordered.into_iter().enumerate() {
            let target = absolute(&self.settings.worktree, path);
            let meta = metas[index].take();
            let current = self.files.get(path).cloned();
            let Some(meta) = meta else {
                if current.as_ref().is_some_and(|known| !matches!(known.entry.operation, Operation::Delete)) && !self.manifest_queued(path) { deletions.push(path.clone()); }
                continue;
            };
            if meta.is_dir() || !admitted[index] { continue; }
            if self.manifest_queued(path) && (current.is_some() || self.manifest.get(path).is_some_and(|entry| matches!(entry.operation, Operation::Delete) || follow::is_older_copy(&target, &entry.hlc, wall_ms as u64))) { report.retry.push(path.clone()); continue; }
            if current.is_none() && !matches!(self.manifest.get(path).map(|entry| &entry.operation), Some(Operation::Put { .. })) {
                let twins = folded.get_or_insert_with(|| { let mut index: HashMap<String, String> = HashMap::new(); for (name, entry) in &self.manifest { if !matches!(entry.operation, Operation::Delete) { index.entry(fold_path(name)).or_insert_with(|| name.clone()); } } index });
                if let Some(twin) = twins.get(&fold_path(path)).filter(|twin| twin.as_str() != path.as_str()) { report.collisions.push((path.clone(), twin.clone())); continue; }
            }
            let (mtime_ms, link) = (mtime_of(&meta), meta.file_type().is_symlink());
            let executable = !self.settings.modeless && !link && executable_of(&meta);
            if link {
                let Ok(read) = fs::read_link(&target) else { continue };
                let text = read.to_string_lossy().into_owned();
                if link_refusal(path, &text).is_some() { continue; }
                if matches!(&current, Some(known) if matches!(&known.entry.operation, Operation::Link { target } if *target == text)) { continue; }
                let hlc = self.mint()?;
                let base = current.as_ref().and_then(|known| match &known.entry.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None });
                events.push(Event { hlc: hlc.clone(), path: path.clone(), operation: Operation::Link { target: text.clone() }, base, kind: None });
                updates.push((path.clone(), Known { entry: Entry { hlc, operation: Operation::Link { target: text } }, mtime_ms, seen_ms: Some(wall_ms) }));
                continue;
            }
            if !meta.is_file() { continue; }
            if let Some(known) = &current {
                if let Operation::Put { bytes, executable: recorded, .. } = &known.entry.operation {
                    if *bytes == meta.len() && known.mtime_ms == mtime_ms && !known.racy() && (self.settings.modeless || *recorded == executable) { continue; }
                }
            }
            let stamp = format!("{mtime_ms}:{}:", meta.len());
            if self.churn.admit(path, &stamp, meta.len()) == Admit::Hold { report.retry.push(path.clone()); continue; }
            if self.module_blocks(path, meta.len()) { report.retry.push(path.clone()); continue; }
            let recorded = match current.as_ref().map(|known| &known.entry.operation) { Some(Operation::Put { sha256, bytes, executable }) => Some((sha256.clone(), *bytes, *executable)), _ => None };
            let modeless = self.settings.modeless;
            let decide = |sha: &str| if modeless { recorded.as_ref().is_some_and(|row| row.2) } else { executable || recorded.as_ref().is_some_and(|row| row.2 && row.0 != sha) };
            let (sha256, bytes, exec, touch) = if let Some((known_sha, known_bytes, _)) = recorded.as_ref().filter(|row| row.1 == meta.len()) {
                let hashed = hash_file(&target)?;
                if !hashed.stable { report.retry.push(path.clone()); continue; }
                if hashed.sha256 != *known_sha && durable::verdict(Some((known_sha, *known_bytes)), &hashed.sha256, hashed.bytes, durable::zero_file(&target)?) == durable::Verdict::Restore {
                    if follow::restore_torn(self, path, known_sha, *known_bytes, recorded.as_ref().is_some_and(|row| row.2))? { report.restored += 1; } else { report.retry.push(path.clone()); }
                    continue;
                }
                let exec = decide(&hashed.sha256);
                if hashed.sha256 == *known_sha && recorded.as_ref().is_some_and(|row| row.2 == exec) { (hashed.sha256, *known_bytes, exec, true) }
                else {
                    let stored = self.settings.mutate("blob", || Ok(store_blob(&self.settings.store, &self.settings.origin, &target, StoreOptions { known: Some((hashed.sha256.clone(), hashed.bytes)), ..StoreOptions::plain(&never) })?))?;
                    if !stored.stable { report.retry.push(path.clone()); continue; }
                    (hashed.sha256, hashed.bytes, exec, false)
                }
            } else {
                let stored = self.settings.mutate("blob", || Ok(store_blob(&self.settings.store, &self.settings.origin, &target, StoreOptions::plain(&never))?))?;
                if !stored.stable { report.retry.push(path.clone()); continue; }
                let exec = decide(&stored.sha256);
                (stored.sha256, stored.bytes, exec, false)
            };
            if touch {
                if let Some(known) = current { updates.push((path.clone(), Known { mtime_ms, seen_ms: Some(wall_ms), ..known })); report.touched += 1; }
                continue;
            }
            if loose_object_id(path).is_some() {
                if let Some(Entry { hlc, operation: Operation::Put { sha256: held, bytes: held_bytes, .. } }) = self.manifest.get(path) {
                    if *held == sha256 && *held_bytes == bytes { updates.push((path.clone(), Known { entry: Entry { hlc: hlc.clone(), operation: Operation::Put { sha256, bytes, executable: exec } }, mtime_ms, seen_ms: Some(wall_ms) })); report.touched += 1; continue; }
                }
            }
            if current.is_none() && self.manifest_queued(path) {
                if let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = self.manifest.get(path).cloned() {
                    if head != sha256 && ring_holds(&self.ring_of(path, &head).ring.clone(), &head, &sha256, None, true, false) { report.retry.push(path.clone()); continue; }
                }
            }
            let origin = self.settings.origin.clone();
            let revert = current.as_ref().is_some_and(|known| matches!(&known.entry.operation, Operation::Put { sha256: held, .. } if *held != sha256)) && self.gate.revert_covers(&self.settings, &origin, wall_ms as u64, path);
            let echo = if revert { EchoVerdict::Publish } else { self.echo_verdict(path, &sha256, wall_ms as u64) };
            if echo != EchoVerdict::Publish {
                if let (EchoVerdict::Hold, Some(record)) = (echo, self.echoes.get(path)) { report.echo.push((path.clone(), record.replaced.clone(), record.applied.clone())); }
                report.retry.push(path.clone());
                continue;
            }
            if let Some(known) = current.as_ref().filter(|_| !revert) {
                if let Operation::Put { sha256: held, .. } = &known.entry.operation {
                    if *held != sha256 && (jump_leftover(self.jump_ms, mtime_ms as u64) || self.echoes.get(path).is_some_and(|record| record.applied == sha256) || stale_base_is_stale(hlc::parse_hlc(&known.entry.hlc).ok().map(|parsed| parsed.ms), mtime_ms as u64, wall_ms as u64, stale_base_slack_seconds(), stale_base_horizon_seconds())) {
                        let _ = follow::keep_lost(self, path, &target, &known.entry.hlc);
                        let reason = format!("content {} predates its base {}", &sha256[..12.min(sha256.len())], &held[..12.min(held.len())]);
                        self.faults.note(faults::Fault { kind: "stale-base-write", origin: self.settings.origin.clone(), path: Some(path.clone()), segment: None, byte: None, event: None, reason, since_ms: wall_ms as u64, last_ms: wall_ms as u64, count: 0 }, wall_ms as u64);
                        updates.push((path.clone(), Known { entry: known.entry.clone(), mtime_ms, seen_ms: Some(wall_ms) }));
                        self.echo_restores.insert(path.clone());
                        self.queue.insert(path.clone());
                        report.stale.push((path.clone(), sha256.clone()));
                        continue;
                    }
                }
            }
            if exec && !executable && !self.settings.modeless { restore_executable(&target); }
            if let Some(Known { entry: Entry { operation: Operation::Put { sha256: held, .. }, .. }, .. }) = current.as_ref() {
                if *held != sha256 && !path.starts_with(".git/") && !path.starts_with(".cache/f/") { let held = held.clone(); self.ring_of(path, &held); self.ring_of(path, &sha256); }
            }
            let hlc = self.mint()?;
            let base = recorded.map(|row| row.0);
            if lineage::stale(&self.lineage, path, self.manifest.get(path), self.bases.get(path).map(String::as_str), &sha256, base.as_deref()) {
                self.stale_refused += 1;
                self.queue.insert(path.clone());
                continue;
            }
            if self.sampling { self.latency.publish(wall_ms - mtime_ms); }
            events.push(Event { hlc: hlc.clone(), path: path.clone(), operation: Operation::Put { sha256: sha256.clone(), bytes, executable: exec }, base, kind: Some(if reasserting.contains(path) { Kind::Reassert } else { Kind::File { executable: None } }) });
            updates.push((path.clone(), Known { entry: Entry { hlc, operation: Operation::Put { sha256, bytes, executable: exec } }, mtime_ms, seen_ms: Some(wall_ms) }));
            report.bytes += bytes;
        }
        if !events.is_empty() {
            self.ensure_home()?;
            self.settings.mutate("append", || Ok(append_events(&self.settings.store, &self.settings.origin, &events, &mut |_| {}, &never).map(|_| ())?))?;
            report.published += events.len() as u64;
        }
        for event in &events {
            if let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = self.manifest.get(&event.path) { self.lineage.supersede(&event.path, head); }
            self.manifest.insert(event.path.clone(), event.entry());
            match &event.base { Some(base) => { self.bases.insert(event.path.clone(), base.clone()); } None => { self.bases.remove(&event.path); } }
        }
        for (path, known) in updates { self.files.insert(path, known); }
        deletions.sort();
        for path in std::mem::take(&mut deletions) { if self.module_delete_blocks(&path) { report.retry.push(path); } else { deletions.push(path); } }
        { let rules = self.rules(); deletions.retain(|path| rules.may_retire(path)); }
        let mut gate = std::mem::take(&mut self.gate);
        let admitted = { let files = &self.files; gate.admit_own(&self.settings, &mut deletions, &|prefix| gate::tracked_below(files, prefix), &|| files.values().filter(|known| !matches!(known.entry.operation, Operation::Delete)).count() as u64) };
        self.paused = admitted.paused;
        self.gate = gate;
        if !deletions.is_empty() { self.ensure_home()?; self.gate.record_batch(&self.settings, &deletions, &self.files, &admitted.audit)?; }
        let mut removed = Vec::new();
        for path in deletions {
            let current = self.files.get(&path).expect("known").clone();
            let hlc = self.mint()?;
            let (base, kind) = match &current.entry.operation {
                Operation::Put { sha256, executable, .. } => (Some(sha256.clone()), Some(Kind::File { executable: Some(*executable) })),
                Operation::Link { target } => (None, Some(Kind::Link { target: target.clone() })),
                Operation::Delete => (None, None),
            };
            removed.push(Event { hlc, path, operation: Operation::Delete, base, kind });
        }
        if !removed.is_empty() {
            self.ensure_home()?;
            self.settings.mutate("append", || Ok(append_events(&self.settings.store, &self.settings.origin, &removed, &mut |_| {}, &never).map(|_| ())?))?;
            report.deleted += removed.len() as u64;
        }
        for event in &removed {
            self.manifest.insert(event.path.clone(), event.entry());
            self.files.insert(event.path.clone(), Known { entry: event.entry(), mtime_ms: 0.0, seen_ms: None });
            follow::prune(&self.settings.worktree, &event.path);
        }
        Ok(report)
    }

    /// 🪞️ The echo-revert verdict on one local write (schema `EchoRevertPolicy`): a write of the content the last apply of the path replaced is held inside the window and answered with a restore of the applied content once the window expired; every other write is published.
    fn echo_verdict(&mut self, path: &str, sha256: &str, now_ms: u64) -> EchoVerdict {
        let held = self.echo_held.get(path).is_some_and(|sha| sha == sha256);
        let verdict = echo_revert_verdict(self.echoes.get(path), sha256, now_ms, echo_revert_window_seconds(), held);
        match verdict {
            EchoVerdict::Publish => { self.echo_held.remove(path); }
            EchoVerdict::Hold => { self.echo_held.insert(path.to_owned(), sha256.to_owned()); }
            EchoVerdict::Restore => { self.echo_restores.insert(path.to_owned()); self.queue.insert(path.to_owned()); }
        }
        verdict
    }

    /// 🔭️ Publishes the whole shared tree: every file and link of the worktree and every path this replica holds as live.
    pub fn publish_all(&mut self) -> Result<Report, Error> {
        let paths = self.walk_paths(&|| false);
        self.publish_paths(&paths)
    }

    /// 🟰️ Whether a regular file still looks like the entry this replica recorded for it: same size, same modification time, not racy and the same executable bit; such a file is skipped before any rule is asked about its path.
    fn unchanged(&self, path: &str, meta: &fs::Metadata) -> bool {
        if !meta.is_file() { return false; }
        let Some(Known { entry: Entry { operation: Operation::Put { bytes, executable: recorded, .. }, .. }, mtime_ms, .. }) = self.files.get(path) else { return false };
        let known = &self.files[path];
        let executable = !self.settings.modeless && executable_of(meta);
        *bytes == meta.len() && *mtime_ms == mtime_of(meta) && !known.racy() && (self.settings.modeless || *recorded == executable)
    }

    fn manifest_queued(&self, path: &str) -> bool {
        self.manifest.get(path).is_some_and(|entry| self.files.get(path).is_none_or(|known| known.entry.hlc != entry.hlc))
    }

    /// 🧾️ The shared tree of the worktree: every regular file outside `.cache` and `.git` with its text, links as `->target`.
    pub fn shared_tree(&self) -> BTreeMap<String, String> {
        fn walk(root: &Path, directory: &Path, out: &mut BTreeMap<String, String>) {
            let Ok(list) = fs::read_dir(directory) else { return };
            for item in list.flatten() {
                let path = item.path();
                let Ok(relative) = path.strip_prefix(root) else { continue };
                let name = relative.to_string_lossy().replace('\\', "/");
                if name == ".cache" || name == ".git" { continue; }
                let Ok(meta) = fs::symlink_metadata(&path) else { continue };
                if meta.file_type().is_symlink() { out.insert(name, format!("->{}", fs::read_link(&path).map(|read| read.to_string_lossy().into_owned()).unwrap_or_default())); }
                else if meta.is_dir() { walk(root, &path, out); }
                else { out.insert(name, fs::read_to_string(&path).unwrap_or_default()); }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.settings.worktree, &self.settings.worktree, &mut out);
        out
    }
}

/// 🧰️ Paths the structural refusal never lets through, re-exported for the scenario runner.
pub fn refused(path: &str) -> bool { refuse_path(path).is_some() }

/// 🧮️ The distinct origins that appear in the manifest entries' hlcs.
pub fn origins_of(manifest: &HashMap<String, Entry>) -> HashSet<String> { manifest.values().filter_map(|entry| hlc::parse_hlc(&entry.hlc).ok().map(|parsed| parsed.origin)).collect() }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
