//! ⚙️ The publish and follow core of a replica in Rust: local changes of explicit paths become journal events, journal events of other origins become files of the worktree; the same scenarios as the TypeScript daemon (`🧬️schema/🔣️.json`) play against both.
//! @see ./🧪️tests/🧫️fixtures/🌐️scenarios.json

use semio_framework_replica_boundary::{hash::hash_file, ignore::Ignore, policy::refuse_path};
use semio_framework_replica_journal::{event::{Entry, Event, Kind, Operation}, hlc::{self, Clock}, store::{list_origins, store_paths}, Error as JournalError};
use semio_framework_replica_tiers::{stale_hold_release_verdict, stale_writer_holds, stale_writer_grace_seconds, breach_authority_verdict, rebaseline_edit_verdict, register_lag_verdict, publish_ground_verdict, PUBLISH_GROUND_RETRY_MILLISECONDS, REGISTER_LAG_CHECK_MILLISECONDS, REBASELINE_FILE, fallback_code, held_stays_held, ring_holds, JUMP_MEMO, RING_MEMO, minimum_publish_code, publish_check_seconds, new_path_put_verdict, probation_put_verdict, publish_gate_verdict, retired_put_verdict, EchoRecord, PublishGate, PublishObservation};
use semio_framework_watch_policy::ChurnGate;
use serde_json::{json, Value};

/// 🧱️ The name of the state memo that keeps the bases of kept local files.
pub const KEPT_MEMO: &str = "kept";
pub const ALIVE_MEMO: &str = "alive";
use std::{collections::{BTreeMap, BTreeSet, HashMap, HashSet}, fs, io, path::{Path, PathBuf}};

#[path = "🛬️follow/🦀️.rs"]
mod turn;
pub use semio_framework_replica_journal::{faults, lineage};
pub use semio_framework_replica_manifest_proof::seed;
#[path = "🔏️rules/🦀️.rs"]
pub mod rules;
#[path = "🌿️stage/🦀️.rs"]
pub mod stage;
use semio_framework_replica_engine_gate as gate;
use semio_framework_replica_engine_compare as compare;
use semio_framework_replica_engine_ring as ring;
use semio_framework_replica_engine_history as history;
use semio_framework_replica_engine_retire as retire;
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
#[path = "👀️unpublished/🦀️.rs"]
pub mod unpublished;
pub use semio_framework_replica_apply::{durable, module_hold};
pub use semio_framework_replica_packgate::objectsum;

pub use semio_framework_replica_boundary::case::{case_collision_finding, case_rename_plan, fold_path, rename_case, spelling_outranks, CaseRenameStep};

use semio_framework_replica_engine_base::{absolute, mtime_of, policy, wall, Error, Known, Settings};

/// 📋️ What one publish turn did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report { pub scanned: u64, pub published: u64, pub deleted: u64, pub touched: u64, pub bytes: u64, pub restored: u64, pub retry: Vec<String>, pub left: Vec<String>, pub echo: Vec<(String, String, String)>, pub stale: Vec<(String, String)>, pub collisions: Vec<(String, String)> }

