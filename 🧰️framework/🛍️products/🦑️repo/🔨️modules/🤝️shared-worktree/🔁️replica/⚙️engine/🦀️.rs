//! ⚙️ The publish and follow core of a replica in Rust: local changes of explicit paths become journal events, journal events of other origins become files of the worktree; the same scenarios as the TypeScript daemon (`🧬️schema/🔣️.json`) play against both.
//! @see ./🧪️tests/🧫️fixtures/🌐️scenarios.json

use semio_framework_replica_boundary::{hash::hash_file, ignore::Ignore, policy::{link_refusal, refuse_path, shared}};
use semio_framework_replica_packgate::loose::loose_object_id;
use semio_framework_replica_journal::{append::{append_events, append_events_marked}, blob::{blob_path, store_blob, StoreOptions}, event::{Entry, Event, Kind, Operation}, hlc::{self, Clock}, read::read_event_spans, store::{ensure_directory, list_origins, store_paths}, Cancelled, Error as JournalError};
use semio_framework_replica_tiers::{stale_writer_holds, stale_writer_grace_seconds, unproven_revert_is_stale, breach_authority_verdict, rebaseline_edit_verdict, rebaseline_verdict, register_lag_verdict, publish_ground_verdict, PUBLISH_GROUND_RETRY_MILLISECONDS, REGISTER_LAG_CHECK_MILLISECONDS, lift_resync_verdict, OWN_RECORD_FRESH_MILLISECONDS, REBASELINE_FILE, RESYNCED_FILE, fallback_code, held_stays_held, jump_leftover, ring_depth, ring_holds, ring_paths, ring_push, ring_save_seconds, ring_saved, JUMP_MEMO, RING_MEMO, echo_revert_verdict, echo_revert_window_seconds, minimum_publish_code, publish_check_seconds, new_path_put_verdict, probation_put_verdict, publish_gate_verdict, retired_put_verdict, stale_base_floor_milliseconds, stale_base_is_stale, stale_base_slack_seconds, EchoRecord, EchoVerdict, PublishGate, PublishObservation};
use semio_framework_watch_policy::{Admit, ChurnGate};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet, HashMap, HashSet}, fs, io, path::{Path, PathBuf}, rc::Rc, sync::LazyLock};

#[path = "🛬️follow/🦀️.rs"]
mod turn;
use semio_framework_replica_engine_follow as follow;
pub use semio_framework_replica_journal::{faults, lineage};
pub use semio_framework_replica_manifest_proof::seed;
#[path = "🔏️rules/🦀️.rs"]
pub mod rules;
#[path = "🌿️stage/🦀️.rs"]
pub mod stage;
use semio_framework_replica_engine_gate as gate;
#[path = "💽️persist/🦀️.rs"]
mod persist;
#[path = "🧾️proof/🦀️.rs"]
pub mod proof;
#[path = "🩹️rejudge/🦀️.rs"]
pub mod rejudge;
#[path = "🧾️held/🦀️.rs"]
pub mod held;
#[path = "🔭️drift/🦀️.rs"]
pub mod drift;
#[path = "../🏛️authority/🦀️.rs"]
pub mod authority;
pub use semio_framework_replica_apply::{durable, module_hold};
pub use semio_framework_replica_packgate::objectsum;

pub use semio_framework_replica_boundary::case::{case_collision_finding, case_rename_plan, fold_path, rename_case, spelling_outranks, CaseRenameStep};