/// 🪞️ One replica: its files, the manifest folded from every origin, the read cursors and the clock.
pub struct Replica {
    pub settings: Settings,
    pub files: BTreeMap<String, Known>,
    pub manifest: HashMap<String, Entry>,
    pub cursors: BTreeMap<String, semio_framework_replica_journal::event::Cursor>,
    pub clock: Clock,
    pub memos: BTreeMap<String, Vec<u8>>,
    pub ignore: Ignore,
    #[doc(hidden)] pub churn: ChurnGate,
    #[doc(hidden)] pub home: bool,
    pub dropped: HashMap<String, String>,
    pub queue: BTreeSet<String>,
    #[doc(hidden)] pub bases: HashMap<String, String>,
    #[doc(hidden)] pub lineage: lineage::Lineage,
    pub stale_refused: u64,
    pub(crate) shas_cache: std::cell::RefCell<Option<(u64, HashSet<String>)>>,
    #[doc(hidden)] pub follow_cursor: Option<(String, String)>,
    pub follow_plan: std::collections::VecDeque<String>,
    pub marker: Option<Box<dyn Fn(&'static str)>>,
    pub gate: gate::Gate,
    pub generation: u32,
    pub paused: bool,
    pub unpublished: unpublished::Watch,
    pub capped: Vec<String>,
    pub latency: semio_framework_replica_tiers::Latency,
    pub sampling: bool,
    pub started_ms: u64,
    /// 🔁️ The wall time from which this replica has watched the tree: a file stamped before it was written while the replica was down or stalled, so it proves no edit and known earlier content found in it is a stale copy.
    pub watching_ms: u64,
    /// ⛳️ The window a resume did not watch starts here: the last turn before it.
    pub unwatched_ms: u64,
    /// 💓️ The wall time of the last follow turn or publish pass.
    pub alive_ms: u64,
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
    pub kept_marks: HashMap<String, (u64, Option<String>)>,
    pub held_edits: HashSet<String>,
    pub publish_gates: HashMap<String, (u64, PublishGate, Option<u64>)>,
    /// 🔓️ The last `HELD_LINE_DEPTH` contents of each (origin, path) that the publish gate saw, held or not: a put whose base and head both lie in the line continues the own line of the origin (`held_stays_held` `chain`); bounded by `HELD_LINES` paths.
    pub held_lines: HashMap<(String, String), Vec<String>>,
    pub retirements: HashMap<String, (u64, Option<(String, bool, Option<u64>)>)>,
    #[doc(hidden)] pub lag_checked: (u64, bool),
    pub(crate) ground: (u64, u64, u64, u64),
    pub unsealed: bool,
    #[doc(hidden)] pub lag_marked: bool,
    #[doc(hidden)] pub head_compared: bool,
    /// 🚨️ The origins that published a put differing from the head of its path while on probation (origin, path, hlc of the put), for the daemon to retire again: the engine decides, the daemon writes the record.
    pub probation_breaches: Vec<(String, String, String)>,
    pub breach_events: HashMap<String, (Option<String>, Option<String>)>,
    pub module_hold: module_hold::Hold,
    #[doc(hidden)] pub module_cursor: Option<String>,
    #[doc(hidden)] pub module_stamps: HashMap<String, (u64, u64)>,
    #[doc(hidden)] pub rings: ring::Rings,
    pub jump_ms: Option<u64>,
    pub staged_here: HashSet<String>,
    pub checkpoint_good: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub refresh_previous: bool,
    pub stats: RefreshStats,
    #[doc(hidden)] pub pending: Vec<Read>,
    pub stuck: HashMap<String, (String, &'static str)>,
    pub apply_state: semio_framework_replica_apply::partial::ApplyState,
    #[doc(hidden)] pub probes: HashMap<String, String>,
    pub prestaged: HashMap<String, (String, PathBuf, u64)>,
    #[doc(hidden)] pub damaged_seen: HashMap<String, (u64, f64, Option<&'static str>)>,
    #[doc(hidden)] pub pack_checks: HashMap<String, objectsum::PackCheck>,
    pub pack_slice_bytes: u64,
    #[doc(hidden)] pub pack_budget_left: u64,
    pub stop_checks: bool,
    pub check_progress: Option<(String, u64, u64)>,
    pub probed_bytes: u64,
    #[doc(hidden)] pub retire_checked: retire::Checked,
    #[doc(hidden)] pub compare: Option<compare::CompareState>,
    pub receive_only: bool,
    pub draining: bool,
    pub refolding: bool,
    pub refold_delay_ms: u64,
    #[doc(hidden)] pub refold_due: Option<(u64, String)>,
    pub proving: Option<proof::Pass>,
    pub proof_withhold: bool,
    pub manifest_finding: Option<String>,
    pub trusted_only: bool,
    pub unchecked: BTreeMap<String, &'static str>,
    pub journaled: bool,
    pub seed: Option<seed::Seed>,
    pub seeded: bool,
    pub jump_wanted: bool,
    pub jump_tried_ms: Option<u64>,
    pub(crate) twin_index: Option<(usize, u64, HashMap<String, String>)>,
    pub seed_retry_ms: Option<u64>,
    pub seed_next_ms: u64,
    pub manifest_explained: BTreeMap<String, u64>,
    #[doc(hidden)] pub judged: semio_framework_replica_manifest_proof::digest::Judged,
    pub(crate) stale_held: Option<BTreeMap<String, Event>>,
    pub strand: rejudge::Strand,
    pub(crate) held: held::Held,
    #[doc(hidden)] pub proof: std::cell::RefCell<Option<(u64, u64, (u64, String), String)>>,
    pub(crate) verdicts: std::cell::RefCell<(String, HashMap<String, bool>)>,
}

/// 📊️ What the replica read, folded, discarded and ranked since it opened: the work of the catch-up, counted so a test measures work and not time.
#[derive(Clone, Copy, Debug, Default)]
pub struct RefreshStats { pub rounds: u64, pub wasted_rounds: u64, pub wasted_events: u64, pub folded_events: u64, pub unsaved_events: u64, pub applied: u64, pub rank_passes: u64, pub absorb_probes: u64, pub absorb_examined: u64, pub absorb_settled: u64, pub repaired: u64, pub healed: u64 }

/// 🪪️ The origin a hlc (`ms-counter-origin`) was minted by.
#[doc(hidden)]
pub fn hlc_origin(hlc: &str) -> &str { hlc.splitn(3, '-').nth(2).unwrap_or("") }

/// 🕰️ How many seconds `later` was minted after `earlier` (both hlc; negative when it was minted before, 0 for an hlc that does not parse).
#[doc(hidden)]
pub fn hlc_age_seconds(earlier: &str, later: &str) -> i64 {
    match (hlc::parse_hlc(earlier), hlc::parse_hlc(later)) { (Ok(earlier), Ok(later)) => (later.ms as i64 - earlier.ms as i64) / 1000, _ => 0 }
}

/// 🔓️ The bounds of `Replica::held_lines`: contents kept per (origin, path) and paths kept before the memory of the own lines of held origins is cleared.
const HELD_LINE_DEPTH: usize = 16;
const HELD_LINES: usize = 100_000;
/// 🔑️ Whether a path is content-addressed store of the tool (`.git/`, `.cache/f/`): the same path holds the same object whatever bytes it is compressed to, so a differing put there is no stale base and the probation never judges it.
fn content_addressed(path: &str) -> bool { path.starts_with(".git/") || path.starts_with(".cache/f/") }


#[doc(hidden)]
pub fn never() -> bool { false }

use semio_framework_replica_journal::rounds::{read_all, round_limit, Read, Reader};

pub use proof::{proof_row, rows_proof, LEDGER_FILE, PROOF_MEMO, REFOLD_FILE, TABLE_FILE};

impl Replica {
    /// 🔭️ From now on `refresh` reads the store on a thread of its own and folds what that thread found, so a slow store never stalls the loop.
    pub fn read_in_background(&mut self) { self.reader = Some(Reader::start(self.settings.store.clone(), policy("readEvents") as usize)); }

    /// 🩹️ Orders the head back over the file at `path` in a later apply turn and records the order with the bytes it replaces (`.cache/f/pending-restores.json`), so that a restart between the hold and that turn never leaves the old content standing.
    pub fn restore_later(&mut self, path: &str) {
        self.echo_restores.insert(path.to_owned());
        self.queue.insert(path.to_owned());
        let rows: BTreeMap<&str, String> = self.echo_restores.iter().filter_map(|path| hash_file(&absolute(&self.settings.worktree, path)).ok().map(|hashed| (path.as_str(), hashed.sha256))).collect();
        let file = self.settings.worktree.join(".cache").join("f").join("pending-restores.json");
        let temporary = file.with_extension("json.tmp");
        if file.parent().is_some_and(|parent| fs::create_dir_all(parent).is_ok()) && fs::write(&temporary, json!({"version": 1, "rows": rows}).to_string()).is_ok() { let _ = fs::rename(&temporary, &file); }
    }

    /// 🩹️ Takes up the recorded restores whose file still holds the bytes that were held: a file edited or removed since is left alone.
    fn resume_recorded_restores(&mut self) {
        for (path, held) in &self.recorded_restores() {
            if hash_file(&absolute(&self.settings.worktree, path)).is_ok_and(|hashed| held == hashed.sha256.as_str()) {
                self.echo_restores.insert(path.clone());
                self.queue.insert(path.clone());
            }
        }
    }

    /// 🩹️ The recorded restores: path to the hash of the bytes that were held.
    fn recorded_restores(&self) -> serde_json::Map<String, Value> {
        let file = self.settings.worktree.join(".cache").join("f").join("pending-restores.json");
        fs::read(file).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()).and_then(|mut record| record["rows"].as_object_mut().map(std::mem::take)).unwrap_or_default()
    }
}

impl Replica {
    /// 🚪️ Opens a replica: clears the staging directory, folds the journal of every origin into the manifest (the cursors end behind the folded events), takes the clock from the own head and adopts every path whose file already equals its manifest entry.
    pub fn open(settings: Settings) -> Result<Self, Error> {
        let tmp = settings.worktree.join(".cache").join("f").join("tmp");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp)?;
        let text = fs::read_to_string(settings.worktree.join(".gitignore")).unwrap_or_default();
        let (now, started_ms) = (settings.now.clone(), (settings.now)());
        let mut replica = Self { files: BTreeMap::new(), manifest: HashMap::new(), cursors: BTreeMap::new(), clock: Clock { ms: 0, counter: 0 }, memos: BTreeMap::new(), lineage: lineage::Lineage::default(), shas_cache: Default::default(), stale_refused: 0, probation_breaches: Vec::new(), breach_events: HashMap::new(), follow_cursor: None, follow_plan: std::collections::VecDeque::new(), marker: None, unchecked: BTreeMap::new(), ignore: Ignore::compile(&text, false), churn: ChurnGate::new(move || now()), home: false, dropped: HashMap::new(), queue: BTreeSet::new(), bases: HashMap::new(), gate: gate::Gate::default(), generation: 0, paused: false, unpublished: Default::default(), capped: Vec::new(), latency: semio_framework_replica_tiers::Latency::new(), sampling: true, started_ms, durability: durable::Durability::new(settings.worktree.join(".cache").join("f")), torn: durable::TornLedger::default(), faults: faults::Faults::default(), reader: None, loose: stage::LooseDrainState::default(), echoes: HashMap::new(), echo_held: HashMap::new(), sets: Default::default(), group_sets: false, sets_read: std::cell::Cell::new(None), echo_restores: HashSet::new(), kept_edits: HashMap::new(), kept_marks: HashMap::new(), held_edits: HashSet::new(), publish_gates: HashMap::new(), held_lines: HashMap::new(), retirements: HashMap::new(), lag_checked: (0, false), ground: (0, 0, 0, 0), unsealed: false, lag_marked: false, head_compared: false, module_hold: module_hold::Hold::default(), module_cursor: None, module_stamps: HashMap::new(), rings: ring::Rings::default(), jump_ms: None, jump_tried_ms: None, staged_here: HashSet::new(), checkpoint_good: Default::default(), refresh_previous: false, stats: RefreshStats::default(), pending: Vec::new(), stuck: HashMap::new(), apply_state: Default::default(), retire_checked: HashMap::new(), probes: HashMap::new(), prestaged: HashMap::new(), damaged_seen: HashMap::new(), pack_checks: HashMap::new(), pack_slice_bytes: policy("packCheckBytes"), pack_budget_left: 0, stop_checks: false, check_progress: None, probed_bytes: 0, compare: None, receive_only: false, draining: false, refolding: false, refold_delay_ms: 0, refold_due: None, proving: None, proof_withhold: false, manifest_finding: None, trusted_only: false, journaled: false, seed: None, seeded: false, watching_ms: started_ms, unwatched_ms: 0, alive_ms: started_ms, jump_wanted: false, twin_index: None, seed_retry_ms: None, seed_next_ms: 0, manifest_explained: BTreeMap::new(), judged: Default::default(), stale_held: None, strand: Default::default(), held: Default::default(), proof: Default::default(), verdicts: Default::default(), settings };
        let restored = semio_framework_replica_engine_persist::load_state(&replica.settings.worktree).map_err(|text| Error::Io(io::Error::other(text)))?;
        let loaded = restored.is_some();
        let mut restores = BTreeSet::new();
        let recovered = restored.as_ref().is_some_and(|state| state.recovered.is_some());
        if let Some(state) = restored { (replica.files, replica.manifest, restores, replica.cursors, replica.clock, replica.memos, replica.generation) = (state.files, state.manifest, state.queue, state.cursors, state.clock, state.memos, state.generation); }
        replica.checkpoint_good.store(loaded && !recovered, std::sync::atomic::Ordering::SeqCst);
        replica.journaled = !loaded;
        if loaded { replica.judge_loaded_manifest()?; }
        if !loaded && replica.compacted_origin().is_some() { replica.start_seed("cold"); while replica.seed.is_some() { replica.seed_step(std::time::Duration::from_millis(500)); } }
        replica.refresh_previous = recovered;
        replica.load_ring();
        replica.unwatched_ms = replica.memos.get(ALIVE_MEMO).and_then(|bytes| String::from_utf8_lossy(bytes).parse().ok()).unwrap_or(0);
        replica.refresh()?;
        if let Some(head) = semio_framework_replica_journal::read::read_head(&replica.settings.store, &replica.settings.origin)? {
            replica.clock = hlc::merge(replica.clock, &head.hlc, wall(&replica.settings).saturating_add(policy("futureMilliseconds")))?;
        }
        if !loaded { replica.adopt_worktree(); }
        replica.resume_restores(restores);
        replica.requeue();
        replica.resume_recorded_restores();
        if recovered { replica.save_state(&|| false)?; }
        Ok(replica)
    }

    /// 🚧️ Why the path cannot be applied now (`no-room`, `copying`, `pack-incomplete`, `blob-missing`, ...), when it is listed as unappliable for its current entry.
    pub fn stuck_reason(&self, path: &str) -> Option<&'static str> { self.stuck.get(path).map(|row| row.1) }

    /// 🔖️ Names the step that runs now to the host (`marker`): the steps that read the store or the disk without a bound of their own, so a hang is told by its step.
    #[doc(hidden)]
    pub fn at(&self, step: &'static str) { if let Some(marker) = &self.marker { marker(step); } }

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
    #[doc(hidden)]
    pub fn publisher_held(&mut self, origin: &str) -> bool {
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
                Err(error) if error.kind() == io::ErrorKind::NotFound => (PublishObservation::Missing, None),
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
    #[doc(hidden)]
    pub fn read_retirement(&self, origin: &str) -> Option<(String, bool, Option<u64>)> {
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


    /// 🧮️ Whether the applied register lags behind the fleet head it folded (twin of `registerLagV1`, `register_lag_verdict`), read at most every `REGISTER_LAG_CHECK_MILLISECONDS`.
    #[doc(hidden)]
    pub fn register_lag(&mut self) -> bool {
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
    #[doc(hidden)]
    pub fn unappliable(&self, path: &str) -> bool {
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
    #[doc(hidden)]
    pub fn own_retired(&mut self) -> bool {
        let own = self.settings.origin.clone();
        let found = self.read_retirement(&own);
        let retired = found.as_ref().is_some_and(|(_, retired, _)| *retired);
        self.retirements.insert(own, (wall(&self.settings), found));
        retired
    }


    #[doc(hidden)]
    pub fn compare_marker(&self) -> Option<String> { fs::read_to_string(absolute(&self.settings.worktree, REBASELINE_FILE)).ok() }

    /// ✏️ A receive-only restart the operator or a guard orders (`by` names the caller, neither `lift` nor `join`) converges to the store: only a file written at or after the marker is an edit, whatever the row stamp or the ring says; a lift keeps the edits of a retired origin (the row-stamp rule) and a join its own work.
    #[doc(hidden)]
    pub fn edited_after_rebaseline(&self, path: &str, target: &Path) -> bool { self.edited_after_marker(self.compare_marker().as_deref(), path, target) }

    /// ✏️ The same verdict against the text of the marker as it was read before a lift removed the file, so a publish that lifts the marker still judges every path of its run against it.
    #[doc(hidden)]
    pub fn edited_after_marker(&self, marker_text: Option<&str>, path: &str, target: &Path) -> bool {
        let Ok(meta) = fs::symlink_metadata(target) else { return false };
        if !meta.is_file() { return false; }
        let mtime = mtime_of(&meta);
        let value = marker_text.and_then(|text| serde_json::from_str::<Value>(text).ok());
        let marker = value.as_ref().and_then(|value| value["atMs"].as_u64());
        let ordered = value.as_ref().is_some_and(|value| matches!(value["by"].as_str(), Some(by) if by != "lift" && by != "join"));
        let applied = if ordered { None } else { self.files.get(path).map(|known| (known.entry.hlc.as_str(), known.mtime_ms)) };
        let head = self.manifest.get(path).map(|entry| entry.hlc.as_str());
        rebaseline_edit_verdict(marker, mtime, applied, head, true) == "kept" || hash_file(target).is_ok_and(|hashed| rebaseline_edit_verdict(marker, mtime, applied, head, self.event_knows(&hashed.sha256)) == "kept")
    }

    #[doc(hidden)]
    pub fn compare_load(&mut self) {
        match self.compare_marker() { Some(marker) => compare::load(&self.settings, &self.files, &mut self.compare, marker), None => self.compare = None }
    }


    /// 🔬️ Whether the content compare of the receive-only restart has looked at every row (`compare_step`); without a marker there is none to wait for.
    pub fn compare_done(&mut self) -> bool { self.compare_load(); self.compare.as_ref().is_none_or(|state| state.done) }

    /// 🔬️ How many rows the compare has looked at and how many it has to look at.
    pub fn compare_progress(&mut self) -> (u64, u64) { self.compare_load(); self.compare.as_ref().map_or((0, 0), |state| (state.checked, state.total)) }

    /// 🔬️ Whether the content compare looked at every row of the register and only the sweep of local-only files waits (for the queue to drain and every origin to be read): its row counter stands still from then on, so the progress of the turn is the drain of the queue.
    pub fn compare_rows_done(&mut self) -> bool { self.compare_load(); self.compare.as_ref().is_some_and(|state| state.rows) }

    /// 🧱️ Whether the manifest holds the fleet head of every path it can know: no refold, seed, journal-gap jump or journal-gap finding is running. The content compare looks at a row only then, because a row whose manifest entry is missing or older than its head is skipped as one the queue still has to apply, and such a row that becomes the head by the end of the refold would never be looked at again (the compare ended, the marker lifted and the stale bytes stayed: g1-m18 2026-12-16).
    pub fn manifest_settled(&self) -> bool { !self.refolding && self.seed.is_none() && !self.jump_wanted && !self.faults.has_kind("journal-gap") }




    /// 🧮️ Whether the register is complete against the fleet head folded: no marker of a receive-only restart and no lag. The condition a lift of the retirement waits for and the `sync` of the attestation.
    pub fn sync_complete(&mut self) -> bool { !self.refolding && self.seed.is_none() && !self.jump_wanted && !self.faults.has_kind("journal-gap") && self.proving.is_none() && self.manifest_finding.is_none() && !self.rebaseline_active() && !self.register_lag() && self.unappliable_report().0 == 0 && !(self.receive_only && self.kept_rows() > 0) }

    fn kept_rows(&self) -> usize { self.files.iter().filter(|(path, known)| known.mtime_ms == 0.0 && known.seen_ms.is_none() && matches!(known.entry.operation, Operation::Put { .. }) && !path.starts_with(".git/") && !path.starts_with(".cache/f/")).count() }

    /// 🧭️ Writes the rebaseline marker with what asked for it (twin of `markRebaselineV1`): from now on the replica runs receive-only until it caught up and compared every head with the tree.
    pub fn mark_rebaseline(&self, why: Value) {
        let marker = absolute(&self.settings.worktree, REBASELINE_FILE);
        let temp = marker.with_extension("json.tmp");
        let mut value = serde_json::json!({"version": 1, "sequence": 0, "atMs": wall(&self.settings)});
        if let (Some(target), Some(extra)) = (value.as_object_mut(), why.as_object()) { for (key, item) in extra { target.insert(key.clone(), item.clone()); } }
        if marker.parent().is_some_and(|parent| fs::create_dir_all(parent).is_ok()) && fs::write(&temp, value.to_string()).is_ok() { let _ = fs::rename(&temp, &marker); }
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

    #[doc(hidden)]
    pub fn audit_held(&self, row: Value) {
        let directory = self.settings.worktree.join(".cache").join("f");
        if fs::create_dir_all(&directory).is_ok() { if let Ok(mut handle) = fs::OpenOptions::new().append(true).create(true).open(directory.join("held-stale.jsonl")) { use std::io::Write; let _ = writeln!(handle, "{row}"); } }
    }

    /// 🔓️ Splits the events of an origin the publish gate holds into the puts that are released (not a stale tree, on the head or on an own line of the origin that contains the head, `held_stays_held`) and the number that stay held (stale puts, deletes, links, Git objects), audited in `.cache/f/held-stale.jsonl` (twin of `partitionHeldV1`).
    fn partition_held(&mut self, origin: &str, events: Vec<Event>) -> (Vec<Event>, usize) {
        let (mut release, mut held) = (Vec::new(), 0usize);
        let (now, mut running): (u64, HashMap<String, String>) = (wall(&self.settings), HashMap::new());
        for event in events {
            let plain = matches!(event.operation, Operation::Put { .. }) && !event.path.starts_with(".git/") && !event.path.starts_with(".cache/f/");
            let head = match running.get(&event.path) { Some(released) if plain => Some(released.clone()), _ => match self.manifest.get(&event.path) { Some(Entry { operation: Operation::Put { sha256, .. }, .. }) if plain => Some(sha256.clone()), _ => None } };
            let ring = match head.as_deref() { Some(head) => self.rings.of(&event.path, head).ring.clone(), None => Vec::new() };
            let sha = match &event.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None };
            let key = (origin.to_owned(), event.path.clone());
            let chain = match (&event.base, &head, self.held_lines.get(&key)) { (Some(base), Some(head), Some(line)) => line.contains(base) && line.contains(head), _ => false };
            if let Some(sha) = &sha {
                if self.held_lines.len() >= HELD_LINES { self.held_lines.clear(); }
                let line = self.held_lines.entry(key).or_default();
                line.push(sha.clone());
                if line.len() > HELD_LINE_DEPTH { line.remove(0); }
            }
            if plain && !held_stays_held(&ring, head.as_deref(), sha.as_deref().unwrap_or(""), event.base.as_deref(), chain) {
                if let (Some(head), Some(sha)) = (&head, &sha) { if head != sha { self.rings.of(&event.path, head); self.rings.of(&event.path, sha); } }
                if let Some(sha) = sha { running.insert(event.path.clone(), sha); }
                release.push(event);
                continue;
            }
            held += 1;
            self.judged.keep(&event.path, &event.hlc, !matches!(event.operation, Operation::Delete));
            if !event.path.starts_with(".git/") { self.audit_held(json!({"version": 1, "wallMs": now, "origin": origin, "hlc": event.hlc, "path": event.path, "operation": match event.operation { Operation::Put { .. } => "put", Operation::Delete => "delete", Operation::Link { .. } => "link" }, "sha256": sha, "base": event.base, "head": head, "reason": "publish-held"})); }
        }
        (release, held)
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
        let file = store_paths(&self.settings.store).origins.join(origin).join("segments").join(segment_name);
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



    /// 🧬️ Whether an event of any origin in the store carries these bytes as a put, per state of the folded events: bytes no event carries are not older content of anyone (a staged blob of a dead daemon, a genuine edit made while down).
    pub fn event_knows(&self, sha256: &str) -> bool {
        let key = self.stats.folded_events;
        let mut cache = self.shas_cache.borrow_mut();
        if cache.as_ref().is_none_or(|(held, _)| *held != key) {
            drop(cache.take());
            *cache = Some((key, history::stored_shas(&self.settings.store)));
        }
        cache.as_ref().is_some_and(|(_, shas)| shas.contains(sha256))
    }

    /// 🧱️ The state memo `kept` (the format the TypeScript replica writes): per kept local file its stamp and the base this replica had applied before (`null` when it had applied none), so that the base survives a restart and a checkpoint.
    pub fn kept_marks_memo(&self) -> Vec<u8> {
        let mut rows: Vec<_> = self.kept_marks.iter().collect();
        rows.sort();
        serde_json::to_vec(&json!({"version": 1, "rows": rows.iter().map(|(path, (mtime, base))| json!([path, mtime, base])).collect::<Vec<_>>()})).unwrap_or_default()
    }

    /// 🗃️ Loads the recent-hash ring and the snapshot jump time from the replica state memos (the format the TypeScript replica writes).
    fn load_ring(&mut self) {
        self.rings.load(self.memos.get(RING_MEMO));
        self.kept_marks = self.memos.get(KEPT_MEMO).and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok()).and_then(|value| value["rows"].as_array().map(|rows| rows.iter().filter_map(|row| Some((row[0].as_str()?.to_owned(), (row[1].as_f64()? as u64, row[2].as_str().map(str::to_owned))))).collect())).unwrap_or_default();
        self.jump_ms = self.memos.get(JUMP_MEMO).and_then(|bytes| String::from_utf8_lossy(bytes).trim().parse::<u64>().ok());
    }

    /// 🗃️ Holds the incoming puts that republish an older content of their path on an older base (`ring_holds`) for at most `holdReleaseSeconds` after their own hlc (a put the fleet accepted long ago is no news: a refold must never bring a replica back to the head a stale-writer verdict of its ring kept, g1-m06 2026-12-19): not applied, audited in `.cache/f/held-stale.jsonl` and named by a `stale-put-held` finding; nothing is dropped.
    fn hold_stale_puts(&mut self, origin: &str, events: Vec<Event>) -> Vec<Event> {
        let mut kept = Vec::with_capacity(events.len());
        let (now, release) = (wall(&self.settings), semio_framework_replica_tiers::drift_audit_bound("holdReleaseSeconds"));
        for event in events {
            let Operation::Put { sha256, .. } = &event.operation else { kept.push(event); continue };
            if event.path.starts_with(".git/") || event.path.starts_with(".cache/f/") { kept.push(event); continue }
            if let Some(Entry { hlc: deleted_at, operation: Operation::Delete }) = self.manifest.get(&event.path) {
                if *deleted_at < event.hlc && lineage::stale_over_delete(&self.lineage, &event.path, sha256, event.base.as_deref(), hlc_origin(deleted_at) == hlc_origin(&event.hlc), matches!(event.kind, Some(Kind::Reassert))) { self.note_held(origin, &event, "delete", None); } else { kept.push(event); }
                continue;
            }
            let (head, head_hlc) = match self.manifest.get(&event.path) { Some(Entry { hlc, operation: Operation::Put { sha256: head, .. } }) if *hlc < event.hlc => (head.clone(), hlc.clone()), _ => { kept.push(event); continue } };
            if matches!(event.kind, Some(Kind::Reassert)) && &head != sha256 { continue; }
            let age = hlc::parse_hlc(&event.hlc).map_or(0, |parsed| now.saturating_sub(parsed.ms) / 1000);
            if stale_hold_release_verdict(age, false, release) == "release" { kept.push(event); continue; }
            let state = self.rings.of(&event.path, &head).clone();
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
        self.remember_hold(event);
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
                if hlc < event.hlc && head != *sha256 { self.rings.of(&event.path, &head); } else { continue }
            }
            self.rings.of(&event.path, sha256);
            running.insert(event.path.clone(), (event.hlc.clone(), sha256.clone()));
        }
    }

    #[doc(hidden)]
    pub fn fold(&mut self, origin: &str, events: Vec<Event>) -> Result<usize, Error> {
        let events = if origin == self.settings.origin { events } else { self.refuse_retired_puts(origin, events) };
        let events = if origin == self.settings.origin { events } else { self.gate.quarantine_incoming(&self.settings, origin, events)? };
        for (path, hlc) in self.gate.take_quarantined() { self.judged.keep(&path, &hlc, false); }
        self.admit(origin, events)
    }

    /// 🧮️ The ordinary fold behind the verdicts of the retired origins and the delete bursts (a receive-only replica judges the same as every other one: g1-m04 2026-12-18 put the stale tree of an old checkout blind and the receive-only workers applied it while the rest held it; only a rebaseline, whose contract is to take the journal head, skips the hold): the stale puts are held, the clock merges, the lineage admits, the ring learns and the newest hlc of each path wins into the manifest and the queue. A re-judged entry enters here, so it becomes the head the way every other entry does.
    pub(crate) fn admit(&mut self, origin: &str, events: Vec<Event>) -> Result<usize, Error> {
        let events = if origin == self.settings.origin || self.rebaseline_active() { events } else { self.hold_stale_puts(origin, events) };
        self.fold_admitted(events, false)
    }

    /// 🩹️ Makes the entries the head although the verdicts against stale puts would hold or refuse them: used only by the re-judge for a head whose blob nobody holds any more, where the stale verdicts (which protect a head that can still be applied) can only keep the path unappliable for ever. The entries are newer than that head and their blobs exist.
    #[doc(hidden)]
    pub fn adopt(&mut self, events: Vec<Event>) -> Result<usize, Error> { self.fold_admitted(events, true) }

    fn fold_admitted(&mut self, events: Vec<Event>, adopting: bool) -> Result<usize, Error> {
        self.rings.keep(&mut self.memos, wall(&self.settings));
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

    /// 🧮️ Computes the apply queue again from the register against the fleet head folded. A pending restore stays queued: it has the head as its register row while the file still holds other bytes.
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
        queue.extend(std::mem::take(&mut self.queue).into_iter().filter(|path| self.echo_restores.contains(path) && self.manifest.get(path).is_some_and(|entry| !settled(path, &entry.hlc))));
        self.queue = queue;
    }

    #[doc(hidden)]
    pub fn reload_ignore(&mut self) {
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


    /// 🪪️ Refuses to run as an origin whose `home.json` records the key of another machine.
    pub fn check_home(&self) -> Result<(), Error> {
        let (Some(key), Ok(text)) = (&self.settings.key, fs::read_to_string(store_paths(&self.settings.store).origins.join(&self.settings.origin).join("home.json"))) else { return Ok(()) };
        match serde_json::from_str::<Value>(&text).ok().and_then(|home| home["key"].as_str().map(str::to_owned)) { Some(held) if held != *key => Err(Error::OriginTaken(self.settings.origin.clone())), _ => Ok(()) }
    }






    /// 🧭️ Whether the boot stage ordered a receive-only restart of this replica: the marker `REBASELINE_FILE` exists until a full publish lifted it (twin of `rebaselineActiveV1`).
    pub fn rebaseline_active(&self) -> bool { absolute(&self.settings.worktree, REBASELINE_FILE).exists() }

    /// 🧭️ Whether the replica applied everything the mesh published: after a refresh nothing waits in the apply queue and no origin (the held ones aside) lags behind its head (twin of `rebaselineCaughtUpV1`).
    #[doc(hidden)]
    pub fn rebaseline_caught_up(&mut self) -> bool {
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






    /// 🌱️ Whether the path is new to this replica (`new_path_put_verdict` for a held sender): the manifest and the local register know no head and no tombstone of it.
    pub fn new_path(&self, path: &str) -> bool {
        let operations = [self.manifest.get(path).map(|entry| &entry.operation), self.files.get(path).map(|known| &known.entry.operation)];
        let head = operations.iter().flatten().any(|operation| !matches!(operation, Operation::Delete));
        let tombstone = operations.iter().flatten().any(|operation| matches!(operation, Operation::Delete));
        new_path_put_verdict(true, head, tombstone).admit
    }


    /// 🔁️ Declares that this replica was stalled and resumes now: files stamped between its last turn and this moment were not watched.
    pub fn mark_resumed(&mut self) { (self.unwatched_ms, self.watching_ms) = (self.alive_ms, wall(&self.settings)); }

    /// 🪃️ A path that was queued when the state was saved while its register row is the verified head waits for a restore: its file may hold other bytes. A recorded restore is left to `resume_recorded_restores`, which knows the held bytes.
    fn resume_restores(&mut self, queued: BTreeSet<String>) {
        let recorded = self.recorded_restores();
        for path in queued.into_iter().filter(|path| !recorded.contains_key(path)) {
            if self.files.get(&path).is_some_and(|known| !known.unverified && self.manifest.get(&path).is_some_and(|entry| entry.hlc == known.entry.hlc)) { self.echo_restores.insert(path.clone()); self.queue.insert(path); }
        }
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