use semio_framework_replica_engine_base::{absolute, executable_of, mtime_of, policy, wall, Error, Known, Settings};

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
    pub dropped: HashMap<String, String>,
    pub queue: BTreeSet<String>,
    pub(crate) bases: HashMap<String, String>,
    pub(crate) lineage: lineage::Lineage,
    pub stale_refused: u64,
    pub(crate) shas_cache: std::cell::RefCell<Option<(u64, HashSet<String>)>>,
    pub(crate) follow_cursor: Option<(String, String)>,
    pub follow_plan: std::collections::VecDeque<String>,
    pub marker: Option<Box<dyn Fn(&'static str)>>,
    pub gate: gate::Gate,
    pub generation: u32,
    pub paused: bool,
    pub capped: Vec<String>,
    pub latency: semio_framework_replica_tiers::Latency,
    pub sampling: bool,
    pub started_ms: u64,
    /// 🔁️ The wall time from which this replica has watched the tree: a file stamped before it was written while the replica was down or stalled, so it proves no edit and known earlier content found in it is a stale copy.
    pub watching_ms: u64,
    pub durability: durable::Durability,
    pub torn: durable::TornLedger,
    pub faults: faults::Faults,
    pub(crate) reader: Option<Reader>,
    pub loose: stage::LooseDrainState,
    pub echoes: HashMap<String, EchoRecord>,
    pub echo_held: HashMap<String, String>,
    pub sets: semio_framework_replica_engine_sets::Sets,
    pub group_sets: bool,
    pub sets_read: std::cell::Cell<Option<(u64, bool)>>,
    pub echo_restores: HashSet<String>,
    pub kept_edits: HashMap<String, u64>,
    pub held_edits: HashSet<String>,
    pub publish_gates: HashMap<String, (u64, PublishGate, Option<u64>)>,
    /// 🔓️ The last `HELD_LINE_DEPTH` contents of each (origin, path) that the publish gate saw, held or not: a put whose base and head both lie in the line continues the own line of the origin (`held_stays_held` `chain`); bounded by `HELD_LINES` paths.
    pub held_lines: HashMap<(String, String), Vec<String>>,
    pub retirements: HashMap<String, (u64, Option<(String, bool, Option<u64>)>)>,
    pub(crate) lag_checked: (u64, bool),
    pub(crate) ground: (u64, u64, u64, u64),
    pub unsealed: bool,
    pub(crate) lag_marked: bool,
    pub(crate) head_compared: bool,
    /// 🚨️ The origins that published a put differing from the head of its path while on probation (origin, path, hlc of the put), for the daemon to retire again: the engine decides, the daemon writes the record.
    pub probation_breaches: Vec<(String, String, String)>,
    pub breach_events: HashMap<String, (Option<String>, Option<String>)>,
    pub module_hold: module_hold::Hold,
    pub(crate) module_cursor: Option<String>,
    pub(crate) module_stamps: HashMap<String, (u64, u64)>,
    pub(crate) ring: HashMap<String, RingState>,
    pub(crate) ring_tick: u64,
    pub(crate) ring_saved_ms: Option<(u64, bool)>,
    pub jump_ms: Option<u64>,
    pub staged_here: HashSet<String>,
    pub checkpoint_good: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub refresh_previous: bool,
    pub stats: RefreshStats,
    pub(crate) pending: Vec<Read>,
    pub stuck: HashMap<String, (String, &'static str)>,
    pub apply_state: semio_framework_replica_apply::partial::ApplyState,
    pub(crate) probes: HashMap<String, String>,
    pub prestaged: HashMap<String, (String, PathBuf, u64)>,
    pub(crate) damaged_seen: HashMap<String, (u64, f64, Option<&'static str>)>,
    pub(crate) pack_checks: HashMap<String, objectsum::PackCheck>,
    pub pack_slice_bytes: u64,
    pub(crate) pack_budget_left: u64,
    pub stop_checks: bool,
    pub check_progress: Option<(String, u64, u64)>,
    pub probed_bytes: u64,
    pub(crate) retire_checked: HashMap<String, (String, Result<(), (&'static str, u64)>)>,
    pub(crate) compare: Option<CompareState>,
    pub receive_only: bool,
    pub draining: bool,
    pub refolding: bool,
    pub refold_delay_ms: u64,
    pub(crate) refold_due: Option<(u64, String)>,
    pub proving: Option<proof::Pass>,
    pub proof_withhold: bool,
    pub manifest_finding: Option<String>,
    pub trusted_only: bool,
    pub journaled: bool,
    pub seed: Option<seed::Seed>,
    pub seeded: bool,
    pub jump_wanted: bool,
    pub jump_tried_ms: Option<u64>,
    pub(crate) twin_index: Option<(usize, u64, HashMap<String, String>)>,
    pub seed_retry_ms: Option<u64>,
    pub seed_next_ms: u64,
    pub manifest_explained: BTreeMap<String, u64>,
    pub(crate) judged: semio_framework_replica_manifest_proof::digest::Judged,
    pub strand: rejudge::Strand,
    pub(crate) held: held::Held,
    pub(crate) proof: std::cell::RefCell<Option<(u64, u64, (u64, String), String)>>,
    pub(crate) verdicts: std::cell::RefCell<(String, HashMap<String, bool>)>,
}

/// 🔬️ Where the content compare of a receive-only restart stands (`Replica::compare_step`).
pub struct CompareState { pub marker: String, pub cursor: Option<String>, pub checked: u64, pub total: u64, pub queued: u64, pub rows: bool, pub done: bool, pub sweep: Option<Sweep> }

/// 🧹️ The second phase of the content compare: the walk over the local tree for files the mesh head does not know (`Replica::compare_step`).
#[derive(Default)]
pub struct Sweep { walker: semio_framework_replica_boundary::scan::Walker, paths: Option<Vec<String>>, cursor: usize, lost: Option<String> }

/// 🔬️ The checkpoint of the content compare, below the boot directory of the worktree.
pub const COMPARE_FILE: &str = ".cache/f/boot/content-compare.json";

/// 📊️ What the replica read, folded, discarded and ranked since it opened: the work of the catch-up, counted so a test measures work and not time.
#[derive(Clone, Copy, Debug, Default)]
pub struct RefreshStats { pub rounds: u64, pub wasted_rounds: u64, pub wasted_events: u64, pub folded_events: u64, pub unsaved_events: u64, pub applied: u64, pub rank_passes: u64, pub absorb_probes: u64, pub absorb_examined: u64, pub absorb_settled: u64, pub repaired: u64, pub healed: u64 }

/// 🗃️ The recent-hash ring of one path: the head last seen and the contents it replaced, oldest first (schema `RecentHashRingPolicy`), with a touch counter that orders the paths for the bound and for the persist.
#[derive(Clone, Debug, Default)]
pub(crate) struct RingState { pub head: Option<String>, pub ring: Vec<String>, pub touched: u64 }

/// 🧓️ The log of the held stale writes, relative to the worktree (schema `📣️stale-report` `ReportPolicy.logPath`).
const STALE_WRITES_FILE: &str = ".cache/f/lost/stale-writes.jsonl";

/// 🧓️ The size after which the log of the held stale writes is rotated to `.old` (the reporter reads at most its last mebibyte).
const STALE_WRITES_LIMIT_BYTES: u64 = 4 * 1024 * 1024;

/// 🪪️ The origin a hlc (`ms-counter-origin`) was minted by.
pub(crate) fn hlc_origin(hlc: &str) -> &str { hlc.splitn(3, '-').nth(2).unwrap_or("") }

/// 🕰️ How many seconds `later` was minted after `earlier` (both hlc; negative when it was minted before, 0 for an hlc that does not parse).
pub(crate) fn hlc_age_seconds(earlier: &str, later: &str) -> i64 {
    match (hlc::parse_hlc(earlier), hlc::parse_hlc(later)) { (Ok(earlier), Ok(later)) => (later.ms as i64 - earlier.ms as i64) / 1000, _ => 0 }
}

/// 🔓️ The bounds of `Replica::held_lines`: contents kept per (origin, path) and paths kept before the memory of the own lines of held origins is cleared.
const HELD_LINE_DEPTH: usize = 16;
const HELD_LINES: usize = 100_000;
/// 🔑️ Whether a path is content-addressed store of the tool (`.git/`, `.cache/f/`): the same path holds the same object whatever bytes it is compressed to, so a differing put there is no stale base and the probation never judges it.
fn content_addressed(path: &str) -> bool { path.starts_with(".git/") || path.starts_with(".cache/f/") }

const PACK_PATH: &str = ".git/objects/pack/";
const PACK_FILES: [&str; 7] = ["pack", "idx", "rev", "mtimes", "bitmap", "keep", "promisor"];


/// 🔎️ The coverage verdict of a retired pack stem: `Err(("retire-idx-missing", 0))` without a readable index blob, `Err(("retire-uncovered", n))` with the count of ids that no held index and no loose object has.
fn retire_verdict(manifest: &HashMap<String, Entry>, store: &Path, worktree: &Path, stem: &str, disk: &[PathBuf]) -> Result<(), (&'static str, u64)> {
    let missing = ("retire-idx-missing", 0);
    let Some(Operation::Put { sha256, .. }) = manifest.get(&format!("{PACK_PATH}{stem}.idx")).map(|entry| &entry.operation) else { return Err(missing) };
    let old = blob_path(store, sha256).ok().and_then(|blob| semio_framework_replica_packgate::idx_names(&blob).ok()).ok_or(missing)?;
    let mut covered = vec![false; old.len()];
    for path in disk {
        let Ok(names) = semio_framework_replica_packgate::idx_names(path) else { continue };
        let mut at = 0;
        for id in &names {
            while at < old.len() && old[at] < *id { at += 1; }
            if at < old.len() && old[at] == *id { covered[at] = true; }
        }
    }
    let loose = |id: &[u8; 20]| { let hex: String = id.iter().map(|byte| format!("{byte:02x}")).collect(); worktree.join(".git").join("objects").join(&hex[..2]).join(&hex[2..]).is_file() };
    let uncovered = old.iter().zip(&covered).filter(|(id, done)| !**done && !loose(id)).count() as u64;
    if uncovered == 0 { Ok(()) } else { Err(("retire-uncovered", uncovered)) }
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

/// 🎚️ Gives the executable bit back to a file whose content changed while the fleet records it as executable: an editor that saves atomically drops the bit, a content change alone never clears it.
#[cfg(unix)]
fn restore_executable(target: &Path) { use std::os::unix::fs::PermissionsExt; let _ = fs::set_permissions(target, fs::Permissions::from_mode(0o755)); }
#[cfg(not(unix))]
fn restore_executable(_: &Path) {}

fn never() -> bool { false }

use semio_framework_replica_journal::rounds::{read_all, round_limit, Read, Reader};

pub use proof::{proof_row, rows_proof, LEDGER_FILE, PROOF_MEMO, REFOLD_FILE, TABLE_FILE};

impl Replica {
    /// 🔭️ From now on `refresh` reads the store on a thread of its own and folds what that thread found, so a slow store never stalls the loop.
    pub fn read_in_background(&mut self) { self.reader = Some(Reader::start(self.settings.store.clone(), policy("readEvents") as usize)); }
}

impl Replica {
    /// 🚪️ Opens a replica: clears the staging directory, folds the journal of every origin into the manifest (the cursors end behind the folded events), takes the clock from the own head and adopts every path whose file already equals its manifest entry.
    pub fn open(settings: Settings) -> Result<Self, Error> {
        let tmp = settings.worktree.join(".cache").join("f").join("tmp");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp)?;
        let text = fs::read_to_string(settings.worktree.join(".gitignore")).unwrap_or_default();
        let (now, started_ms) = (settings.now.clone(), (settings.now)());
        let mut replica = Self { files: BTreeMap::new(), manifest: HashMap::new(), cursors: BTreeMap::new(), clock: Clock { ms: 0, counter: 0 }, memos: BTreeMap::new(), lineage: lineage::Lineage::default(), shas_cache: Default::default(), stale_refused: 0, probation_breaches: Vec::new(), breach_events: HashMap::new(), follow_cursor: None, follow_plan: std::collections::VecDeque::new(), marker: None, ignore: Ignore::compile(&text, false), churn: ChurnGate::new(move || now()), home: false, dropped: HashMap::new(), queue: BTreeSet::new(), bases: HashMap::new(), gate: gate::Gate::default(), generation: 0, paused: false, capped: Vec::new(), latency: semio_framework_replica_tiers::Latency::new(), sampling: true, started_ms, durability: durable::Durability::new(settings.worktree.join(".cache").join("f")), torn: durable::TornLedger::default(), faults: faults::Faults::default(), reader: None, loose: stage::LooseDrainState::default(), echoes: HashMap::new(), echo_held: HashMap::new(), sets: Default::default(), group_sets: false, sets_read: std::cell::Cell::new(None), echo_restores: HashSet::new(), kept_edits: HashMap::new(), held_edits: HashSet::new(), publish_gates: HashMap::new(), held_lines: HashMap::new(), retirements: HashMap::new(), lag_checked: (0, false), ground: (0, 0, 0, 0), unsealed: false, lag_marked: false, head_compared: false, module_hold: module_hold::Hold::default(), module_cursor: None, module_stamps: HashMap::new(), ring: HashMap::new(), ring_tick: 0, ring_saved_ms: None, jump_ms: None, jump_tried_ms: None, staged_here: HashSet::new(), checkpoint_good: Default::default(), refresh_previous: false, stats: RefreshStats::default(), pending: Vec::new(), stuck: HashMap::new(), apply_state: Default::default(), retire_checked: HashMap::new(), probes: HashMap::new(), prestaged: HashMap::new(), damaged_seen: HashMap::new(), pack_checks: HashMap::new(), pack_slice_bytes: policy("packCheckBytes"), pack_budget_left: 0, stop_checks: false, check_progress: None, probed_bytes: 0, compare: None, receive_only: false, draining: false, refolding: false, refold_delay_ms: 0, refold_due: None, proving: None, proof_withhold: false, manifest_finding: None, trusted_only: false, journaled: false, seed: None, seeded: false, watching_ms: started_ms, jump_wanted: false, twin_index: None, seed_retry_ms: None, seed_next_ms: 0, manifest_explained: BTreeMap::new(), judged: Default::default(), strand: Default::default(), held: Default::default(), proof: Default::default(), verdicts: Default::default(), settings };
        let restored = semio_framework_replica_engine_persist::load_state(&replica.settings.worktree).map_err(|text| Error::Io(io::Error::other(text)))?;
        let loaded = restored.is_some();
        let recovered = restored.as_ref().is_some_and(|state| state.recovered.is_some());
        if let Some(state) = restored { (replica.files, replica.manifest, replica.cursors, replica.clock, replica.memos, replica.generation) = (state.files, state.manifest, state.cursors, state.clock, state.memos, state.generation); }
        replica.checkpoint_good.store(loaded && !recovered, std::sync::atomic::Ordering::SeqCst);
        replica.journaled = !loaded;
        if loaded { replica.judge_loaded_manifest()?; }
        if !loaded && replica.compacted_origin().is_some() { replica.start_seed("cold"); while replica.seed.is_some() { replica.seed_step(std::time::Duration::from_millis(500)); } }
        replica.refresh_previous = recovered;
        replica.load_ring();
        replica.refresh()?;
        if let Some(head) = semio_framework_replica_journal::read::read_head(&replica.settings.store, &replica.settings.origin)? {
            replica.clock = hlc::merge(replica.clock, &head.hlc, wall(&replica.settings).saturating_add(policy("futureMilliseconds")))?;
        }
        if !loaded { replica.adopt_worktree(); }
        replica.requeue();
        if recovered { replica.save_state(&|| false)?; }
        Ok(replica)
    }

    /// 🚧️ Why the path cannot be applied now (`no-room`, `copying`, `pack-incomplete`, `blob-missing`, ...), when it is listed as unappliable for its current entry.
    pub fn stuck_reason(&self, path: &str) -> Option<&'static str> { self.stuck.get(path).map(|row| row.1) }

    /// 🔖️ Names the step that runs now to the host (`marker`): the steps that read the store or the disk without a bound of their own, so a hang is told by its step.
    pub(crate) fn at(&self, step: &'static str) { if let Some(marker) = &self.marker { marker(step); } }

    /// 📥️ Reads every new event of every origin behind its cursor into the manifest and returns how many events won; with a background reader (`read_in_background`) it folds what the reader found since the last call and asks it for the next round, so the call never waits for the store.
    pub fn refresh(&mut self) -> Result<usize, Error> { self.refresh_within(None) }

    /// ⏱️ `refresh` bounded by `slice`: origins are folded one after the other and the reads of those left when the slice is over wait in `pending` for the next call (at least one origin is folded per call), so a cold first pass over a huge store is many short turns, not one block. The next round is asked for after the fold, behind the new cursors, and only once `pending` is empty.
    pub fn refresh_within(&mut self, slice: Option<std::time::Duration>) -> Result<usize, Error> {
        self.at("refresh-read");
        let batch = if !self.pending.is_empty() { Some(std::mem::take(&mut self.pending)) } else {
            match &mut self.reader {
                None => Some(read_all(&self.settings.store, self.cursors.clone(), policy("readEvents") as usize)?),
                Some(reader) => match reader.take() {
                    Some(Ok(round)) => Some(round),
                    Some(Err(error)) => { reader.ask(&self.cursors); return Err(error.into()); }
                    None => { if !reader.asked { reader.ask(&self.cursors); } None }
                },
            }
        };
        let had = batch.is_some();
        let outcome = self.fold_round(batch.unwrap_or_default(), slice);
        if had && self.pending.is_empty() { if let Some(reader) = &mut self.reader { reader.ask(&self.cursors); } }
        outcome
    }

    /// 🧳️ Records the change-set marks of a slice of events: a put with a mark joins its set, any other marked event leaves it.
    fn note_marks(&mut self, events: &[Event], marks: &[Option<(String, u64)>]) {
        let now = wall(&self.settings);
        for (event, mark) in events.iter().zip(marks) {
            let Some((id, size)) = mark else { continue };
            match &event.operation {
                Operation::Put { sha256, .. } => self.sets.note(id, *size, semio_framework_replica_engine_sets::Member { path: event.path.clone(), hlc: event.hlc.clone(), sha256: Some(sha256.clone()), base: event.base.clone() }, now),
                Operation::Delete => self.sets.note(id, *size, semio_framework_replica_engine_sets::Member { path: event.path.clone(), hlc: event.hlc.clone(), sha256: None, base: event.base.clone() }, now),
                _ => self.sets.refuse(id, *size, &event.hlc, now),
            }
        }
    }

    fn fold_round(&mut self, mut batch: Vec<Read>, slice: Option<std::time::Duration>) -> Result<usize, Error> {
        let mut won = 0;
        let started = std::time::Instant::now();
        let cap_at = round_limit(batch.len(), policy("readEvents") as usize);
        let held: Vec<bool> = batch.iter().map(|(origin, _, _)| self.publisher_held(origin)).collect();
        let mut order: Vec<usize> = (0..batch.len()).collect();
        order.sort_by_key(|index| held[*index]);
        let mut slots: Vec<Option<_>> = batch.drain(..).map(Some).collect();
        self.at("refresh-fold");
        let mut position = 0;
        while position < order.len() {
            if won > 0 && slice.is_some_and(|slice| started.elapsed() >= slice) {
                self.pending = order[position..].iter().filter_map(|index| slots[*index].take()).collect();
                break;
            }
            let Some((origin, used, read)) = slots[order[position]].take() else { position += 1; continue };
            position += 1;
            if self.gate.full(&self.settings, &origin) { continue; }
            if self.cursors.get(&origin).copied() != used { self.stats.wasted_rounds += 1; self.stats.wasted_events += read.as_ref().map_or(0, |spans| spans.events.len() as u64); continue; }
            let spans = match read { Ok(spans) => spans, Err(JournalError::Cancelled) => return Err(Error::Journal(JournalError::Cancelled)), Err(JournalError::Io(error)) if error.kind() == io::ErrorKind::NotFound => { self.jump_wanted = true; self.note_journal_gap(&origin); continue; }
                Err(error) => { self.read_failed(&origin, &error); continue; } };
            self.faults.resolve_reads(&origin);
            let cap = spans.events.len() >= cap_at;
            self.capped.retain(|held| *held != origin);
            if cap { self.capped.push(origin.clone()); }
            let count = spans.events.len() as u64;
            self.stats.rounds += 1;
            self.stats.folded_events += count;
            self.stats.unsaved_events += count;
            self.note_marks(&spans.events, &spans.marks);
            let events = self.hold_stale_publisher(&origin, spans.events);
            self.fold(&origin, events)?;
            won += 1;
            self.cursors.insert(origin, spans.cursor);
        }
        if self.manifest.contains_key(".gitignore") { self.reload_ignore(); }
        Ok(won)
    }

    /// 🧮️ The work of the catch-up so far: events folded plus paths applied, a figure that only grows; the daemon reports it as the progress of the turn (`activity.done`, `activity.progressMs` moves when it changes).
    pub fn work_done(&self) -> u64 { self.stats.folded_events + self.stats.applied + self.apply_state.chunks }

    /// 🩺️ Whether no read of the journals failed (no `read-failed` finding is open).
    pub fn read_faults_empty(&self) -> bool { !self.faults.has_kind("read-failed") }

    /// 🧮️ Whether no read of a round waits for the next slice.
    pub fn pending_is_empty(&self) -> bool { self.pending.is_empty() }

    /// 💾️ Whether events were folded since the last call: the daemon marks its state dirty on it, so the checkpoint is written during the catch-up within its duty limit and a kill loses at most one interval of the first pass.
    pub fn take_unsaved(&mut self) -> bool { std::mem::take(&mut self.stats.unsaved_events) > 0 }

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

    /// 🛡️ Whether `origin` attests a publish level at or above the floor (`PublishFloorPolicy`): its publisher refuses a stale put before it publishes, so a put of it on a base that is not the head lost a concurrent race and is no stale tree (`ProbationPutCase` `guarded`).
    fn publisher_guarded(&mut self, origin: &str) -> bool {
        let now = wall(&self.settings);
        self.refresh_publish_gate(origin, now);
        let (_, gate, level) = self.publish_gates[origin];
        gate.admit && level.is_some_and(|level| level >= minimum_publish_code())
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

    /// 🚷️ The retirement record of `origin` as read from the store: `None` for none, the record read before (`retirements`) when the file is unreadable or invalid.
    fn read_retirement(&self, origin: &str) -> Option<(String, bool, Option<u64>)> {
        let known = self.retirements.get(origin).and_then(|(_, record)| record.clone());
        match fs::read_to_string(self.settings.store.join("v1").join("origins").join(origin).join("retired.json")) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(_) => known,
            Ok(text) => match serde_json::from_str::<Value>(&text) {
                Ok(value) if value["originId"] == origin => value["hlc"].as_str().zip(value["retired"].as_bool()).map(|(hlc, retired)| (hlc.to_owned(), retired, value["probation"]["untilMs"].as_u64())),
                _ => known,
            },
        }
    }

    /// 🔁️ The resync after a lift (twin of `liftResyncV1`): when the own retirement record is lifted (with probation or by `retire --undo`) and not resynced for yet (`lift_resync_verdict`), the rebaseline marker is written with the hlc of the record before anything is published, so the first publish after a lift is the receive-only pass. A record in force is never served from memory, a lifted one or none for `OWN_RECORD_FRESH_MILLISECONDS`.
    fn lift_resync(&mut self) {
        if self.rebaseline_active() { return; }
        let own = self.settings.origin.clone();
        let now = wall(&self.settings);
        let fresh = self.retirements.get(&own).is_some_and(|(at, record)| now.saturating_sub(*at) < OWN_RECORD_FRESH_MILLISECONDS && !record.as_ref().is_some_and(|(_, retired, _)| *retired));
        if !fresh {
            let found = self.read_retirement(&own);
            self.retirements.insert(own.clone(), (now, found));
        }
        let Some((hlc, retired, _)) = self.retirements[&own].1.clone() else { return };
        let done = fs::read_to_string(absolute(&self.settings.worktree, RESYNCED_FILE)).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["hlc"].as_str().map(str::to_owned));
        if lift_resync_verdict(Some((hlc.as_str(), retired)), done.as_deref()) != "resync" { return; }
        self.mark_rebaseline(serde_json::json!({"by": "lift", "hlc": hlc}));
    }

    /// 🧮️ Whether the applied register lags behind the fleet head it folded (twin of `registerLagV1`, `register_lag_verdict`), read at most every `REGISTER_LAG_CHECK_MILLISECONDS`.
    fn register_lag(&mut self) -> bool {
        let now = wall(&self.settings);
        if self.lag_checked.0 == 0 || now.saturating_sub(self.lag_checked.0) >= if self.publish_ground() == "ok" { REGISTER_LAG_CHECK_MILLISECONDS } else { PUBLISH_GROUND_RETRY_MILLISECONDS } {
            let live = self.manifest.iter().filter(|(path, entry)| !matches!(entry.operation, Operation::Delete) && !path.starts_with(".git/")).count() as u64;
            let files = self.files.iter().filter(|(path, known)| !matches!(known.entry.operation, Operation::Delete) && !path.starts_with(".git/")).count() as u64;
            let judged = self.manifest_judgement();
            self.ground = (live, files, judged.missing, judged.extra);
            self.lag_checked = (now, register_lag_verdict(live, files, self.open_queue() as u64) == "lagging");
        }
        self.lag_checked.1
    }

    /// 🚪️ Why this replica publishes nothing, `"ok"` when it may (`publish_ground_verdict`): the binary is sealed, the manifest basis is `journal` and the register agrees with the manifest corrected by `manifestJudged`; the figures are those of `register_lag`.
    pub fn publish_ground(&self) -> &'static str { publish_ground_verdict(!self.unsealed, self.manifest_basis(), self.ground.0, self.ground.2, self.ground.3, self.ground.1) }

    /// 🚫️ Whether `path` at `hlc` is one this machine decided not to share (the rules refuse it, or the link is refused): it left the queue on purpose and no register row will ever hold it, so it is not expected.
    pub fn unshared(&self, path: &str, hlc: &str) -> bool { self.dropped.get(path).is_some_and(|held| held == hlc) }

    /// 🧮️ The live shared rows of the fleet head that the register lacks and that are neither absorbed, nor unshared here: every one of them is queued or unappliable with a reason, so a count above zero with an empty queue and no unappliable path is a defect (`expected` of the attestation is the files plus this count).
    pub fn missing_shared_rows(&self) -> u64 {
        self.manifest.iter().filter(|(path, entry)| {
            !matches!(entry.operation, Operation::Delete) && !semio_framework_replica_git::index_realm(path) && !self.unshared(path, &entry.hlc)
                && !self.files.get(*path).is_some_and(|known| !matches!(known.entry.operation, Operation::Delete) || known.entry.hlc == entry.hlc)
        }).count() as u64
    }

    /// 🧱️ Whether the queued `path` was tried at its present entry and could not be applied (no room, failed, blob missing, directory in the way): a retry follows every turn, but no comparison waits for it and `sync` is not attested while one is left.
    pub(crate) fn unappliable(&self, path: &str) -> bool {
        let Some(entry) = self.manifest.get(path) else { return true };
        self.stuck.get(path).is_some_and(|(hlc, _)| *hlc == entry.hlc)
    }

    /// 📥️ How many queued paths are rows this machine has to apply, also those that cannot be applied now: what the attestation carries as `queue.incoming`. The paths of the virtual index realm stay queued by design (a member never writes them), so they are no backlog.
    pub fn incoming(&self) -> usize { self.queue.iter().filter(|path| !semio_framework_replica_git::index_realm(path)).count() }

    /// 🛒️ How many queued paths change the checkout, what the attestation carries as `queue.checkout`: the queue without the paths below `.git/` and the virtual index realm (content-addressed objects, refs and packs never block a checkout; twin of `queuedCheckoutV1`).
    pub fn checkout(&self) -> usize { self.queue.iter().filter(|path| semio_framework_replica_git::checkout_path(path)).count() }

    /// 🧮️ Whether any queued path still waits for an apply that can succeed (`open_queue() > 0`, but it stops at the first one instead of counting a queue of hundreds of thousands every turn).
    pub fn has_open_queue(&self) -> bool { self.queue.iter().any(|path| !self.unappliable(path) && !semio_framework_replica_git::index_realm(path)) }

    /// 🧮️ How many queued paths still wait for an apply that can succeed (`unappliable` ones and the paths of the virtual index realm, which the git glue settles, aside): the queue the passes wait for to be empty.
    pub fn open_queue(&self) -> usize { self.queue.iter().filter(|path| !self.unappliable(path) && !semio_framework_replica_git::index_realm(path)).count() }

    /// 🧾️ The queued paths that could not be applied: their count and up to five of them with the reason.
    pub fn unappliable_report(&self) -> (usize, Vec<(String, &'static str)>) {
        let rows: Vec<&String> = self.queue.iter().filter(|path| self.unappliable(path)).collect();
        (rows.len(), rows.into_iter().take(5).map(|path| (path.clone(), self.stuck[path].1)).collect())
    }

    /// 🩹️ Whether this origin's own retirement record is in force: re-read every call (a small file), so a lift is seen at once.
    pub(crate) fn own_retired(&mut self) -> bool {
        let own = self.settings.origin.clone();
        let found = self.read_retirement(&own);
        let retired = found.as_ref().is_some_and(|(_, retired, _)| *retired);
        self.retirements.insert(own, (wall(&self.settings), found));
        retired
    }

    /// 🩹️ The self-repair of a retired origin (receive-only, nothing is published): when its applied register lags behind the fleet head it folded (`register_lag`) and every origin is read to its head with nothing left to apply, the queue is computed again from register against head, so the follow turns that come restore every missing file. Once per lag: the queue it makes ends the lag verdict until the apply drained it. The count of rows queued again.
    pub(crate) fn repair_register_gap(&mut self) -> usize {
        if self.has_open_queue() || !self.own_retired() || !self.register_lag() || !self.rebaseline_caught_up() { return 0; }
        self.requeue();
        self.lag_checked = (wall(&self.settings), false);
        self.stats.repaired += self.queue.len() as u64;
        self.queue.len()
    }

    fn compare_marker(&self) -> Option<String> { fs::read_to_string(absolute(&self.settings.worktree, REBASELINE_FILE)).ok() }

    fn compare_eligible(path: &str, known: &Known) -> bool { matches!(known.entry.operation, Operation::Put { .. } | Operation::Delete) && !path.starts_with(".git/") && !path.starts_with(".cache/f/") }

    fn compare_load(&mut self) {
        let Some(marker) = self.compare_marker() else { self.compare = None; return };
        if self.compare.as_ref().is_some_and(|state| state.marker == marker) { return; }
        let saved = fs::read_to_string(absolute(&self.settings.worktree, COMPARE_FILE)).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).filter(|value| value["marker"] == marker.as_str());
        self.compare = Some(match saved {
            Some(value) => CompareState { marker, cursor: value["cursor"].as_str().map(str::to_owned), checked: value["checked"].as_u64().unwrap_or(0), total: value["total"].as_u64().unwrap_or(0), queued: value["queued"].as_u64().unwrap_or(0), rows: value["rows"].as_bool().or(value["done"].as_bool()).unwrap_or(false), done: value["done"].as_bool().unwrap_or(false), sweep: None },
            None => CompareState { marker, cursor: None, checked: 0, total: self.files.iter().filter(|(path, known)| Self::compare_eligible(path, known)).count() as u64, queued: 0, rows: false, done: false, sweep: None },
        });
    }

    fn compare_save(&self) {
        let Some(state) = &self.compare else { return };
        let file = absolute(&self.settings.worktree, COMPARE_FILE);
        let temp = file.with_extension("json.tmp");
        let value = serde_json::json!({"version": 1, "marker": state.marker, "cursor": state.cursor, "checked": state.checked, "total": state.total, "queued": state.queued, "rows": state.rows, "done": state.done});
        if file.parent().is_some_and(|parent| fs::create_dir_all(parent).is_ok()) && fs::write(&temp, value.to_string()).is_ok() { let _ = fs::rename(&temp, &file); }
    }

    /// 🔬️ Whether the content compare of the receive-only restart has looked at every row (`compare_step`); without a marker there is none to wait for.
    pub fn compare_done(&mut self) -> bool { self.compare_load(); self.compare.as_ref().is_none_or(|state| state.done) }

    /// 🔬️ How many rows the compare has looked at and how many it has to look at.
    pub fn compare_progress(&mut self) -> (u64, u64) { self.compare_load(); self.compare.as_ref().map_or((0, 0), |state| (state.checked, state.total)) }

    /// 🔬️ Whether the content compare looked at every row of the register and only the sweep of local-only files waits (for the queue to drain and every origin to be read): its row counter stands still from then on, so the progress of the turn is the drain of the queue.
    pub fn compare_rows_done(&mut self) -> bool { self.compare_load(); self.compare.as_ref().is_some_and(|state| state.rows) }

    /// 🧱️ Whether the manifest holds the fleet head of every path it can know: no refold, seed, journal-gap jump or journal-gap finding is running. The content compare looks at a row only then, because a row whose manifest entry is missing or older than its head is skipped as one the queue still has to apply, and such a row that becomes the head by the end of the refold would never be looked at again (the compare ended, the marker lifted and the stale bytes stayed: g1-m18 2026-12-16).
    pub fn manifest_settled(&self) -> bool { !self.refolding && self.seed.is_none() && !self.jump_wanted && !self.faults.has_kind("journal-gap") }

    /// 🔬️ The full content compare of a receive-only restart: the rows of the register, in path order behind a checkpoint that survives a restart (`COMPARE_FILE`), are set against the disk: a missing file, other size or other bytes than the head, or a file written before the marker where the head is a delete, drops the row and queues the path, so the next apply installs the head and keeps the local bytes under `lost/`. Looks at rows for `budget` (at least 64 per call); `true` once every row was looked at. Loose objects and `.cache/f` are not looked at.
    pub fn compare_step(&mut self, budget: std::time::Duration) -> bool {
        self.compare_load();
        let Some(mut state) = self.compare.take() else { return true };
        if state.done { self.compare = Some(state); return true; }
        if !self.manifest_settled() { self.compare = Some(state); return false; }
        let (started, wall_ms) = (std::time::Instant::now(), wall(&self.settings) as f64);
        let mut looked = 0u32;
        'rows: loop {
            let lower = state.cursor.as_ref().map_or(std::ops::Bound::Unbounded, |cursor| std::ops::Bound::Excluded(cursor.clone()));
            let chunk: Vec<(String, Known)> = self.files.range::<String, _>((lower, std::ops::Bound::Unbounded)).take(2048).map(|(path, known)| (path.clone(), known.clone())).collect();
            if chunk.is_empty() { state.rows = true; break; }
            for (path, known) in chunk {
                if looked >= 64 && started.elapsed() >= budget { break 'rows; }
                looked += 1;
                state.cursor = Some(path.clone());
                if !Self::compare_eligible(&path, &known) || self.manifest.get(&path).is_none_or(|entry| entry.hlc != known.entry.hlc) { continue; }
                state.checked += 1;
                let target = absolute(&self.settings.worktree, &path);
                let Operation::Put { sha256, bytes, .. } = &known.entry.operation else {
                    if fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_file()) && !self.edited_after_rebaseline(&path, &target) { self.files.remove(&path); self.queue.insert(path); state.queued += 1; }
                    continue;
                };
                match fs::symlink_metadata(&target) {
                    Ok(meta) if meta.is_dir() => {}
                    Ok(meta) if meta.is_file() && meta.len() == *bytes && hash_file(&target).is_ok_and(|hashed| hashed.stable && hashed.sha256 == *sha256) => {
                        if known.unverified { self.files.insert(path, Known { entry: known.entry, mtime_ms: mtime_of(&meta), seen_ms: Some(wall_ms), unverified: false }); }
                    }
                    Ok(_) if self.edited_after_rebaseline(&path, &target) => {}
                    _ => { self.files.remove(&path); self.queue.insert(path); state.queued += 1; }
                }
            }
        }
        if state.rows && !state.done { state.done = self.sweep_step(&mut state, started, budget); }
        let done = state.done;
        self.compare = Some(state);
        self.compare_save();
        done
    }

    /// 🧹️ The local-only files of a receive-only restart: every file of the tree whose path the mesh head does not know (never published, or deleted so long ago that no tombstone is left) is the stale tree too, so it goes under `lost/` and is removed together with its register row, unless it was written at or after the marker. Without it such a file is a first put with base none after the lift, which a probation receiver drops as a differing put and retires the origin for (g1-m01, m08, m13 on 16 Dec 2026). Runs only once the replica caught up with every origin; `true` once the walk looked at every path.
    fn sweep_step(&mut self, state: &mut CompareState, started: std::time::Instant, budget: std::time::Duration) -> bool {
        if self.rebaseline_joining() { return true; }
        if !self.rebaseline_caught_up() { return false; }
        let mut sweep = state.sweep.take().unwrap_or_default();
        if sweep.paths.is_none() {
            let left = budget.saturating_sub(started.elapsed()).max(std::time::Duration::from_millis(50));
            sweep.paths = self.walk_step(&mut sweep.walker, &|| false, left);
        }
        let Some(paths) = sweep.paths.take() else { state.sweep = Some(sweep); return false };
        let mut looked = 0u32;
        while sweep.cursor < paths.len() && (looked < 64 || started.elapsed() < budget) {
            let path = &paths[sweep.cursor];
            sweep.cursor += 1;
            looked += 1;
            if path.starts_with(".git/") || path.starts_with(".cache/f/") || self.manifest.contains_key(path.as_str()) { continue; }
            let target = absolute(&self.settings.worktree, path);
            if !fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_file() || meta.file_type().is_symlink()) || self.edited_after_rebaseline(path, &target) { continue; }
            if sweep.lost.is_none() { sweep.lost = self.mint().ok(); }
            let Some(hlc) = sweep.lost.clone() else { sweep.cursor -= 1; break };
            if follow::keep_lost(self, path, &target, &hlc).is_err() { continue; }
            let _ = fs::remove_file(&target);
            self.files.remove(path.as_str());
            self.queue.remove(path.as_str());
            state.queued += 1;
        }
        let done = sweep.cursor >= paths.len();
        if !done { sweep.paths = Some(paths); state.sweep = Some(sweep); }
        done
    }

    /// 🪞️ The rows a receive-only replica took for applied that never were: a row of the head that `keep_local` wrote (stamp 0, never seen) whose file is missing or holds other bytes than the head. Such a row is dropped and its path queued, so the next apply installs the head and keeps the local bytes under `lost/`. At most `limit` files are looked at; a row that matches the disk gets its real stamp and is not looked at again. The count of rows queued again.
    pub(crate) fn reapply_kept_rows(&mut self, limit: usize) -> usize {
        let marked: Vec<String> = self.files.iter().filter(|(path, known)| known.mtime_ms == 0.0 && known.seen_ms.is_none() && matches!(known.entry.operation, Operation::Put { .. }) && !path.starts_with(".git/") && !path.starts_with(".cache/f/")).map(|(path, _)| path.clone()).take(limit).collect();
        let (mut queued, wall_ms) = (0, wall(&self.settings) as f64);
        for path in marked {
            let Some(Known { entry, .. }) = self.files.get(&path).cloned() else { continue };
            let Operation::Put { sha256, bytes, .. } = &entry.operation else { continue };
            let target = absolute(&self.settings.worktree, &path);
            match fs::symlink_metadata(&target) {
                Ok(meta) if meta.is_file() && meta.len() == *bytes && hash_file(&target).is_ok_and(|hashed| hashed.stable && hashed.sha256 == *sha256) => { self.files.insert(path, Known { entry, mtime_ms: mtime_of(&meta), seen_ms: Some(wall_ms), unverified: false }); }
                Ok(meta) if meta.is_dir() => {}
                Ok(_) if self.edited_after_rebaseline(&path, &target) => {}
                _ => { self.files.remove(&path); self.queue.insert(path); queued += 1; }
            }
        }
        self.stats.repaired += queued as u64;
        queued
    }

    /// 🧮️ Whether the register is complete against the fleet head folded: no marker of a receive-only restart and no lag. The condition a lift of the retirement waits for and the `sync` of the attestation.
    pub fn sync_complete(&mut self) -> bool { !self.refolding && self.seed.is_none() && !self.jump_wanted && !self.faults.has_kind("journal-gap") && self.proving.is_none() && self.manifest_finding.is_none() && !self.rebaseline_active() && !self.register_lag() && self.unappliable_report().0 == 0 && !(self.receive_only && self.kept_rows() > 0) }

    fn kept_rows(&self) -> usize { self.files.iter().filter(|(path, known)| known.mtime_ms == 0.0 && known.seen_ms.is_none() && matches!(known.entry.operation, Operation::Put { .. }) && !path.starts_with(".git/") && !path.starts_with(".cache/f/")).count() }

    /// 🧭️ Writes the rebaseline marker with what asked for it (twin of `markRebaselineV1`): from now on the replica runs receive-only until it caught up and compared every head with the tree.
    pub fn mark_rebaseline(&self, why: serde_json::Value) {
        let marker = absolute(&self.settings.worktree, REBASELINE_FILE);
        let temp = marker.with_extension("json.tmp");
        let mut value = serde_json::json!({"version": 1, "sequence": 0, "atMs": wall(&self.settings)});
        if let (Some(target), Some(extra)) = (value.as_object_mut(), why.as_object()) { for (key, item) in extra { target.insert(key.clone(), item.clone()); } }
        if marker.parent().is_some_and(|parent| fs::create_dir_all(parent).is_ok()) && fs::write(&temp, value.to_string()).is_ok() { let _ = fs::rename(&temp, &marker); }
    }

    /// 🧭️ Ends the receive-only restart (twin of `rebaselineLiftV1`): a marker written for a lift records its hlc as resynced first, so the resync runs once per lift and survives a restart.
    fn rebaseline_lift(&mut self) {
        let marker = absolute(&self.settings.worktree, REBASELINE_FILE);
        self.lag_checked = (0, false);
        self.head_compared = false;
        let hlc = fs::read_to_string(&marker).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["hlc"].as_str().map(str::to_owned));
        if let Some(hlc) = hlc {
            let done = absolute(&self.settings.worktree, RESYNCED_FILE);
            let temp = done.with_extension("json.tmp");
            if fs::write(&temp, serde_json::json!({"version": 1, "hlc": hlc}).to_string()).is_ok() { let _ = fs::rename(&temp, &done); }
        }
        let _ = fs::remove_file(&marker);
        let _ = fs::remove_file(absolute(&self.settings.worktree, COMPARE_FILE));
        self.compare = None;
    }

    /// 🚨️ The probation breaches this replica may write as retirement records now (`confirm_breaches`, schema `BreachAuthorityCase`): none while it is retired, incomplete or not caught up with every origin head (a fresh joiner judges a put against the part of the fleet it folded so far: g1-m20 retired g1-m14 on 14 Dec 17:44 with a head it did not have yet); once it is, each pending breach is judged again against the head it now has and only a put that is still neither the head nor its fast-forward is written.
    pub fn confirm_breaches(&mut self) -> Vec<(String, String, String)> {
        if self.probation_breaches.is_empty() || self.receive_only || !self.sync_complete() || !self.rebaseline_caught_up() { return Vec::new(); }
        let now = wall(&self.settings);
        let mut confirmed = Vec::new();
        for (origin, path, hlc) in std::mem::take(&mut self.probation_breaches) {
            let (sha256, base) = self.breach_events.remove(&hlc).unwrap_or_default();
            let head = match self.manifest.get(&path).map(|entry| &entry.operation) { Some(Operation::Put { sha256, .. }) => Some(sha256.clone()), _ => None };
            let held = self.base_is_held(&path, base.as_deref());
            if content_addressed(&path) { continue; }
            let Some((since, false, until)) = self.read_retirement(&origin) else { continue };
            if !probation_put_verdict(Some((since.as_str(), false, until)), now, &hlc, head.as_deref(), sha256.as_deref(), base.as_deref(), held, self.publisher_guarded(&origin)).admit { confirmed.push((origin, path, hlc)); }
        }
        confirmed
    }

    /// 🚷️ Drops what `origin` published after its own retirement (`retired_put_verdict`, first puts of new paths stay) and, on probation, every put or delete that is neither identical to the head nor its fast-forward (`probation_put_verdict`), audits it in `.cache/f/held-stale.jsonl`, queues `probation_breaches` and notes one finding; twin of `refuseRetiredPuts`, see `ProbationPutCase` in the tiers schema.
    fn refuse_retired_puts(&mut self, origin: &str, events: Vec<Event>) -> Vec<Event> {
        if !events.iter().any(|event| matches!(event.operation, Operation::Put { .. } | Operation::Delete)) { return events; }
        let now = wall(&self.settings);
        if !self.retirements.get(origin).is_some_and(|(at, _)| now.saturating_sub(*at) < 5_000) {
            let found = self.read_retirement(origin);
            self.retirements.insert(origin.to_owned(), (now, found));
        }
        let record = self.retirements[origin].1.clone();
        let Some((since, retired, until)) = record else { self.faults.resolve_retired_puts(origin); return events };
        let probation = !retired && until.is_some_and(|until| now < until);
        if !retired && !probation { self.faults.resolve_retired_puts(origin); return events; }
        let (mut kept, mut dropped, mut first) = (Vec::with_capacity(events.len()), 0usize, None::<(String, String, Option<String>, Option<String>)>);
        let mut seen: HashMap<String, Option<String>> = HashMap::new();
        for event in events {
            let head = match seen.get(&event.path) { Some(known) => known.clone(), None => match self.manifest.get(&event.path).map(|entry| &entry.operation) { Some(Operation::Put { sha256, .. }) => Some(sha256.clone()), _ => None } };
            let sha256 = match &event.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None };
            let deleting = matches!(event.operation, Operation::Delete);
            let admitted = match (&sha256, probation) {
                (Some(_), false) => retired_put_verdict(Some((since.as_str(), true)), &event.hlc, seen.contains_key(&event.path) || self.manifest.contains_key(&event.path)).admit,
                (_, true) if (sha256.is_some() || deleting) && !content_addressed(&event.path) => { let held = self.base_is_held(&event.path, event.base.as_deref()); let first = probation_put_verdict(Some((since.as_str(), false, until)), now, &event.hlc, head.as_deref(), sha256.as_deref(), event.base.as_deref(), held, false).admit; first || (event.base.is_some() && probation_put_verdict(Some((since.as_str(), false, until)), now, &event.hlc, head.as_deref(), sha256.as_deref(), event.base.as_deref(), held, self.publisher_guarded(origin)).admit) },
                _ => true,
            };
            if admitted { seen.insert(event.path.clone(), sha256); kept.push(event); continue; }
            self.audit_held(json!({"version": 1, "wallMs": now, "origin": origin, "hlc": event.hlc, "path": event.path, "operation": if deleting { "delete" } else { "put" }, "sha256": sha256, "base": event.base, "head": head, "reason": if probation { "probation" } else { "retired-origin" }}));
            if first.is_none() { first = Some((event.path.clone(), event.hlc.clone(), sha256.clone(), event.base.clone())); }
            self.judged.keep(&event.path, &event.hlc, true);
            dropped += 1;
        }
        if dropped > 0 {
            self.stale_refused += dropped as u64;
            if probation {
                let authority = breach_authority_verdict(self.receive_only, self.sync_complete()).0;
                if let (Some((path, hlc, sha256, base)), true) = (first, authority) { self.breach_events.insert(hlc.clone(), (sha256, base)); self.probation_breaches.push((origin.to_owned(), path, hlc)); }
                self.retirements.remove(origin);
            }
            let reason = format!("{dropped} puts since {since}");
            self.faults.note(faults::Fault { kind: if probation { "probation-put-refused" } else { "retired-put-refused" }, origin: origin.to_owned(), path: None, segment: None, byte: None, event: None, reason, since_ms: now, last_ms: now, count: 0 }, now);
        }
        kept
    }

    fn audit_held(&self, row: Value) {
        let directory = self.settings.worktree.join(".cache").join("f");
        if fs::create_dir_all(&directory).is_ok() { if let Ok(mut handle) = fs::OpenOptions::new().append(true).create(true).open(directory.join("held-stale.jsonl")) { use std::io::Write; let _ = writeln!(handle, "{row}"); } }
    }

    /// 🔓️ Splits the events of an origin the publish gate holds into the puts that are released (not a stale tree, on the head or on an own line of the origin that contains the head, `held_stays_held`) and the number that stay held (stale puts, deletes, links, Git objects), audited in `.cache/f/held-stale.jsonl` (twin of `partitionHeldV1`).
    fn partition_held(&mut self, origin: &str, events: Vec<Event>) -> (Vec<Event>, usize) {
        let (mut release, mut held) = (Vec::new(), 0usize);
        let now = wall(&self.settings);
        for event in events {
            let plain = matches!(event.operation, Operation::Put { .. }) && !event.path.starts_with(".git/") && !event.path.starts_with(".cache/f/");
            let head = match self.manifest.get(&event.path) { Some(Entry { operation: Operation::Put { sha256, .. }, .. }) if plain => Some(sha256.clone()), _ => None };
            let ring = match head.as_deref() { Some(head) => self.ring_of(&event.path, head).ring.clone(), None => Vec::new() };
            let sha = match &event.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None };
            let key = (origin.to_owned(), event.path.clone());
            let chain = match (&event.base, &head, self.held_lines.get(&key)) { (Some(base), Some(head), Some(line)) => line.contains(base) && line.contains(head), _ => false };
            if let Some(sha) = &sha {
                if self.held_lines.len() >= HELD_LINES { self.held_lines.clear(); }
                let line = self.held_lines.entry(key).or_default();
                line.push(sha.clone());
                if line.len() > HELD_LINE_DEPTH { line.remove(0); }
            }
            if plain && !held_stays_held(&ring, head.as_deref(), sha.as_deref().unwrap_or(""), event.base.as_deref(), chain) { release.push(event); continue; }
            held += 1;
            self.judged.keep(&event.path, &event.hlc, !matches!(event.operation, Operation::Delete));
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
    /// 🕳️ Names the origin whose cursor lies below the first segment its journal still holds (the older events live in the snapshots only): the fault stays until the jump over the gap ended, and the replica does not attest sync meanwhile.
    fn note_journal_gap(&mut self, origin: &str) {
        let now = wall(&self.settings);
        let cursor = self.cursors.get(origin).copied().unwrap_or_default();
        let reason = format!("cursor {}:{} lies below the first segment of {origin}", cursor.segment, cursor.bytes);
        self.faults.note(faults::Fault { kind: "journal-gap", origin: origin.to_owned(), path: None, segment: Some(format!("{:012}", cursor.segment)), byte: Some(cursor.bytes), event: None, reason, since_ms: now, last_ms: now, count: 0 }, now);
    }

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

    /// 📚️ Whether bytes that were just stored were in the store before this machine stored them: `store_blob` creates the blob of new work, so a blob lookup after it always says yes. The blobs this replica created itself stay new work until it restarts.
    pub fn published_by_others(&mut self, sha256: &str, created: bool) -> bool {
        if created { if self.staged_here.len() >= 8192 { self.staged_here.clear(); } self.staged_here.insert(sha256.to_owned()); return false; }
        !self.staged_here.contains(sha256)
    }

    /// 📜️ Whether an event of any origin in the store put exactly these bytes at `path`: a blob alone proves nothing, because a daemon killed between staging and publishing leaves its own unpublished bytes there.
    fn history_holds(&self, path: &str, sha256: &str) -> bool {
        let Ok(origins) = fs::read_dir(self.settings.store.join("v1").join("origins")) else { return false };
        origins.flatten().any(|origin| fs::read_dir(origin.path().join("segments")).into_iter().flatten().flatten().any(|segment| fs::read_to_string(segment.path()).is_ok_and(|text| text.lines().filter(|line| line.contains(sha256)).filter_map(|line| Event::from_value(&serde_json::from_str(line).ok()?).ok()).any(|event| event.path == path && matches!(&event.operation, Operation::Put { sha256: held, .. } if held == sha256)))))
    }

    /// 🗂️ Every path some event of any origin in the store put or linked: a restart keeps only the manifest rows that still wait to be applied, so a row the replica applied or published before is told from a phantom by the store, not by the manifest.
    fn stored_put_paths(&self) -> HashSet<String> {
        let Ok(origins) = fs::read_dir(self.settings.store.join("v1").join("origins")) else { return HashSet::new() };
        origins.flatten().flat_map(|origin| fs::read_dir(origin.path().join("segments")).into_iter().flatten().flatten().collect::<Vec<_>>()).filter_map(|segment| fs::read_to_string(segment.path()).ok()).flat_map(|text| text.lines().filter_map(|line| Event::from_value(&serde_json::from_str(line).ok()?).ok()).filter(|event| matches!(event.operation, Operation::Put { .. } | Operation::Link { .. })).map(|event| event.path).collect::<Vec<_>>()).collect()
    }

    /// 🧬️ The content hash of every put some event of any origin in the store carries: blobs without an event are the unpublished bytes of a daemon that died between staging and publishing, not content of others.
    fn stored_shas(&self) -> HashSet<String> {
        let Ok(origins) = fs::read_dir(self.settings.store.join("v1").join("origins")) else { return HashSet::new() };
        origins.flatten().flat_map(|origin| fs::read_dir(origin.path().join("segments")).into_iter().flatten().flatten().collect::<Vec<_>>()).filter_map(|segment| fs::read_to_string(segment.path()).ok()).flat_map(|text| text.lines().filter_map(|line| Event::from_value(&serde_json::from_str(line).ok()?).ok()).filter_map(|event| match event.operation { Operation::Put { sha256, .. } => Some(sha256), _ => None }).collect::<Vec<_>>()).collect()
    }

    /// 🧬️ Whether an event of any origin in the store carries these bytes as a put, per state of the folded events: bytes no event carries are not older content of anyone (a staged blob of a dead daemon, a genuine edit made while down).
    pub fn event_knows(&self, sha256: &str) -> bool {
        let key = self.stats.folded_events;
        let mut cache = self.shas_cache.borrow_mut();
        if cache.as_ref().is_none_or(|(held, _)| *held != key) { *cache = Some((key, self.stored_shas())); }
        cache.as_ref().is_some_and(|(_, shas)| shas.contains(sha256))
    }

    /// 🗃️ Loads the recent-hash ring and the snapshot jump time from the replica state memos (the format the TypeScript replica writes).
    fn load_ring(&mut self) {
        if let Some(Ok(value)) = self.memos.get(RING_MEMO).map(|bytes| serde_json::from_slice::<Value>(bytes)) {
            if value["version"] == 1 {
                for row in value["paths"].as_array().into_iter().flatten() {
                    let (Some(path), Some(ring)) = (row[0].as_str(), row[2].as_array()) else { continue };
                    let ring: Vec<String> = ring.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect();
                    let skip = ring.len().saturating_sub(ring_depth());
                    self.ring_tick += 1;
                    self.ring.insert(path.to_owned(), RingState { head: row[1].as_str().map(str::to_owned), ring: ring[skip..].to_vec(), touched: self.ring_tick });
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
        if state.head.as_deref() != Some(head) { state.head = Some(head.to_owned()); changed = true; }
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
        let paths: Vec<Value> = rows[skip..].iter().map(|(_, path, state)| json!([path, state.head, state.ring])).collect();
        self.memos.insert(RING_MEMO.to_owned(), json!({"version": 1, "paths": paths}).to_string().into_bytes());
        self.ring_saved_ms = Some((now, false));
    }

    /// 🗃️ Holds the incoming puts that republish an older content of their path on an older base (`ring_holds`): not applied, audited in `.cache/f/held-stale.jsonl` and named by a `stale-put-held` finding; nothing is dropped.
    fn hold_stale_puts(&mut self, origin: &str, events: Vec<Event>) -> Vec<Event> {
        let mut kept = Vec::with_capacity(events.len());
        for event in events {
            let Operation::Put { sha256, .. } = &event.operation else { kept.push(event); continue };
            if event.path.starts_with(".git/") || event.path.starts_with(".cache/f/") { kept.push(event); continue }
            if let Some(Entry { hlc: deleted_at, operation: Operation::Delete }) = self.manifest.get(&event.path) {
                if *deleted_at < event.hlc && lineage::stale_over_delete(&self.lineage, &event.path, sha256, event.base.as_deref(), hlc_origin(deleted_at) == hlc_origin(&event.hlc), matches!(event.kind, Some(Kind::Reassert))) { self.note_held(origin, &event, "delete", None); } else { kept.push(event); }
                continue;
            }
            let (head, head_hlc) = match self.manifest.get(&event.path) { Some(Entry { hlc, operation: Operation::Put { sha256: head, .. } }) if *hlc < event.hlc => (head.clone(), hlc.clone()), _ => { kept.push(event); continue } };
            if matches!(event.kind, Some(Kind::Reassert)) && &head != sha256 { continue; }
            let state = self.ring_of(&event.path, &head).clone();
            if ring_holds(&state.ring, &head, sha256, event.base.as_deref()) { self.note_held(origin, &event, &head, None); continue; }
            if stale_writer_holds(&state.ring, &head, sha256, event.base.as_deref(), hlc_age_seconds(&head_hlc, &event.hlc), stale_writer_grace_seconds()) { self.note_held(origin, &event, &head, Some("stale-writer")); continue; }
            kept.push(event);
        }
        kept
    }

    /// 🧾️ Audits one held put: the row in `.cache/f/held-stale.jsonl` (`head` is the content of the head, or `delete`) and the `stale-put-held` fault.
    fn note_held(&mut self, origin: &str, event: &Event, head: &str, why: Option<&str>) {
        let Operation::Put { sha256, .. } = &event.operation else { return };
        self.judged.keep(&event.path, &event.hlc, true);
        self.stale_refused += 1;
        let now = wall(&self.settings);
        let mut row = json!({"version": 1, "wallMs": now, "origin": origin, "hlc": event.hlc, "path": event.path, "sha256": sha256, "base": event.base, "head": head});
        if let Some(why) = why { row["reason"] = json!(why); }
        let directory = self.settings.worktree.join(".cache").join("f");
        if fs::create_dir_all(&directory).is_ok() { if let Ok(mut handle) = fs::OpenOptions::new().append(true).create(true).open(directory.join("held-stale.jsonl")) { use std::io::Write; let _ = writeln!(handle, "{row}"); } }
        let reason = format!("content {} on base {} while the head is {}", &sha256[..12.min(sha256.len())], event.base.as_deref().map_or("-", |base| &base[..12.min(base.len())]), &head[..12.min(head.len())]);
        self.faults.note(faults::Fault { kind: "stale-put-held", origin: origin.to_owned(), path: Some(event.path.clone()), segment: None, byte: None, event: Some(event.hlc.clone()), reason, since_ms: now, last_ms: now, count: 0 }, now);
    }

    /// 🗃️ Teaches the ring every content a head is about to replace, own publishes and every put of a batch included (twin of the history evidence of `replacedContents`): a head that moves several times between two looks of `hold_stale_puts` still leaves each of its contents behind.
    fn learn_heads(&mut self, events: &[Event]) {
        let mut running: BTreeMap<String, (String, String)> = BTreeMap::new();
        let mut ordered: Vec<&Event> = events.iter().filter(|event| matches!(event.operation, Operation::Put { .. }) && !event.path.starts_with(".git/") && !event.path.starts_with(".cache/f/")).collect();
        ordered.sort_by(|left, right| left.hlc.cmp(&right.hlc));
        for event in ordered {
            let Operation::Put { sha256, .. } = &event.operation else { continue };
            let head = running.get(&event.path).cloned().or_else(|| match self.manifest.get(&event.path) { Some(Entry { hlc, operation: Operation::Put { sha256, .. } }) => Some((hlc.clone(), sha256.clone())), _ => None });
            if let Some((hlc, head)) = head {
                if hlc < event.hlc && head != *sha256 { self.ring_of(&event.path, &head); } else { continue }
            }
            self.ring_of(&event.path, sha256);
            running.insert(event.path.clone(), (event.hlc.clone(), sha256.clone()));
        }
    }

    pub(crate) fn fold(&mut self, origin: &str, events: Vec<Event>) -> Result<usize, Error> {
        let events = if origin == self.settings.origin { events } else { self.refuse_retired_puts(origin, events) };
        let events = if origin == self.settings.origin { events } else { self.gate.quarantine_incoming(&self.settings, origin, events)? };
        for (path, hlc) in self.gate.take_quarantined() { self.judged.keep(&path, &hlc, false); }
        self.admit(origin, events)
    }

    /// 🧮️ The ordinary fold behind the verdicts of the retired origins and the delete bursts: the stale puts are held, the clock merges, the lineage admits, the ring learns and the newest hlc of each path wins into the manifest and the queue. A re-judged entry enters here, so it becomes the head the way every other entry does.
    pub(crate) fn admit(&mut self, origin: &str, events: Vec<Event>) -> Result<usize, Error> {
        let events = if origin == self.settings.origin { events } else { self.hold_stale_puts(origin, events) };
        self.fold_admitted(events, false)
    }

    /// 🩹️ Makes the entries the head although the verdicts against stale puts would hold or refuse them: used only by the re-judge for a head whose blob nobody holds any more, where the stale verdicts (which protect a head that can still be applied) can only keep the path unappliable for ever. The entries are newer than that head and their blobs exist.
    pub(crate) fn adopt(&mut self, events: Vec<Event>) -> Result<usize, Error> { self.fold_admitted(events, true) }

    fn fold_admitted(&mut self, events: Vec<Event>, adopting: bool) -> Result<usize, Error> {
        self.keep_ring();
        let limit = wall(&self.settings).saturating_add(policy("futureMilliseconds"));
        let events: Vec<Event> = events.into_iter().filter(|event| hlc::merge(self.clock, &event.hlc, limit).map(|clock| self.clock = clock).is_ok()).collect();
        let whole = if adopting { events.clone() } else { Vec::new() };
        let (events, refused) = lineage::admit(&mut self.lineage, &self.manifest, &self.bases, events);
        let (events, refused) = if adopting { (whole, Vec::new()) } else { (events, refused) };
        for event in &refused { self.judged.keep(&event.path, &event.hlc, !matches!(event.operation, Operation::Delete)); }
        self.stale_refused += refused.len() as u64;
        self.learn_heads(&events);
        let won = semio_framework_replica_journal::fold::fold_events(&mut self.manifest, &events);
        for index in &won {
            let path = &events[*index].path;
            match &events[*index].base { Some(base) => { self.bases.insert(path.clone(), base.clone()); } None => { self.bases.remove(path); } }
            if self.manifest.get(path).is_some_and(|entry| self.files.get(path).is_none_or(|known| known.entry.hlc != entry.hlc)) { self.queue.insert(path.clone()); }
        }
        Ok(won.len())
    }

    /// 🧮️ Computes the apply queue again from the register against the fleet head folded.
    pub fn requeue(&mut self) {
        let settled = |path: &str, hlc: &str| self.dropped.get(path).is_some_and(|held| held == hlc);
        let (mut matched, mut queue) = (0usize, BTreeSet::new());
        for (path, known) in &self.files {
            if let Some(entry) = self.manifest.get(path) {
                matched += 1;
                if known.entry.hlc != entry.hlc && !settled(path, &entry.hlc) { queue.insert(path.clone()); }
            }
        }
        if matched < self.manifest.len() { queue.extend(self.manifest.iter().filter(|(path, entry)| !self.files.contains_key(*path) && !settled(path, &entry.hlc)).map(|(path, _)| path.clone())); }
        self.queue = queue;
    }

    pub(crate) fn reload_ignore(&mut self) {
        let text = fs::read_to_string(self.settings.worktree.join(".gitignore")).unwrap_or_default();
        self.ignore = Ignore::compile(&text, false);
    }

    fn adopt_worktree(&mut self) {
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
            let own_absent = meta.is_none() && hlc::parse_hlc(&entry.hlc).is_ok_and(|parsed| parsed.origin == self.settings.origin);
            if same { self.files.insert(path, Known { mtime_ms: meta.as_ref().map_or(0.0, mtime_of), seen_ms: Some(wall), entry, unverified: false }); }
            else if own_absent { self.files.insert(path, Known { mtime_ms: 0.0, seen_ms: None, entry, unverified: true }); }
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

    /// ✏️ Whether the file of `path` at `target` is an edit made on top of what this replica applied, never the stale tree a receive-only restart replaces: it was written after the marker, or after the applied row of the path was stamped while that row is still the head (schema `RebaselineEditCase`; a retired origin keeps its edits unpublished until its lift, and the lift must not set them back to the head they were made on). Such bytes are kept and published, not set back.
    pub(crate) fn edited_after_rebaseline(&self, path: &str, target: &Path) -> bool { self.edited_after_marker(self.compare_marker().as_deref(), path, target) }

    /// ✏️ The same verdict against the text of the marker as it was read before a lift removed the file, so a publish that lifts the marker still judges every path of its run against it.
    fn edited_after_marker(&self, marker_text: Option<&str>, path: &str, target: &Path) -> bool {
        let Ok(meta) = fs::symlink_metadata(target) else { return false };
        if !meta.is_file() { return false; }
        let mtime = mtime_of(&meta);
        let marker = marker_text.and_then(|text| serde_json::from_str::<Value>(text).ok()).and_then(|value| value["atMs"].as_u64());
        let applied = self.files.get(path).map(|known| (known.entry.hlc.as_str(), known.mtime_ms));
        rebaseline_edit_verdict(marker, mtime, applied, self.manifest.get(path).map(|entry| entry.hlc.as_str())) == "kept"
    }

    /// 🧭️ Whether the marker was written by a join (`by` is `join`): a machine that joins with its own work keeps its local-only files and shares them, every other order replaces them (`sweep_step`).
    fn rebaseline_joining(&self) -> bool { Self::joining_marker(self.compare_marker().as_deref()) }

    fn joining_marker(marker_text: Option<&str>) -> bool { marker_text.and_then(|text| serde_json::from_str::<Value>(text).ok()).is_some_and(|value| value["by"] == "join") }

    /// 🧭️ Whether the boot stage ordered a receive-only restart of this replica: the marker `REBASELINE_FILE` exists until a full publish lifted it (twin of `rebaselineActiveV1`).
    pub fn rebaseline_active(&self) -> bool { absolute(&self.settings.worktree, REBASELINE_FILE).exists() }

    /// 🧭️ Whether the replica applied everything the mesh published: after a refresh nothing waits in the apply queue and no origin (the held ones aside) lags behind its head (twin of `rebaselineCaughtUpV1`).
    fn rebaseline_caught_up(&mut self) -> bool {
        if self.refresh().is_err() || self.has_open_queue() { return false; }
        let Ok(origins) = list_origins(&self.settings.store) else { return false };
        let own = self.settings.origin.clone();
        for origin in origins.into_iter().filter(|origin| *origin != own) {
            if self.publisher_held(&origin) { continue; }
            let Ok(Some(head)) = semio_framework_replica_journal::read::read_head(&self.settings.store, &origin) else { continue };
            if !self.cursors.get(&origin).is_some_and(|cursor| (cursor.segment, cursor.bytes) >= (head.segment, head.bytes)) { return false; }
        }
        true
    }

    /// 📤️ Publishes the given paths: a changed file or link becomes a put or link event, a vanished one a delete event; an unchanged one is skipped, a file whose bytes did not change but whose stamp did is only touched.
    pub fn publish_paths(&mut self, paths: &[String]) -> Result<Report, Error> {
        self.pack_budget_left = self.pack_slice_bytes;
        self.check_progress = None;
        if self.publish_blocked() { return Ok(Report::default()); }
        self.lift_resync();
        if !self.rebaseline_active() && self.register_lag() {
            if self.lag_marked { return Ok(Report { retry: paths.to_vec(), ..Report::default() }); }
            self.lag_marked = true;
            self.mark_rebaseline(serde_json::json!({"by": "guard", "reason": "register-lag"}));
        }
        self.register_lag();
        let ground = self.publish_ground();
        if ground != "ok" && !(ground == "register" && self.rebaseline_active()) { return Ok(Report::default()); }
        let mut rebasing = self.rebaseline_active();
        if rebasing && rebaseline_verdict(true, self.rebaseline_caught_up(), "none", false) == "hold" { return Ok(Report { retry: paths.to_vec(), ..Report::default() }); }
        if rebasing && !self.compare_done() { return Ok(Report { retry: paths.to_vec(), ..Report::default() }); }
        if rebasing && !self.head_compared {
            self.requeue();
            if self.open_queue() > 0 { return Ok(Report { retry: paths.to_vec(), ..Report::default() }); }
            self.head_compared = true;
        }
        let restoring = rebasing;
        let marker_text = if restoring { self.compare_marker() } else { None };
        if rebasing && self.head_compared && self.open_queue() == 0 && self.compare_done() { self.rebaseline_lift(); rebasing = false; }
        self.reload_ignore();
        self.warm_modules();
        let mut report = Report { scanned: paths.len() as u64, ..Report::default() };
        self.paused = false;
        let (mut events, mut updates, mut deletions): (Vec<Event>, Vec<(String, Known)>, Vec<String>) = (vec![], vec![], vec![]);
        let wall_ms = wall(&self.settings) as f64;
        let mut folded: Option<HashMap<String, String>> = None;
        let mut stored: Option<HashSet<String>> = None;
        let mut history: Option<HashSet<String>> = None;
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
                if !shared(path, false, &self.rules()) { self.files.remove(path); continue; }
                if rebasing && matches!(self.manifest.get(path).map(|entry| &entry.operation), Some(Operation::Put { .. })) && !path.starts_with(".git/") && !path.starts_with(".cache/f/") { self.files.remove(path); self.queue.insert(path.clone()); continue; }
                if current.as_ref().is_some_and(|known| !matches!(known.entry.operation, Operation::Delete)) && !self.manifest_queued(path) {
                    if matches!(self.manifest.get(path).map(|entry| &entry.operation), Some(Operation::Put { .. } | Operation::Link { .. })) || stored.get_or_insert_with(|| self.stored_put_paths()).contains(path) { deletions.push(path.clone()); } else { self.files.remove(path); }
                }
                continue;
            };
            if meta.is_dir() || !admitted[index] { continue; }
            if loose_object_id(path).is_some() && self.loose_held(path) { report.touched += 1; continue; }
            if self.manifest_queued(path) && (current.is_some() || !(path.starts_with(".git/") || path.starts_with(".cache/f/")) || self.manifest.get(path).is_some_and(|entry| matches!(entry.operation, Operation::Delete) || follow::holds_published_bytes(&target, &self.settings.store, &self.lineage, path))) { report.retry.push(path.clone()); continue; }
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
                updates.push((path.clone(), Known { entry: Entry { hlc, operation: Operation::Link { target: text } }, mtime_ms, seen_ms: Some(wall_ms), unverified: false }));
                continue;
            }
            if !meta.is_file() { continue; }
            if let Some(known) = &current {
                if let Operation::Put { bytes, executable: recorded, .. } = &known.entry.operation {
                    if *bytes == meta.len() && (self.settings.modeless || *recorded == executable) {
                        if known.mtime_ms == mtime_ms && !known.racy() { continue; }
                        if follow::addressed(path) && *bytes > objectsum::FULL_LIMIT {
                            if let (Some(seen), Ok((now, read))) = (self.probes.get(path), objectsum::probe(&target, *bytes)) {
                                self.probed_bytes += read;
                                if *seen == now { updates.push((path.clone(), Known { entry: known.entry.clone(), mtime_ms, seen_ms: Some(wall_ms), unverified: false })); report.touched += 1; continue; }
                            }
                        }
                    }
                }
            }
            if follow::addressed(path) {
                let verdict = match self.damaged_seen.get(path) {
                    Some((length, stamp, reason)) if *length == meta.len() && *stamp == mtime_ms => *reason,
                    _ => {
                        let mut found = objectsum::damaged(&self.settings.worktree, path, &target, meta.len());
                        let pack = path.starts_with(".git/objects/pack/") && path.ends_with(".pack") && meta.len() >= 32;
                        if found.is_none() && pack {
                            let check = self.pack_checks.entry(path.clone()).or_insert_with(|| objectsum::PackCheck::new(meta.len(), mtime_ms));
                            if check.length != meta.len() || check.mtime_ms != mtime_ms { *check = objectsum::PackCheck::new(meta.len(), mtime_ms); }
                            let stop = self.stop_checks;
                            match objectsum::pack_step(check, &target, &mut self.pack_budget_left, &|| stop) {
                                Ok(Some(true)) => {}
                                Ok(Some(false)) => found = Some("pack-content-mismatch"),
                                Ok(None) => { self.check_progress = Some((path.clone(), check.offset, check.length)); report.retry.push(path.clone()); continue; }
                                Err(_) => { self.pack_checks.remove(path); report.retry.push(path.clone()); continue; }
                            }
                            self.pack_checks.remove(path);
                        }
                        if pack { self.damaged_seen.insert(path.clone(), (meta.len(), mtime_ms, found)); }
                        found
                    }
                };
                if objectsum::unchecked(path, meta.len()) {
                    self.faults.note(faults::Fault { kind: "object-unchecked", origin: self.settings.origin.clone(), path: Some(path.clone()), segment: None, byte: None, event: None, reason: "loose-object-over-4-MiB".to_owned(), since_ms: wall_ms as u64, last_ms: wall_ms as u64, count: 0 }, wall_ms as u64);
                }
                if let Some(reason) = verdict {
                    self.faults.note(faults::Fault { kind: "object-damaged", origin: self.settings.origin.clone(), path: Some(path.clone()), segment: None, byte: None, event: None, reason: reason.to_owned(), since_ms: wall_ms as u64, last_ms: wall_ms as u64, count: 0 }, wall_ms as u64);
                    continue;
                }
                if !objectsum::unchecked(path, meta.len()) { self.faults.resolve_path(path); }
            }
            let stamp = format!("{mtime_ms}:{}:", meta.len());
            if self.churn.admit(path, &stamp, meta.len()) == Admit::Hold { report.retry.push(path.clone()); continue; }
            if self.module_blocks(path, meta.len()) { report.retry.push(path.clone()); continue; }
            let recorded = match current.as_ref().map(|known| &known.entry.operation) { Some(Operation::Put { sha256, bytes, executable }) => Some((sha256.clone(), *bytes, *executable)), _ => None };
            let modeless = self.settings.modeless;
            let decide = |sha: &str| if modeless { recorded.as_ref().is_some_and(|row| row.2) } else { executable || recorded.as_ref().is_some_and(|row| row.2 && row.0 != sha) };
            let (sha256, bytes, exec, touch, by_others) = if let Some((known_sha, known_bytes, _)) = recorded.as_ref().filter(|row| row.1 == meta.len()) {
                let hashed = hash_file(&target)?;
                if !hashed.stable { report.retry.push(path.clone()); continue; }
                if hashed.sha256 != *known_sha && durable::verdict(Some((known_sha, *known_bytes)), &hashed.sha256, hashed.bytes, durable::zero_file(&target)?) == durable::Verdict::Restore {
                    if follow::restore_torn(self, path, known_sha, *known_bytes, recorded.as_ref().is_some_and(|row| row.2))? { report.restored += 1; } else { report.retry.push(path.clone()); }
                    continue;
                }
                let exec = decide(&hashed.sha256);
                if hashed.sha256 == *known_sha && recorded.as_ref().is_some_and(|row| row.2 == exec) { (hashed.sha256, *known_bytes, exec, true, false) }
                else {
                    let stored = self.settings.mutate("blob", || Ok(store_blob(&self.settings.store, &self.settings.origin, &target, StoreOptions { known: Some((hashed.sha256.clone(), hashed.bytes)), ..StoreOptions::plain(&never) })?))?;
                    if !stored.stable { report.retry.push(path.clone()); continue; }
                    let by_others = self.published_by_others(&hashed.sha256, stored.created) && history.get_or_insert_with(|| self.stored_shas()).contains(&hashed.sha256);
                    (hashed.sha256, hashed.bytes, exec, false, by_others)
                }
            } else {
                let stored = self.settings.mutate("blob", || Ok(store_blob(&self.settings.store, &self.settings.origin, &target, StoreOptions::plain(&never))?))?;
                if !stored.stable { report.retry.push(path.clone()); continue; }
                let exec = decide(&stored.sha256);
                let by_others = self.published_by_others(&stored.sha256, stored.created) && history.get_or_insert_with(|| self.stored_shas()).contains(&stored.sha256);
                (stored.sha256, stored.bytes, exec, false, by_others)
            };
            if follow::addressed(path) && bytes > objectsum::FULL_LIMIT {
                if let Ok((digest, read)) = objectsum::probe(&target, bytes) { self.probed_bytes += read; self.probes.insert(path.clone(), digest); }
            }
            if touch {
                if let Some(known) = current { updates.push((path.clone(), Known { mtime_ms, seen_ms: Some(wall_ms), unverified: false, ..known })); report.touched += 1; }
                continue;
            }
            if loose_object_id(path).is_some() {
                if let Some(Entry { hlc, operation: Operation::Put { sha256: held, bytes: held_bytes, .. } }) = self.manifest.get(path) {
                    if *held == sha256 && *held_bytes == bytes { updates.push((path.clone(), Known { entry: Entry { hlc: hlc.clone(), operation: Operation::Put { sha256, bytes, executable: exec } }, mtime_ms, seen_ms: Some(wall_ms), unverified: false })); report.touched += 1; continue; }
                    if !objectsum::unchecked(path, bytes) {
                        updates.push((path.clone(), Known { entry: Entry { hlc: hlc.clone(), operation: Operation::Put { sha256, bytes, executable: exec } }, mtime_ms, seen_ms: Some(wall_ms), unverified: false }));
                        self.queue.remove(path);
                        report.touched += 1;
                        continue;
                    }
                }
            }
            if current.is_none() && self.manifest_queued(path) {
                if let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = self.manifest.get(path).cloned() {
                    if head != sha256 && ((by_others && self.history_holds(path, &sha256)) || ring_holds(&self.ring_of(path, &head).ring.clone(), &head, &sha256, None)) { report.retry.push(path.clone()); continue; }
                }
            }
            if restoring && !path.starts_with(".git/") && !path.starts_with(".cache/f/") {
                let (kind, same) = match self.manifest.get(path).map(|entry| &entry.operation) { Some(Operation::Put { sha256: head, .. }) => ("put", *head == sha256), Some(Operation::Delete) => ("delete", false), _ => ("none", false) };
                if rebaseline_verdict(true, true, kind, same) == "restore" && !(kind == "none" && Self::joining_marker(marker_text.as_deref())) && !self.edited_after_marker(marker_text.as_deref(), path, &target) {
                    let head = self.manifest.get(path).cloned().unwrap_or_else(|| Entry { hlc: self.mint().unwrap_or_default(), operation: Operation::Delete });
                    let _ = follow::keep_lost(self, path, &target, &head.hlc);
                    let reason = format!("rebaseline: content {} differs from the mesh head", &sha256[..12.min(sha256.len())]);
                    self.note_stale_write(path, &sha256, &match &head.operation { Operation::Put { sha256: held, .. } => held.clone(), _ => String::new() }, &head.hlc, reason, wall_ms as u64);
                    if kind == "put" {
                        updates.push((path.clone(), Known { entry: head, mtime_ms, seen_ms: Some(wall_ms), unverified: false }));
                        self.echo_restores.insert(path.clone());
                        self.queue.insert(path.clone());
                    } else { let _ = fs::remove_file(&target); }
                    report.stale.push((path.clone(), sha256.clone()));
                    continue;
                }
            }
            let origin = self.settings.origin.clone();
            let revert = current.as_ref().is_some_and(|known| matches!(&known.entry.operation, Operation::Put { sha256: held, .. } if *held != sha256)) && self.gate.revert_covers(&self.settings, &origin, wall_ms as u64, path);
            let echo = if revert { EchoVerdict::Publish } else { self.echo_verdict(path, &sha256, mtime_ms as u64, wall_ms as u64) };
            if echo != EchoVerdict::Publish {
                if let (EchoVerdict::Hold, Some(record)) = (echo, self.echoes.get(path)) { report.echo.push((path.clone(), record.replaced.clone(), record.applied.clone())); }
                report.retry.push(path.clone());
                continue;
            }
            if !revert && !path.starts_with(".git/") && !path.starts_with(".cache/f/") {
                let head = match self.manifest.get(path) { Some(entry) if matches!(entry.operation, Operation::Put { .. }) => Some(entry.clone()), _ => None };
                let head_sha = head.as_ref().and_then(|entry| match &entry.operation { Operation::Put { sha256: held, .. } => Some(held.as_str()), _ => None });
                let register = current.as_ref().map(|known| (known.mtime_ms as u64, known.seen_ms.map(|seen| seen as u64)));
                if let Some(head) = head.as_ref().filter(|_| unproven_revert_is_stale(head_sha, &sha256, by_others, register, mtime_ms as u64, (mtime_ms as u64) < self.watching_ms) && self.history_holds(path, &sha256)) {
                    let _ = follow::keep_lost(self, path, &target, &head.hlc);
                    let reason = format!("{} content {} (origin {}) is an earlier version of head {} (origin {}) that no write after the last sync proves, the head stays", path, &sha256[..12.min(sha256.len())], self.settings.origin, &head_sha.unwrap_or_default()[..12.min(head_sha.unwrap_or_default().len())], hlc_origin(&head.hlc));
                    self.note_stale_write(path, &sha256, head_sha.unwrap_or_default(), &head.hlc, reason, wall_ms as u64);
                    updates.push((path.clone(), Known { entry: head.clone(), mtime_ms, seen_ms: Some(wall_ms), unverified: false }));
                    self.echo_restores.insert(path.clone());
                    self.queue.insert(path.clone());
                    report.stale.push((path.clone(), sha256.clone()));
                    continue;
                }
            }
            if let Some(known) = current.as_ref().filter(|_| !revert) {
                if let Operation::Put { sha256: held, .. } = &known.entry.operation {
                    let published_before = || by_others;
                    if *held != sha256 && ((jump_leftover(self.jump_ms, mtime_ms as u64) && published_before()) || self.echoes.get(path).is_some_and(|record| record.applied == sha256) || (self.kept_edits.get(path.as_str()) != Some(&(mtime_ms as u64)) && stale_base_is_stale(hlc::parse_hlc(&known.entry.hlc).ok().map(|parsed| parsed.ms), mtime_ms as u64, stale_base_slack_seconds(), stale_base_floor_milliseconds()))) {
                        let _ = follow::keep_lost(self, path, &target, &known.entry.hlc);
                        let reason = format!("content {} predates its base {}", &sha256[..12.min(sha256.len())], &held[..12.min(held.len())]);
                        self.note_stale_write(path, &sha256, held, &known.entry.hlc, reason, wall_ms as u64);
                        updates.push((path.clone(), Known { entry: known.entry.clone(), mtime_ms, seen_ms: Some(wall_ms), unverified: false }));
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
            if !path.starts_with(".git/") && !path.starts_with(".cache/f/") && follow::holds::conflicted(&self.settings.worktree, path) { continue; }
            let hlc = self.mint()?;
            let unverified = current.as_ref().is_some_and(|known| known.unverified);
            let base = recorded.filter(|_| !unverified).map(|row| row.0);
            if !revert && !path.starts_with(".git/") && !path.starts_with(".cache/f/") {
                if let Some((head_entry, head)) = self.manifest.get(path).and_then(|entry| match &entry.operation { Operation::Put { sha256: head, .. } => Some((entry.clone(), head.clone())), _ => None }) {
                    let head_hlc = head_entry.hlc.clone();
                    let ring = self.ring_of(path, &head).ring.clone();
                    if stale_writer_holds(&ring, &head, &sha256, base.as_deref(), hlc_age_seconds(&head_hlc, &hlc), stale_writer_grace_seconds()) {
                        let _ = follow::keep_lost(self, path, &target, &head_hlc);
                        let reason = format!("content {} is written on base {} while the head {} is older than the grace of a concurrent edit, the head stays", &sha256[..12.min(sha256.len())], base.as_deref().map_or("-", |each| &each[..12.min(each.len())]), &head[..12.min(head.len())]);
                        self.note_stale_write(path, &sha256, &head, &head_hlc, reason, wall_ms as u64);
                        updates.push((path.clone(), Known { entry: head_entry, mtime_ms, seen_ms: Some(wall_ms), unverified: false }));
                        self.echo_restores.insert(path.clone());
                        self.queue.insert(path.clone());
                        report.stale.push((path.clone(), sha256.clone()));
                        continue;
                    }
                }
            }
            if lineage::stale(&self.lineage, path, self.manifest.get(path), self.bases.get(path).map(String::as_str), &sha256, base.as_deref()) {
                self.stale_refused += 1;
                self.queue.insert(path.clone());
                continue;
            }
            if self.sampling { self.latency.publish(wall_ms - mtime_ms); }
            events.push(Event { hlc: hlc.clone(), path: path.clone(), operation: Operation::Put { sha256: sha256.clone(), bytes, executable: exec }, base: base.clone(), kind: Some(if (current.as_ref().is_some_and(|known| matches!(known.entry.operation, Operation::Delete)) && base.is_none() && self.lineage.knows(path, &sha256)) { Kind::Reassert } else { Kind::File { executable: None } }) });
            updates.push((path.clone(), Known { entry: Entry { hlc, operation: Operation::Put { sha256, bytes, executable: exec } }, mtime_ms, seen_ms: Some(wall_ms), unverified: false }));
            report.bytes += bytes;
        }
        deletions.sort();
        for path in std::mem::take(&mut deletions) { if self.module_delete_blocks(&path) { report.retry.push(path); } else { deletions.push(path); } }
        { let rules = self.rules(); deletions.retain(|path| rules.may_retire(path)); }
        self.expand_retired_packs(&mut deletions);
        self.derive_retired_packs(&mut deletions);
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
        let all: Vec<Event> = events.iter().chain(removed.iter()).cloned().collect();
        if !all.is_empty() {
            self.ensure_home()?;
            let marks = if self.group_sets && self.fleet_reads_sets() { mark_sets(&all) } else { Vec::new() };
            self.settings.mutate("append", || Ok(append_events_marked(&self.settings.store, &self.settings.origin, &all, &marks, &mut |_| {}, &never).map(|_| ())?))?;
        }
        report.published += events.len() as u64;
        report.deleted += removed.len() as u64;
        for event in &events {
            if let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = self.manifest.get(&event.path) { self.lineage.supersede(&event.path, head); }
            self.manifest.insert(event.path.clone(), event.entry());
            match &event.base { Some(base) => { self.bases.insert(event.path.clone(), base.clone()); } None => { self.bases.remove(&event.path); } }
        }
        for (path, known) in updates { self.files.insert(path, known); }
        for event in &removed {
            self.manifest.insert(event.path.clone(), event.entry());
            self.files.insert(event.path.clone(), Known { entry: event.entry(), mtime_ms: 0.0, seen_ms: None, unverified: true });
            follow::prune(&self.settings.worktree, &event.path);
        }
        Ok(report)
    }

    /// 🧳️ Whether publishers may mark events with a change set now: every live other origin advertises protocol 4 (twin of `fleetReadsSetsV1`). The answer is kept for 30 seconds; a grouping replica advertises protocol 4 itself.
    fn fleet_reads_sets(&self) -> bool {
        let now = wall(&self.settings);
        if let Some((at, answer)) = self.sets_read.get() { if now.saturating_sub(at) < 30_000 { return answer; } }
        let origins = store_paths(&self.settings.store).origins;
        let own = origins.join(&self.settings.origin);
        let _ = fs::create_dir_all(&own);
        let body = "{\"version\":1,\"protocol\":4}";
        if fs::read_to_string(own.join("protocol.json")).ok().as_deref() != Some(body) {
            let temp = own.join(format!("protocol.json.{}.tmp", std::process::id()));
            if fs::write(&temp, body).is_ok() { let _ = fs::rename(&temp, own.join("protocol.json")); }
        }
        let live = 7 * 24 * 3600 * 1000;
        let answer = fs::read_dir(&origins).into_iter().flatten().flatten().filter(|entry| entry.file_name().to_string_lossy() != self.settings.origin.as_str() && !entry.file_name().to_string_lossy().starts_with('.')).all(|entry| {
            let seen = fs::metadata(entry.path().join("attest.json")).and_then(|meta| meta.modified()).ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map(|time| time.as_millis() as u64);
            if seen.is_none_or(|seen| now.saturating_sub(seen) > live) { return true; }
            fs::read_to_string(entry.path().join("protocol.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["protocol"].as_u64()).unwrap_or(1) >= 4
        });
        self.sets_read.set(Some((now, answer)));
        answer
    }

    /// 🗑️ Adds the delete of every file of a retired pack that is gone from the disk but still a put in the register (a restart between the removal and the round leaves such files out of `files`): a replaced pack leaves the fleet with all its files.
    fn expand_retired_packs(&mut self, deletions: &mut Vec<String>) {
        let files = { let rules = self.rules(); rules.retired_pack_files() };
        for path in files {
            if deletions.contains(&path) || fs::symlink_metadata(absolute(&self.settings.worktree, &path)).is_ok() { continue; }
            let Some(entry) = self.manifest.get(&path).cloned() else { continue };
            self.files.entry(path.clone()).or_insert(Known { entry, mtime_ms: 0.0, seen_ms: None, unverified: true });
            deletions.push(path);
        }
        deletions.sort();
    }

    /// 🧾️ Derives the retirement of an own pack that a restart left without authorisation: its `.pack` is gone from the disk while a newer own `.pack` of the right length is held, and every object id of its `.idx` (read from the store blob) is in the `.idx` of a pack held on disk or is loose; only then do its files in the register become normal deletes. A missing `.idx` blob or an uncovered id deletes nothing and raises the fault `retire-idx-missing` or `retire-uncovered` with the count. Packs of other origins are never derived.
    /// @see ./🧬️schema/🔣️.json
    fn derive_retired_packs(&mut self, deletions: &mut Vec<String>) {
        let origin = self.settings.origin.clone();
        let (mut gone, mut held): (Vec<(String, String)>, Vec<String>) = (Vec::new(), Vec::new());
        for (path, entry) in &self.manifest {
            let Some(stem) = path.strip_prefix(PACK_PATH).and_then(|name| name.strip_suffix(".pack")) else { continue };
            let Operation::Put { bytes, .. } = &entry.operation else { continue };
            if !stem.starts_with("pack-") || entry.hlc.splitn(3, '-').nth(2) != Some(origin.as_str()) { continue; }
            match fs::metadata(absolute(&self.settings.worktree, path)) {
                Ok(meta) if meta.is_file() && meta.len() == *bytes => held.push(entry.hlc.clone()),
                Err(error) if error.kind() == io::ErrorKind::NotFound => gone.push((stem.to_owned(), entry.hlc.clone())),
                _ => {}
            }
        }
        gone.sort();
        for (stem, hlc) in gone {
            if !held.iter().any(|newer| *newer > hlc) { continue; }
            let pack = format!("{PACK_PATH}{stem}.pack");
            let now = wall(&self.settings);
            match self.retire_coverage(&stem) {
                Ok(()) => {
                    self.faults.resolve_path(&pack);
                    for extension in PACK_FILES {
                        let path = format!("{PACK_PATH}{stem}.{extension}");
                        if deletions.contains(&path) || fs::symlink_metadata(absolute(&self.settings.worktree, &path)).is_ok() { continue; }
                        let Some(entry) = self.manifest.get(&path).filter(|entry| matches!(entry.operation, Operation::Put { .. })).cloned() else { continue };
                        self.files.entry(path.clone()).or_insert(Known { entry, mtime_ms: 0.0, seen_ms: None, unverified: true });
                        deletions.push(path);
                    }
                }
                Err((kind, uncovered)) => {
                    let reason = if kind == "retire-uncovered" { uncovered.to_string() } else { format!("{stem}.idx") };
                    self.faults.note(faults::Fault { kind, origin: origin.clone(), path: Some(pack), segment: None, byte: None, event: None, reason, since_ms: now, last_ms: now, count: 0 }, now);
                }
            }
        }
        deletions.sort();
        deletions.dedup();
    }

    /// 🔎️ Whether every object id of the old pack index is in the index of a pack held on disk or is a loose object; the verdict is kept until the set of indexes on disk changes.
    fn retire_coverage(&mut self, stem: &str) -> Result<(), (&'static str, u64)> {
        let directory = absolute(&self.settings.worktree, PACK_PATH.trim_end_matches('/'));
        let mut disk: Vec<PathBuf> = fs::read_dir(&directory).into_iter().flatten().flatten().map(|item| item.path()).filter(|path| path.extension().is_some_and(|extension| extension == "idx") && path.file_stem().is_some_and(|name| name != stem)).collect();
        disk.sort();
        let signature = disk.iter().map(|path| format!("{}:{}", path.display(), fs::metadata(path).map_or(0, |meta| meta.len()))).collect::<Vec<_>>().join(",");
        if let Some((seen, verdict)) = self.retire_checked.get(stem) { if *seen == signature { return *verdict; } }
        let verdict = retire_verdict(&self.manifest, &self.settings.store, &self.settings.worktree, stem, &disk);
        self.retire_checked.insert(stem.to_owned(), (signature, verdict));
        verdict
    }

    /// 🪞️ The echo-revert verdict on one local write (schema `EchoRevertPolicy`): a write of the content the last apply of the path replaced is held inside the window and answered with a restore of the applied content once the window expired; every other write is published.
    fn echo_verdict(&mut self, path: &str, sha256: &str, write_ms: u64, now_ms: u64) -> EchoVerdict {
        let held = self.echo_held.get(path).is_some_and(|sha| sha == sha256);
        let verdict = echo_revert_verdict(self.echoes.get(path), sha256, write_ms, now_ms, echo_revert_window_seconds(), held);
        match verdict {
            EchoVerdict::Publish => { self.echo_held.remove(path); }
            EchoVerdict::Hold => { self.echo_held.insert(path.to_owned(), sha256.to_owned()); }
            EchoVerdict::Restore => { self.echo_restores.insert(path.to_owned()); self.queue.insert(path.to_owned()); }
        }
        verdict
    }

    /// 🌱️ Whether the path is new to this replica (`new_path_put_verdict` for a held sender): the manifest and the local register know no head and no tombstone of it.
    pub fn new_path(&self, path: &str) -> bool {
        let operations = [self.manifest.get(path).map(|entry| &entry.operation), self.files.get(path).map(|known| &known.entry.operation)];
        let head = operations.iter().flatten().any(|operation| !matches!(operation, Operation::Delete));
        let tombstone = operations.iter().flatten().any(|operation| matches!(operation, Operation::Delete));
        new_path_put_verdict(true, head, tombstone).admit
    }

    /// 🌱️ What a retired origin still publishes (twin of `publishNewPathsV1`; `held_edits` collects the paths it leaves unpublished because their file differs from what it applied, for the daemon to report once per walk): the first put of every given path this replica knows no head or tombstone of, nothing else (no modification, no delete, no reasserted path). A first put cannot overwrite anything and so cannot be stale, while the tree of a retired origin may be older than the fleet in every path it has a head of; the receivers admit exactly these puts (`retired_put_verdict`, reason `new-path`).
    pub fn publish_new_paths(&mut self, paths: &[String]) -> Result<Report, Error> {
        let fresh: Vec<String> = paths.iter().filter(|path| self.new_path(path)).cloned().collect();
        let held: Vec<String> = paths.iter().filter(|path| !self.new_path(path) && !path.starts_with(".cache/f/") && fs::symlink_metadata(self.settings.worktree.join(path.as_str())).is_ok_and(|meta| meta.is_file() && !self.unchanged(path, &meta))).cloned().collect();
        self.held_edits.extend(held);
        self.publish_paths(&fresh)
    }

    /// 🔁️ Declares that this replica was stalled and resumes now: files stamped before this moment were not watched.
    pub fn mark_resumed(&mut self) { self.watching_ms = wall(&self.settings); }

    /// 🧓️ Raises the `stale-base-write` finding of one held write and logs it as one line of `.cache/f/lost/stale-writes.jsonl` (path, the loser digest with this origin, the head digest with the origin of its hlc), the record the stale-write blocker reporter folds per path; a failing append never fails the publish.
    /// @see ../📣️stale-report/🧬️schema/🔣️.json `StaleWrite`
    fn note_stale_write(&mut self, path: &str, loser: &str, head_sha: &str, head_hlc: &str, reason: String, wall_ms: u64) {
        self.faults.note(faults::Fault { kind: "stale-base-write", origin: self.settings.origin.clone(), path: Some(path.to_owned()), segment: None, byte: None, event: None, reason, since_ms: wall_ms, last_ms: wall_ms, count: 0 }, wall_ms);
        let log = absolute(&self.settings.worktree, STALE_WRITES_FILE);
        let line = serde_json::json!({"version": 1, "path": path, "loser": {"sha256": loser, "origin": self.settings.origin}, "head": {"sha256": head_sha, "origin": hlc_origin(head_hlc)}, "atMs": wall_ms});
        use std::io::Write;
        let _ = (|| -> std::io::Result<()> {
            if let Some(parent) = log.parent() { fs::create_dir_all(parent)?; }
            if fs::metadata(&log).is_ok_and(|meta| meta.len() > STALE_WRITES_LIMIT_BYTES) { fs::rename(&log, log.with_extension("jsonl.old"))?; }
            let mut file = fs::OpenOptions::new().create(true).append(true).open(&log)?;
            writeln!(file, "{line}")
        })();
    }

    /// 🔭️ Publishes the whole shared tree: every file and link of the worktree and every path this replica holds as live.
    pub fn publish_all(&mut self) -> Result<Report, Error> {
        if self.publish_blocked() { return Ok(Report::default()); }
        let paths = self.walk_paths(&|| false);
        self.lift_resync();
        let rebasing = self.rebaseline_active();
        let report = self.publish_paths(&paths)?;
        if rebasing && report.retry.iter().all(|path| self.unappliable(path)) && self.open_queue() == 0 && self.compare_done() && self.rebaseline_active() { self.rebaseline_lift(); }
        Ok(report)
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

/// 🧪️ Test seam: the scenario tests fold remote events straight into a replica; compiled only with the `testkit` feature.
#[cfg(feature = "testkit")]
impl Replica {
    pub fn fold_testkit(&mut self, origin: &str, events: Vec<Event>) -> Result<usize, Error> { self.fold(origin, events) }
}

/// 🧳️ The change-set marks of the events of one quiet window (schema `SetPlanCase`, twin of `markSetsV1`): puts and deletes are planned together, the id of a set is the hlc of its first member in path order, `None` for an event outside every set.
fn mark_sets(events: &[Event]) -> Vec<Option<(String, u64)>> {
    use semio_framework_replica_tiers::{set_plan, SET_MAX_BYTES, SET_MAX_MEMBERS, SET_MIN_MEMBERS};
    let members: Vec<(String, u64)> = events.iter().filter_map(|event| match &event.operation { Operation::Put { bytes, .. } => Some((event.path.clone(), *bytes)), Operation::Delete => Some((event.path.clone(), 0)), Operation::Link { .. } => None }).collect();
    let (sets, _) = set_plan(&members, SET_MIN_MEMBERS, SET_MAX_MEMBERS, SET_MAX_BYTES);
    let by: std::collections::HashMap<&str, &str> = events.iter().map(|event| (event.path.as_str(), event.hlc.as_str())).collect();
    let mut mark: std::collections::HashMap<&str, (String, u64)> = std::collections::HashMap::new();
    for set in &sets { let id = by[set[0].as_str()].to_owned(); for path in set { mark.insert(path.as_str(), (id.clone(), set.len() as u64)); } }
    events.iter().map(|event| mark.get(event.path.as_str()).cloned()).collect()
}
