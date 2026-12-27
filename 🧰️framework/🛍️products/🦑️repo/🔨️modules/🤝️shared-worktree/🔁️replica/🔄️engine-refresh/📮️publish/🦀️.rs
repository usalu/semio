//! 📮️ The publish turn of a replica: the local files of the given paths become put, link and delete events of the own journal, held back by the gates of the tiers (echo revert, stale base, probation, rebaseline marker) and the churn gate.
//! @see ../⚙️engine/🧬️schema/🔣️.json

use semio_framework_replica_apply::{durable, merge::{merge_text, Outcome as Merged, Reason}};
use semio_framework_replica_boundary::{case::fold_path, hash::{hash_file, Hashed}, policy::{link_refusal, shared}};
use semio_framework_replica_engine::{hlc_age_seconds, hlc_origin, never, Replica, Report};
use semio_framework_replica_engine_base::{Error, Known, absolute, executable_of, mtime_of, policy, wall};
use semio_framework_replica_engine_compare as compare;
use semio_framework_replica_engine_follow as follow;
use semio_framework_replica_engine_gate as gate;
use semio_framework_replica_engine_history as history;
use semio_framework_replica_engine_modules as modules;
use semio_framework_replica_engine_retire as retire;
use semio_framework_replica_journal::{blob::blob_path, faults, hlc, lineage, append::append_events_marked, blob::{StoreOptions, store_blob}, event::{Entry, Event, Kind, Operation}, store::{ensure_directory, store_paths}};
use semio_framework_replica_packgate::{objectsum, loose::loose_object_id};
use semio_framework_replica_conflicts as conflicts;
use semio_framework_replica_git::{committed::{committed_blobs, committed_paths}, runner::Process};
pub use semio_framework_replica_git::committed::{Committed, Touched};
use semio_framework_replica_tiers::{EchoVerdict, OWN_RECORD_FRESH_MILLISECONDS, ancestry_policy, blind_put_policy, applied_run_continuous, kept_burst, kept_burst_policy, kept_reapply, put_base_verdict, kept_reapply_mode, kept_clash_older_policy, kept_clash_verdict, blind_put_verdict, content_first_seen, git_blob_id, replay_verdict, deleted_path_put_verdict, file_before_apply, kept_edit_verdict, publish_base_verdict, REBASELINE_FILE, RESYNCED_FILE, echo_revert_verdict, echo_revert_window_seconds, jump_leftover, lift_resync_verdict, rebaseline_verdict, ring_holds, stale_base_floor_milliseconds, stale_base_is_stale, stale_base_slack_seconds, stale_writer_grace_seconds, stale_writer_holds, unproven_revert_is_stale, content_order};
use semio_framework_watch_policy::Admit;
use serde_json::{Value, json};
use std::{fs, io, collections::{HashMap, HashSet}, path::Path};
use crate::unpublished::UnpublishedSteps;
use std::time::{Duration, Instant};

/// 🔁️ One batch of paths that is published in slices. Invariant: the burst guard judged the whole batch before its first file, and a path is published only while its file (modification time and length) and its manifest head are the ones it was judged with, else it waits for the next round; deletions run only in the slice that ends the batch, so the delete breaker judges all of them at once. The journal and history reads are kept for the round, which is exact for every path whose head did not move.
pub struct Round { left: Vec<String>, burst: HashMap<String, Option<(String, String)>>, stamps: HashMap<String, Stamp>, cache: Cache }

impl Round {
    /// 📋️ The paths no slice has looked at yet.
    pub fn left(&self) -> &[String] { &self.left }
}

/// 🔖️ What a path was judged with: the modification time and length of its file and the hlc of its manifest head.
#[derive(PartialEq, Eq)]
pub(crate) struct Stamp { file: Option<(u64, u64)>, head: Option<String> }

#[derive(Default)]
struct Cache { stored: Option<HashSet<String>>, history: Option<HashSet<String>>, path_history: Option<history::PathHistory>, touched_paths: Option<Asked> }

/// 🗺️ What git was asked about and what it answered.
pub type Asked = (HashSet<String>, Result<Touched, Committed>);

fn stamp_of(replica: &Replica, path: &str, meta: Option<&fs::Metadata>) -> Stamp { Stamp { file: meta.filter(|meta| !meta.is_dir()).map(|meta| (mtime_of(meta) as u64, meta.len())), head: replica.manifest.get(path).map(|entry| entry.hlc.clone()) } }

/// 🙋️ The answer of git for `path`, kept for the round. A path the kept question did not name (admitted later than the batch, as after a lost register row) is asked again together with the batch, so an answer never says "untouched" about a path git was not asked about.
pub fn asked_history<'a>(kept: &'a mut Option<Asked>, path: &str, batch: &[String], ask: impl FnOnce(&[String]) -> Result<Touched, Committed>) -> &'a Result<Touched, Committed> {
    if kept.as_ref().is_some_and(|(asked, _)| !asked.contains(path)) { *kept = None; }
    &kept.get_or_insert_with(|| {
        let mut names = batch.to_vec();
        if !names.iter().any(|name| name == path) { names.push(path.to_owned()); }
        let answer = ask(&names);
        (names.into_iter().collect(), answer)
    }).1
}

/// 🪜️ Whether local content is the newer work of this origin: the head of the path is our own put and no journal ever held this content for it. Such content is never stale, whatever its modification time or recorded base says (a put is minted when its blob reached the store, which may be long after the file was written); it becomes the next put on the head. Content that is an earlier version stays subject to every stale rule.
fn own_successor(replica: &Replica, index: &mut Option<history::PathHistory>, path: &str, sha256: &str) -> bool {
    if path.starts_with(".git/") || path.starts_with(".cache/f/") { return false; }
    let Some(Entry { hlc, operation: Operation::Put { sha256: head, .. } }) = replica.manifest.get(path) else { return false };
    hlc_origin(hlc) == replica.settings.origin && head != sha256 && history::journal_readable(&replica.settings.store) && !replica.lineage.knows(path, sha256) && !history::path_contents(&replica.settings.store, index, path).any(|(_, held)| held == Some(sha256))
}

/// 🧷️ Keeps the burst verdicts in `.cache/f/publish-burst.json` before anything is published: a restart in the middle of a round leaves fewer files than the guard needs, so a held file stays held while its file and head are unchanged.
fn keep_burst(replica: &Replica, burst: &mut HashMap<String, Option<(String, String)>>) -> io::Result<()> {
    let file = replica.settings.worktree.join(".cache").join("f").join("publish-burst.json");
    let current = |path: &str| stamp_of(replica, path, fs::symlink_metadata(absolute(&replica.settings.worktree, path)).ok().as_ref());
    let held: Vec<Value> = fs::read(&file).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
    for row in &held {
        let Some(path) = row["path"].as_str() else { continue };
        let stamp = current(path);
        if stamp.file != row["mtime"].as_u64().zip(row["bytes"].as_u64()) || stamp.head.as_deref() != row["head"].as_str() { continue; }
        burst.entry(path.to_owned()).or_insert_with(|| row["plain"][0].as_str().zip(row["plain"][1].as_str()).map(|(hlc, sha)| (hlc.to_owned(), sha.to_owned())));
    }
    if burst.is_empty() { if !held.is_empty() { fs::remove_file(&file)?; } return Ok(()); }
    let rows: Vec<Value> = burst.iter().map(|(path, plain)| { let stamp = current(path); json!({"path": path, "mtime": stamp.file.map(|file| file.0), "bytes": stamp.file.map(|file| file.1), "head": stamp.head, "plain": plain.as_ref().map(|(hlc, sha)| [hlc, sha])}) }).collect();
    let temporary = file.with_extension(format!("json.{}.tmp", std::process::id()));
    fs::create_dir_all(replica.settings.worktree.join(".cache").join("f"))?;
    fs::write(&temporary, serde_json::to_vec(&rows)?)?;
    fs::rename(&temporary, &file)
}

/// 🫙️ Whether the store is there and holds no journal of any origin yet.
fn never_written(store: &Path) -> bool { fs::read_dir(store).is_ok() && fs::symlink_metadata(store.join("v1").join("origins")).is_err_and(|error| error.kind() == io::ErrorKind::NotFound) }

/// 🧱️ The newest journal put of a path when it is another origin's and holds other content than `sha256`: the head a put without a base would overwrite.
fn foreign_head(newest: Option<history::BlindHead>, sha256: &str, origin: &str) -> Option<history::BlindHead> { newest.filter(|head| head.sha256 != sha256 && hlc_origin(&head.hlc) != origin) }

pub trait Publish {
    /// 🔭️ Publishes the whole shared tree: every file and link of the worktree and every path this replica holds as live.
    fn publish_all(&mut self) -> Result<Report, Error>;
    /// 📤️ Publishes the given paths: a changed file or link becomes a put or link event, a vanished one a delete event; an unchanged one is skipped, a file whose bytes did not change but whose stamp did is only touched.
    fn publish_paths(&mut self, paths: &[String]) -> Result<Report, Error>;
    /// ⚖️ Judges the whole batch for a round that `publish_slice` publishes.
    fn judge_round(&mut self, paths: Vec<String>) -> Result<Round, Error>;
    /// ⏱️ Publishes the paths of a round in order until `slice` passed (at least one file per call; `None` for no bound), appends their events and leaves the rest in `round.left()`.
    fn publish_slice(&mut self, round: &mut Round, slice: Option<Duration>) -> Result<Report, Error>;
    /// 🌱️ What a retired origin still publishes (twin of `publishNewPathsV1`; `held_edits` collects the paths it leaves unpublished because their file differs from what it applied, for the daemon to report once per walk): the first put of every given path this replica knows no head or tombstone of, nothing else (no modification, no delete, no reasserted path). A first put cannot overwrite anything and so cannot be stale, while the tree of a retired origin may be older than the fleet in every path it has a head of; the receivers admit exactly these puts (`retired_put_verdict`, reason `new-path`).
    fn publish_new_paths(&mut self, paths: &[String]) -> Result<Report, Error>;
}

impl Publish for Replica {
    fn publish_all(&mut self) -> Result<Report, Error> {
        if self.publish_blocked() { return Ok(Report::default()); }
        let paths = self.walk_paths(&|| false);
        self.lift_resync();
        let rebasing = self.rebaseline_active();
        let report = self.publish_paths(&paths)?;
        if rebasing && report.retry.iter().all(|path| self.unappliable(path)) && self.open_queue() == 0 && self.compare_done() && self.rebaseline_active() { self.rebaseline_lift(); }
        Ok(report)
    }
    fn publish_paths(&mut self, paths: &[String]) -> Result<Report, Error> {
        let mut round = self.judge_round(paths.to_vec())?;
        self.publish_slice(&mut round, None)
    }
    fn judge_round(&mut self, paths: Vec<String>) -> Result<Round, Error> {
        let mut cache = Cache::default();
        let mut burst = burst_members(self, &paths, &mut cache.path_history);
        keep_burst(self, &mut burst)?;
        let stamps = paths.iter().map(|path| (path.clone(), stamp_of(self, path, fs::symlink_metadata(absolute(&self.settings.worktree, path)).ok().as_ref()))).collect();
        Ok(Round { left: paths, burst, stamps, cache })
    }
    fn publish_slice(&mut self, round: &mut Round, slice: Option<Duration>) -> Result<Report, Error> {
        let paths = std::mem::take(&mut round.left);
        let report = match self.publish_pass(&paths, round, slice) { Ok(report) => report, Err(error) => { round.left = paths; return Err(error); } };
        round.left.clone_from(&report.left);
        let waiting: HashSet<&str> = report.left.iter().map(String::as_str).collect();
        let seen: Vec<String> = paths.into_iter().filter(|path| !waiting.contains(path.as_str())).collect();
        self.watch_unpublished(&seen, &report);
        Ok(report)
    }
    fn publish_new_paths(&mut self, paths: &[String]) -> Result<Report, Error> {
        let fresh: Vec<String> = paths.iter().filter(|path| self.new_path(path)).cloned().collect();
        let held: Vec<String> = paths.iter().filter(|path| !self.new_path(path) && !path.starts_with(".cache/f/") && fs::symlink_metadata(self.settings.worktree.join(path.as_str())).is_ok_and(|meta| meta.is_file() && !self.unchanged(path, &meta))).cloned().collect();
        self.held_edits.extend(held);
        self.publish_paths(&fresh)
    }
}

pub(crate) trait PublishSteps {
    fn publish_pass(&mut self, paths: &[String], round: &mut Round, slice: Option<Duration>) -> Result<Report, Error>;
    /// 📣️ Publishes the intents the quarantine queued in `.cache/f/reassert-queue.jsonl` on its own, so a restarted or upgraded daemon does not wait for a write to the file: the paths of the rows go through one publish pass.
    fn publish_reasserted(&mut self) -> Result<(), Error>;
    /// 🪞️ The echo-revert verdict on one local write (schema `EchoRevertPolicy`): a write of the content the last apply of the path replaced is held inside the window and answered with a restore of the applied content once the window expired; every other write is published.
    fn echo_verdict(&mut self, path: &str, sha256: &str, write_ms: u64, now_ms: u64) -> EchoVerdict;
    fn ensure_home(&mut self) -> Result<(), Error>;
    /// 🗑️ Adds the delete of every file of a retired pack that is gone from the disk but still a put in the register (a restart between the removal and the round leaves such files out of `files`): a replaced pack leaves the fleet with all its files.
    fn expand_retired_packs(&mut self, deletions: &mut Vec<String>);
    /// 🧳️ Whether publishers may mark events with a change set now: every live other origin advertises protocol 4 (twin of `fleetReadsSetsV1`). The answer is kept for 30 seconds; a grouping replica advertises protocol 4 itself.
    fn fleet_reads_sets(&self) -> bool;
    fn joining_marker(marker_text: Option<&str>) -> bool;
    /// 🔁️ The resync after a lift (twin of `liftResyncV1`): when the own retirement record is lifted (with probation or by `retire --undo`) and not resynced for yet (`lift_resync_verdict`), the rebaseline marker is written with the hlc of the record before anything is published, so the first publish after a lift is the receive-only pass. A record in force is never served from memory, a lifted one or none for `OWN_RECORD_FRESH_MILLISECONDS`.
    fn lift_resync(&mut self);
    /// 🛟️ Starts a rebaseline the replica would start by itself (register lag, lifted retirement): at once when no local file holds content that no journal has, else only after `.cache/f/rebaseline-confirm.json` confirmed at least that many files; until then it raises `rebaseline-at-risk`, writes nothing and publishes nothing.
    fn start_own_rebaseline(&mut self, why: Value) -> bool;
    /// 📝️ Whether the file at `path` holds shared content that no journal has.
    fn holds_unpublished(&self, path: &str) -> bool;
    /// 📖️ Whether the journals of the fleet can be asked: the store lists them, or it was never written and this replica has seen nothing of it.
    fn history_readable(&self) -> bool;
    /// 🚷️ Whether the retirement record of this origin, as `lift_resync` read it last, is in force.
    fn retired_on_record(&self) -> bool;
    /// 🧱️ Appends the events gathered so far and takes them and the rows of the pass into the register, so that an interrupted pass loses nothing that was uploaded before.
    fn commit_published(&mut self, events: &mut Vec<Event>, removed: Vec<Event>, updates: &mut Vec<(String, Known)>, report: &mut Report, waiting: &[String], bulk: bool) -> Result<(), Error>;
    /// 🧳️ The record of the set this replica is publishing in more than one batch, with `events` added: `None` while there is nothing to keep open. `planned` keeps the paths still to be looked at.
    fn open_set_record(&self, events: &[Event], waiting: &[String], held: &[String]) -> Option<Value>;
    /// 💾️ Writes the record where every peer reads it (`origins/<origin>/open-set.json`).
    fn write_open_set(&self, record: &Value) -> io::Result<()>;
    fn manifest_queued(&self, path: &str) -> bool;
    fn mint(&mut self) -> Result<String, Error>;
    /// 🧓️ Raises the `stale-base-write` finding of one held write and logs it as one line of `.cache/f/lost/stale-writes.jsonl` (path, the loser digest with this origin, the head digest with the origin of its hlc), the record the stale-write blocker reporter folds per path; a failing append never fails the publish.
    /// @see ../📣️stale-report/🧬️schema/🔣️.json `StaleWrite`
    fn note_stale_write(&mut self, path: &str, loser: &str, head_sha: &str, head_hlc: &str, reason: String, wall_ms: u64);
    /// 📚️ Whether bytes were in the store before this machine stored them: `store_blob` creates the blob of new work, so a blob lookup after it always says yes. The blobs this replica created itself stay new work until it restarts.
    fn held_by_others(&self, sha256: &str) -> bool;
    /// 📝️ Records that this machine created the blob of `sha256`, so that a later lookup does not take it for content of others.
    fn note_staged(&mut self, sha256: &str, created: bool);
    /// 🧭️ Whether the marker was written by a join (`by` is `join`): a machine that joins with its own work keeps its local-only files and shares them, every other order replaces them (`sweep_step`).
    fn rebaseline_joining(&self) -> bool;
    /// 🧭️ Ends the receive-only restart (twin of `rebaselineLiftV1`): a marker written for a lift records its hlc as resynced first, so the resync runs once per lift and survives a restart.
    fn rebaseline_lift(&mut self);
    /// 🟰️ Whether a regular file still looks like the entry this replica recorded for it: same size, same modification time, not racy and the same executable bit; such a file is skipped before any rule is asked about its path.
    fn unchanged(&self, path: &str, meta: &fs::Metadata) -> bool;
}

/// 📣️ The ledger home of this replica: the local state directory, the store, the origin and the clock.
fn ledger_home(replica: &Replica) -> conflicts::Home { conflicts::Home { directory: replica.settings.worktree.join(".cache").join("f"), store: replica.settings.store.clone(), origin: replica.settings.origin.clone(), now: replica.settings.now.clone() } }

/// 📣️ Reports a refused ledger write visibly in English and German (nothing is replaced, the path is retried).
fn ledger_refused(replica: &mut Replica, path: &str, error: &conflicts::Error, wall_ms: u64) {
    let reason = format!("{path}: {} / {path}: {}", error.message(semio_framework_replica_journal::Language::En), error.message(semio_framework_replica_journal::Language::De));
    if !replica.faults.open().any(|fault| fault.kind == "stale-base-write" && fault.path.as_deref() == Some(path) && fault.reason == reason) {
        replica.faults.note(faults::Fault { kind: "stale-base-write", origin: replica.settings.origin.clone(), path: Some(path.to_owned()), segment: None, byte: None, event: None, reason, since_ms: wall_ms, last_ms: wall_ms, count: 0 }, wall_ms);
    }
}

/// 📣️ Records that the head of another origin loses against the local edit that is published on top of it: the head bytes come from the store blob (a head whose blob is not in the store leaves nothing to record), the winner is the new event of this replica.
/// @see ../../📣️conflicts/🦀️.rs
fn record_on_top(replica: &Replica, path: &str, head_hlc: &str, head_sha: &str, hlc: &str, sha256: &str, base: Option<&str>) -> Result<(), conflicts::Error> {
    let head_bytes = match replica.manifest.get(path).map(|entry| &entry.operation) { Some(Operation::Put { bytes, .. }) => *bytes, _ => 0 };
    let file = blob_path(&replica.settings.store, head_sha).map_err(|error| conflicts::Error::Store(error.to_string()))?;
    if !file.is_file() { return Ok(()); }
    let head_origin = hlc_origin(head_hlc);
    conflicts::record_conflict(&ledger_home(replica), &conflicts::Input { path, loser_origin: &head_origin, loser_sha256: head_sha, loser_bytes: head_bytes, winner_origin: &replica.settings.origin, winner_hlc: hlc, winner_operation: conflicts::WinnerOperation::Put, winner_sha256: Some(sha256), base_sha256: base, reason: conflicts::Reason::Clash, losing: conflicts::Losing::File(&file) }).map(|_| ())
}

/// 📣️ Records the local file that the head of another origin is about to replace without a clash verdict (an earlier version of the head that no write after the last sync proves): the bytes are a verified blob in the store and the record is in the ledger before anything is replaced.
/// @see ../../📣️conflicts/🦀️.rs
fn record_replaced_local(replica: &Replica, path: &str, target: &Path, sha256: &str, bytes: u64, head_hlc: &str, head_sha: &str, base: Option<&str>) -> Result<(), conflicts::Error> {
    let head_origin = hlc_origin(head_hlc);
    conflicts::record_conflict(&ledger_home(replica), &conflicts::Input { path, loser_origin: &replica.settings.origin, loser_sha256: sha256, loser_bytes: bytes, winner_origin: &head_origin, winner_hlc: head_hlc, winner_operation: conflicts::WinnerOperation::Put, winner_sha256: Some(head_sha), base_sha256: base, reason: conflicts::Reason::StaleFile, losing: conflicts::Losing::File(target) }).map(|_| ())
}

/// 🧱️ The outcome of `keep_then_replace`.
pub enum Held { Replaced, Changed, KeptFailed }

/// 🧱️ Holds a local file that was saved before the head of another origin began and that this replica never applied (`kept_edit_verdict`): its bytes are copied to `lost/` and the copy is verified against the hash of the decision, only then the head replaces the file (the path is queued like a stale write). A file that changed again after the decision (stamp or size) is not replaced (`Changed`), a copy that cannot be kept replaces nothing (`KeptFailed`). The conflict is reported in English and German with the path, both versions and where the bytes are.
/// @see ../../🎣️tiers/🧬️schema/🔣️.json `KeptEditCase`
pub fn keep_then_replace(replica: &mut Replica, path: &str, sha256: &str, head_hlc: &str, head_sha: &str, decided: (u64, u64), wall_ms: u64, kind: &str) -> Held {
    let target = absolute(&replica.settings.worktree, path);
    let stat = |file: &Path| fs::symlink_metadata(file).ok().filter(|meta| meta.is_file()).map(|meta| (mtime_of(&meta) as u64, meta.len()));
    if stat(&target) != Some(decided) { return Held::Changed; }
    let copy = follow::lost_copy(&replica.settings.worktree, head_hlc, path);
    let kept = follow::keep_lost(replica, path, &target, head_hlc).is_ok() && hash_file(&copy).is_ok_and(|hashed| hashed.sha256 == sha256);
    if !kept { return Held::KeptFailed; }
    if stat(&target) != Some(decided) { return Held::Changed; }
    let reason_kind = match kind { "clash" => conflicts::Reason::Clash, "replay" | "burst" => conflicts::Reason::ReplayedHistory, _ => conflicts::Reason::StaleFile };
    let home = ledger_home(replica);
    let head_origin = hlc_origin(head_hlc);
    let input = conflicts::Input { path, loser_origin: &replica.settings.origin, loser_sha256: sha256, loser_bytes: decided.1, winner_origin: &head_origin, winner_hlc: head_hlc, winner_operation: conflicts::WinnerOperation::Put, winner_sha256: Some(head_sha), base_sha256: None, reason: reason_kind, losing: conflicts::Losing::File(&target) };
    if let Err(error) = conflicts::record_conflict(&home, &input) { ledger_refused(replica, path, &error, wall_ms); return Held::KeptFailed; }
    let (mine, theirs, where_) = (&sha256[..12.min(sha256.len())], &head_sha[..12.min(head_sha.len())], copy.display());
    let reason = if kind == "clash" || kind == "burst" { String::new() } else if kind == "replay" { format!("{path}: {mine} replays a version of the committed history over the head {theirs} of another origin; it is not published, the bytes are kept under {where_} and the head replaces the file (conflict) / {path}: {mine} spielt einen Stand der festgeschriebenen Geschichte über den Stand {theirs} eines anderen Ursprungs ein; er wird nicht veröffentlicht, die Bytes liegen unter {where_} und der Stand ersetzt die Datei (Konflikt)") } else { format!("{path}: {mine} was saved before the head {theirs} of another origin began and is no edit on it; it is not published, the bytes are kept under {where_} and the head replaces the file (conflict) / {path}: {mine} wurde gespeichert, bevor der Stand {theirs} eines anderen Ursprungs begann, und ist keine Änderung darauf; sie wird nicht veröffentlicht, die Bytes liegen unter {where_} und der Stand ersetzt die Datei (Konflikt)") };
    if !reason.is_empty() { replica.note_stale_write(path, sha256, head_sha, head_hlc, reason, wall_ms); }
    replica.restore_later(path);
    Held::Replaced
}

/// 🌪️ The files of one publish pass that are held as part of a burst (schema `KeptBurstCase`): every write after the apply that brings known older content, judged by the modification times of the files: kept edits over a newer head (the value is `None`) and plain edits over an applied head (the value is the head `(hlc, sha256)` the file is set back to).
/// @see ../../🎣️tiers/🧬️schema/🔣️.json `KeptBurstCase`
fn burst_members(replica: &mut Replica, paths: &[String], index: &mut Option<history::PathHistory>) -> HashMap<String, Option<(String, String)>> {
    let (files, window) = kept_burst_policy();
    let mode = kept_reapply_mode();
    let mut candidates: Vec<(String, u64, bool, Option<(String, String)>, bool)> = Vec::new();
    for path in paths {
        replica.at("publish-burst");
        if path.starts_with(".git/") || path.starts_with(".cache/f/") { continue; }
        let target = absolute(&replica.settings.worktree, path);
        let Some(meta) = fs::symlink_metadata(&target).ok().filter(|meta| meta.is_file()) else { continue };
        let mtime = mtime_of(&meta) as u64;
        let Some(Entry { hlc: head_hlc, operation: Operation::Put { sha256: head_sha, .. } }) = replica.manifest.get(path).cloned() else { continue };
        let Some(known) = replica.files.get(path.as_str()).cloned() else { continue };
        let Operation::Put { sha256: row_sha, .. } = &known.entry.operation else { continue };
        let kept = known.unverified;
        let (base, plain) = if kept {
            if known.entry.hlc != head_hlc || hlc_origin(&head_hlc) == replica.settings.origin { continue; }
            let Some(base) = replica.kept_marks.get(path.as_str()).filter(|(mark, _)| *mark == mtime).and_then(|(_, base)| base.clone()) else { continue };
            (base, None)
        } else {
            if *row_sha != head_sha || known.entry.hlc != head_hlc { continue; }
            (head_sha.clone(), Some((head_hlc.clone(), head_sha.clone())))
        };
        let Some(local) = hash_file(&target).ok().map(|hashed| hashed.sha256) else { continue };
        if local == base || local == head_sha { continue; }
        if content_standing_of(replica, path, &local, &base, &head_sha) == "behind" {
            let (journal, _) = history::path_journal(&replica.settings.store, index, path);
            let rows: Vec<(String, Option<String>)> = journal.into_iter().map(|event| (event.0, event.1)).collect();
            candidates.push((path.clone(), mtime, kept_reapply(&rows, &replica.settings.origin, &local, &mode), plain, hlc_origin(&head_hlc) == replica.settings.origin));
        }
    }
    let flags = kept_burst(&candidates.iter().map(|row| row.1).collect::<Vec<_>>(), &candidates.iter().map(|row| row.2).collect::<Vec<_>>(), &candidates.iter().map(|row| row.4).collect::<Vec<_>>(), files, window);
    candidates.into_iter().zip(flags).filter(|(_, held)| *held).map(|(row, _)| (row.0, row.3)).collect()
}

/// 📐️ Where the content of a kept file stands against the applied digest: the lineage of the path and the ring of replaced contents before the head decide (`follow::content_standing`).
fn content_standing_of(replica: &mut Replica, path: &str, local: &str, base: &str, head_sha: &str) -> &'static str {
    let ring = replica.rings.of(path, head_sha).ring.clone();
    let known = ring[..ring.iter().position(|item| item == head_sha).unwrap_or(ring.len())].iter().any(|item| item == local);
    follow::content_standing(replica, path, local, Some(base), known)
}

impl PublishSteps for Replica {
    fn publish_pass(&mut self, paths: &[String], round: &mut Round, slice: Option<Duration>) -> Result<Report, Error> {
        let started = Instant::now();
        self.pack_budget_left = self.pack_slice_bytes;
        self.check_progress = None;
        if self.publish_blocked() { return Ok(Report::default()); }
        self.lift_resync();
        if !self.rebaseline_active() && self.register_lag() {
            if self.lag_marked || !self.start_own_rebaseline(serde_json::json!({"by": "guard", "reason": "register-lag"})) { return Ok(Report { retry: paths.to_vec(), ..Report::default() }); }
            self.lag_marked = true;
        }
        if self.faults.has_kind("rebaseline-at-risk") && !self.rebaseline_active() && !self.retired_on_record() { return Ok(Report { retry: paths.to_vec(), ..Report::default() }); }
        self.register_lag();
        let ground = self.publish_ground();
        if ground != "ok" && !(ground == "register" && self.rebaseline_active()) { return Ok(Report { retry: paths.to_vec(), ..Report::default() }); }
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
        modules::warm(&self.settings, &self.files, &mut self.module_hold, &mut self.module_cursor, &mut self.module_stamps);
        let mut report = Report { scanned: paths.len() as u64, ..Report::default() };
        self.paused = false;
        let (mut events, mut updates, mut deletions): (Vec<Event>, Vec<(String, Known)>, Vec<String>) = (vec![], vec![], vec![]);
        let wall_ms = wall(&self.settings) as f64;
        let mut folded: Option<HashMap<String, String>> = None;
        let Cache { mut stored, mut history, mut path_history, mut touched_paths } = std::mem::take(&mut round.cache);
        let (mut handled, mut cut) = (0usize, false);
        let mut appended = Instant::now();
        let mut replay_asked = 0usize;
        let burst = &round.burst;
        let mut burst_noted = false;
        let mut replay_held = 0usize;
        let mut replay_started: Option<u64> = None;
        let reasserts = history::take_reassertions(&self.settings.worktree, paths);
        let mut ordered: Vec<&String> = paths.iter().collect();
        ordered.sort();
        ordered.dedup();
        ordered.retain(|path| !semio_framework_replica_git::index_realm(path));
        let mut metas: Vec<Option<fs::Metadata>> = Vec::with_capacity(ordered.len());
        for path in &ordered {
            metas.push(match fs::symlink_metadata(absolute(&self.settings.worktree, path)) { Ok(meta) => Some(meta), Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => None, Err(error) => return Err(error.into()) });
        }
        let admitted: Vec<bool> = { let rules = self.rules(); ordered.iter().zip(&metas).map(|(path, meta)| meta.as_ref().is_some_and(|meta| !meta.is_dir() && (!self.unchanged(path, meta) || reasserts.contains_key(path.as_str()))) && shared(path, false, &rules)).collect() };
        for path in &ordered { self.unchecked.remove(path.as_str()); }
        let unheaded: Vec<String> = ordered.iter().zip(&admitted).filter(|(path, admitted)| **admitted && !path.starts_with(".git/") && !path.starts_with(".cache/f/") && !self.manifest.contains_key(path.as_str())).map(|(path, _)| (*path).clone()).collect();
        let pending: Vec<(usize, String)> = ordered.iter().zip(&admitted).enumerate().filter(|(_, (_, admitted))| **admitted).map(|(at, (path, _))| (at, (*path).clone())).collect();
        let bulk = pending.len() > semio_framework_replica_tiers::SET_MAX_MEMBERS;
        for (index, path) in ordered.into_iter().enumerate() {
            self.at("publish-file");
            let gone = metas[index].is_none();
            if admitted[index] || gone {
                cut = cut || (handled > 0 && slice.is_some_and(|slice| started.elapsed() >= slice));
                if cut { report.left.push(path.clone()); continue; }
                if round.stamps.get(path.as_str()) != Some(&stamp_of(self, path, metas[index].as_ref())) { report.retry.push(path.clone()); continue; }
                handled += usize::from(admitted[index]);
            }
            let target = absolute(&self.settings.worktree, path);
            let meta = metas[index].take();
            let current = self.files.get(path).cloned();
            let reasserted = reasserts.get(path.as_str()).cloned();
            let Some(meta) = meta else {
                if !shared(path, false, &self.rules()) { self.files.remove(path); continue; }
                if rebasing && matches!(self.manifest.get(path).map(|entry| &entry.operation), Some(Operation::Put { .. })) && !path.starts_with(".git/") && !path.starts_with(".cache/f/") { self.files.remove(path); self.queue.insert(path.clone()); continue; }
                if current.as_ref().is_some_and(|known| !matches!(known.entry.operation, Operation::Delete)) && !self.manifest_queued(path) {
                    if matches!(self.manifest.get(path).map(|entry| &entry.operation), Some(Operation::Put { .. } | Operation::Link { .. })) || stored.get_or_insert_with(|| history::stored_put_paths(&self.settings.store)).contains(path) { deletions.push(path.clone()); } else { self.files.remove(path); }
                }
                continue;
            };
            if meta.is_dir() || !admitted[index] { continue; }
            if loose_object_id(path).is_some() && self.loose_held(path) { report.touched += 1; continue; }
            if self.manifest_queued(path) && (current.is_some() || !(path.starts_with(".git/") || path.starts_with(".cache/f/")) || self.manifest.get(path).is_some_and(|entry| matches!(entry.operation, Operation::Delete) || follow::holds_published_bytes(&target, &self.settings.store, &self.lineage, path))) { if !path.starts_with(".git/") && !path.starts_with(".cache/f/") { self.unchecked.insert(path.clone(), "head"); } report.retry.push(path.clone()); continue; }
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
                        if known.mtime_ms == mtime_ms && !known.racy() && reasserted.is_none() { continue; }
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
                            let stop = self.stop_checks;
                            match objectsum::pack_turn(&mut self.pack_checks, path, &target, meta.len(), mtime_ms, &mut self.pack_budget_left, &|| stop, &mut self.probed_bytes) {
                                Ok(Some(true)) => {}
                                Ok(Some(false)) => found = Some("pack-content-mismatch"),
                                Ok(None) => { self.check_progress = self.pack_checks.get(path).map(|check| (path.clone(), check.offset, check.length)); report.retry.push(path.clone()); continue; }
                                Err(_) => { report.retry.push(path.clone()); continue; }
                            }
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
            if modules::blocks(&self.settings, &mut self.module_hold, path, meta.len()) { report.retry.push(path.clone()); continue; }
            let mut stamp_override = false;
            let recorded = match current.as_ref().map(|known| &known.entry.operation) { Some(Operation::Put { sha256, bytes, executable }) => Some((sha256.clone(), *bytes, *executable)), _ => None };
            let modeless = self.settings.modeless;
            let checked = self.pack_checks.get(path).and_then(|check| check.sealed_sha256(meta.len(), mtime_ms));
            let content = || match &checked { Some(sha256) => Ok(Hashed { sha256: sha256.clone(), bytes: meta.len(), stable: true }), None => hash_file(&target) };
            let decide = |sha: &str| if modeless { recorded.as_ref().is_some_and(|row| row.2) } else { executable || recorded.as_ref().is_some_and(|row| row.2 && row.0 != sha) };
            let (sha256, bytes, exec, touch, by_others) = if let Some((known_sha, known_bytes, _)) = recorded.as_ref().filter(|row| row.1 == meta.len()) {
                let hashed = content()?;
                if !hashed.stable { report.retry.push(path.clone()); continue; }
                if hashed.sha256 != *known_sha && durable::verdict(Some((known_sha, *known_bytes)), &hashed.sha256, hashed.bytes, durable::zero_file(&target)?) == durable::Verdict::Restore {
                    if follow::restore_torn(self, path, known_sha, *known_bytes, recorded.as_ref().is_some_and(|row| row.2))? { report.restored += 1; } else { report.retry.push(path.clone()); }
                    continue;
                }
                let exec = decide(&hashed.sha256);
                if hashed.sha256 == *known_sha && recorded.as_ref().is_some_and(|row| row.2 == exec) && reasserted.as_ref().is_none_or(|row| row.0 != hashed.sha256) { (hashed.sha256, *known_bytes, exec, true, false) }
                else {
                    let by_others = self.held_by_others(&hashed.sha256) && history.get_or_insert_with(|| history::indexed_shas(&self.settings.store, &mut path_history)).contains(&hashed.sha256);
                    (hashed.sha256, hashed.bytes, exec, false, by_others)
                }
            } else {
                let hashed = content()?;
                if !hashed.stable { report.retry.push(path.clone()); continue; }
                let exec = decide(&hashed.sha256);
                let by_others = self.held_by_others(&hashed.sha256) && history.get_or_insert_with(|| history::indexed_shas(&self.settings.store, &mut path_history)).contains(&hashed.sha256);
                (hashed.sha256, hashed.bytes, exec, false, by_others)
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
                    if head != sha256 && ((by_others && history::path_contents(&self.settings.store, &mut path_history, path).any(|(_, held)| held == Some(sha256.as_str()))) || ring_holds(&self.rings.of(path, &head).ring.clone(), &head, &sha256, None)) { report.retry.push(path.clone()); continue; }
                }
            }
            if by_others && !path.starts_with(".git/") && !path.starts_with(".cache/f/") {
                if let Some(Entry { hlc: head_hlc, operation: Operation::Put { sha256: head, .. } }) = self.manifest.get(path) {
                    if *head != sha256 && content_order(history::path_contents(&self.settings.store, &mut path_history, path), head_hlc, &sha256) == "newer" {
                        self.unchecked.insert(path.clone(), "unread");
                        report.retry.push(path.clone());
                        continue;
                    }
                }
            }
            if restoring && !path.starts_with(".git/") && !path.starts_with(".cache/f/") {
                let (kind, same) = match self.manifest.get(path).map(|entry| &entry.operation) { Some(Operation::Put { sha256: head, .. }) => ("put", *head == sha256), Some(Operation::Delete) => ("delete", false), _ => ("none", false) };
                if rebaseline_verdict(true, true, kind, same) == "restore" && !(kind == "none" && Self::joining_marker(marker_text.as_deref())) && (!self.edited_after_marker(marker_text.as_deref(), path, &target) || self.rings.remembers(path, &sha256)) && !own_successor(self, &mut path_history, path, &sha256) {
                    let head = self.manifest.get(path).cloned().unwrap_or_else(|| Entry { hlc: self.mint().unwrap_or_default(), operation: Operation::Delete });
                    if follow::keep_lost(self, path, &target, &head.hlc).is_err() { report.retry.push(path.clone()); continue; }
                    let reason = format!("rebaseline: content {} differs from the mesh head", &sha256[..12.min(sha256.len())]);
                    self.note_stale_write(path, &sha256, &match &head.operation { Operation::Put { sha256: held, .. } => held.clone(), _ => String::new() }, &head.hlc, reason, wall_ms as u64);
                    if kind == "put" {
                        updates.push((path.clone(), Known { entry: head, mtime_ms: current.as_ref().map_or(mtime_ms, |known| known.mtime_ms), seen_ms: current.as_ref().and_then(|known| known.seen_ms).or(Some(wall_ms)), unverified: false }));
                        self.restore_later(path);
                    } else { let _ = fs::remove_file(&target); }
                    report.stale.push((path.clone(), sha256.clone()));
                    continue;
                }
            }
            let origin = self.settings.origin.clone();
            let revert = reasserted.as_ref().is_some_and(|row| row.0 == sha256) || current.as_ref().is_some_and(|known| matches!(&known.entry.operation, Operation::Put { sha256: held, .. } if *held != sha256)) && self.gate.revert_covers(&self.settings, &origin, wall_ms as u64, path);
            if !revert && self.echo_restores.contains(path) && self.queue.contains(path) && history::path_contents(&self.settings.store, &mut path_history, path).any(|(_, held)| held == Some(sha256.as_str())) { report.retry.push(path.clone()); continue; }
            let echo = if revert { EchoVerdict::Publish } else { self.echo_verdict(path, &sha256, mtime_ms as u64, wall_ms as u64) };
            if echo != EchoVerdict::Publish {
                if let (EchoVerdict::Hold, Some(record)) = (echo, self.echoes.get(path)) { report.echo.push((path.clone(), record.replaced.clone(), record.applied.clone())); }
                report.retry.push(path.clone());
                continue;
            }
            if let Some(Some((head_hlc, head_sha))) = burst.get(path.as_str()).cloned() {
                if !burst_noted {
                    burst_noted = true;
                    let (files, window) = (burst.len(), kept_burst_policy().1);
                    let mut names: Vec<&String> = burst.keys().collect();
                    names.sort();
                    let shown = names.iter().take(3).map(|name| name.as_str()).collect::<Vec<_>>().join(", ");
                    let reason = format!("{files} files ({shown}) were put back to known older content within {window} s after the apply (a checkout or restore): they are not published, the bytes of each are kept under lost/ with one ledger record per file and the head replaces them (conflict) / {files} Dateien ({shown}) wurden innerhalb von {window} s nach dem Anwenden auf bekannten älteren Inhalt zurückgesetzt (ein Checkout oder eine Wiederherstellung): sie werden nicht veröffentlicht, die Bytes jeder Datei liegen unter lost/ mit einem Ledger-Eintrag je Datei und der Stand ersetzt sie (Konflikt)");
                    self.note_stale_write(path, &sha256, &head_sha, &head_hlc, reason, wall_ms as u64);
                }
                match keep_then_replace(self, path, &sha256, &head_hlc, &head_sha, (mtime_ms as u64, bytes), wall_ms as u64, "burst") {
                    Held::Replaced => {
                        if let Some(entry) = self.manifest.get(path).cloned() { updates.push((path.clone(), Known { entry, mtime_ms, seen_ms: Some(wall_ms), unverified: false })); }
                        report.stale.push((path.clone(), sha256.clone()));
                    }
                    Held::Changed | Held::KeptFailed => report.retry.push(path.clone()),
                }
                continue;
            }
            if !revert && !path.starts_with(".git/") && !path.starts_with(".cache/f/") {
                let head = match self.manifest.get(path) { Some(entry) if matches!(entry.operation, Operation::Put { .. }) => Some(entry.clone()), _ => None };
                let head_sha = head.as_ref().and_then(|entry| match &entry.operation { Operation::Put { sha256: held, .. } => Some(held.as_str()), _ => None });
                let register = current.as_ref().map(|known| (known.mtime_ms as u64, known.seen_ms.map(|seen| seen as u64)));
                let applied_digest = self.kept_marks.get(path.as_str()).is_some_and(|(mark, base)| *mark == mtime_ms as u64 && base.is_some()) || current.as_ref().is_some_and(|known| !known.unverified && matches!(&known.entry.operation, Operation::Put { sha256: applied, .. } if *applied != sha256) && applied_run_continuous(known.seen_ms.map(|seen| seen as u64), self.watching_ms, self.jump_ms));
                let unproven = head.is_some() && unproven_revert_is_stale(head_sha, &sha256, by_others, register, mtime_ms as u64, (self.unwatched_ms..self.watching_ms).contains(&(mtime_ms as u64))) && content_order(history::path_contents(&self.settings.store, &mut path_history, path), head.as_ref().map_or("", |entry| entry.hlc.as_str()), &sha256) == "earlier";
                if applied_digest && unproven && !self.kept_marks.get(path.as_str()).is_some_and(|(mark, _)| *mark == mtime_ms as u64) { stamp_override = true; }
                if let Some(head) = head.as_ref().filter(|_| !applied_digest && unproven) {
                    if let Err(error) = record_replaced_local(self, path, &target, &sha256, bytes, &head.hlc, head_sha.unwrap_or_default(), None) { ledger_refused(self, path, &error, wall_ms as u64); report.retry.push(path.clone()); continue; }
                    let _ = follow::keep_lost(self, path, &target, &head.hlc);
                    let reason = format!("{} content {} (origin {}) is an earlier version of head {} (origin {}) that no write after the last sync proves, the head stays", path, &sha256[..12.min(sha256.len())], self.settings.origin, &head_sha.unwrap_or_default()[..12.min(head_sha.unwrap_or_default().len())], hlc_origin(&head.hlc));
                    self.note_stale_write(path, &sha256, head_sha.unwrap_or_default(), &head.hlc, reason, wall_ms as u64);
                    updates.push((path.clone(), Known { entry: head.clone(), mtime_ms: current.as_ref().map_or(mtime_ms, |known| known.mtime_ms), seen_ms: current.as_ref().and_then(|known| known.seen_ms).or(Some(wall_ms)), unverified: false }));
                    self.restore_later(path);
                    report.stale.push((path.clone(), sha256.clone()));
                    continue;
                }
            }
            if let Some(known) = current.as_ref().filter(|_| !revert) {
                if let Operation::Put { sha256: held, .. } = &known.entry.operation {
                    let published_before = || by_others;
                    let continuous = applied_run_continuous(known.seen_ms.map(|seen| seen as u64), self.watching_ms, self.jump_ms);
                    let stale_by_stamp = *held != sha256 && self.kept_edits.get(path.as_str()) != Some(&(mtime_ms as u64)) && !self.kept_marks.get(path.as_str()).is_some_and(|(mark, _)| *mark == mtime_ms as u64) && {
                            let own = hlc::parse_hlc(&known.entry.hlc).ok().map(|parsed| parsed.ms);
                            let moment = own.map(|own| if stale_base_is_stale(Some(own), mtime_ms as u64, stale_base_slack_seconds(), stale_base_floor_milliseconds()) {
                                let (journal, _) = history::path_journal(&self.settings.store, &mut path_history, path);
                                let rows: Vec<(String, Option<String>)> = journal.into_iter().map(|event| (event.0, event.1)).collect();
                                content_first_seen(&rows, held).and_then(|start| hlc::parse_hlc(&start).ok()).map_or(own, |start| own.min(start.ms))
                            } else { own });
                            stale_base_is_stale(moment, mtime_ms as u64, stale_base_slack_seconds(), stale_base_floor_milliseconds())
                    };
                    if *held != sha256 && ((jump_leftover(self.jump_ms, mtime_ms as u64) && published_before()) || self.echoes.get(path).is_some_and(|record| record.applied == sha256) || (!continuous && stale_by_stamp)) && !own_successor(self, &mut path_history, path, &sha256) {
                        if let Err(error) = record_replaced_local(self, path, &target, &sha256, bytes, &known.entry.hlc, held, None) { ledger_refused(self, path, &error, wall_ms as u64); report.retry.push(path.clone()); continue; }
                        let _ = follow::keep_lost(self, path, &target, &known.entry.hlc);
                        let reason = format!("content {} predates its base {}", &sha256[..12.min(sha256.len())], &held[..12.min(held.len())]);
                        self.note_stale_write(path, &sha256, held, &known.entry.hlc, reason, wall_ms as u64);
                        updates.push((path.clone(), Known { entry: known.entry.clone(), mtime_ms: current.as_ref().map_or(mtime_ms, |known| known.mtime_ms), seen_ms: current.as_ref().and_then(|known| known.seen_ms).or(Some(wall_ms)), unverified: false }));
                        self.restore_later(path);
                        report.stale.push((path.clone(), sha256.clone()));
                        continue;
                    }
                    if continuous && stale_by_stamp { stamp_override = true; }
                }
            }
            if exec && !executable && !self.settings.modeless { restore_executable(&target); }
            if let Some(Known { entry: Entry { operation: Operation::Put { sha256: held, .. }, .. }, .. }) = current.as_ref() {
                if *held != sha256 && !path.starts_with(".git/") && !path.starts_with(".cache/f/") { let held = held.clone(); self.rings.of(path, &held); self.rings.of(path, &sha256); }
            }
            if !path.starts_with(".git/") && !path.starts_with(".cache/f/") && follow::holds::conflicted(&self.settings.worktree, path) { continue; }
            let hlc = self.mint()?;
            let unverified = current.as_ref().is_some_and(|known| known.unverified);
            let base = recorded.filter(|_| !unverified).map(|row| row.0);
            let mut base = reasserted.as_ref().filter(|row| row.0 == sha256).map(|row| row.1.clone()).or(base);
            let mut on_top = false;
            let shared_path = !path.starts_with(".git/") && !path.starts_with(".cache/f/");
            let intended = reasserted.as_ref().is_some_and(|row| row.0 == sha256);
            let manifest_head = self.manifest.get(path).filter(|_| !intended).filter(|entry| matches!(&entry.operation, Operation::Put { sha256: held, executable: mode, .. } if *held == sha256 && (self.settings.modeless || *mode == exec))).cloned();
            let (blind, journal_head, journal_older) = if shared_path && by_others && manifest_head.is_none() {
                let (journal, head) = history::path_journal(&self.settings.store, &mut path_history, path);
                let newest = journal.iter().map(|event| event.0.clone()).max().unwrap_or_default();
                let older: Vec<String> = journal.iter().filter(|event| event.0 < newest).filter_map(|event| event.1.clone()).collect();
                (blind_put_verdict(&journal, &sha256, base.as_deref(), if self.settings.modeless { None } else { Some(exec) }), head, older)
            } else { ("publish", None, Vec::new()) };
            if shared_path && (manifest_head.is_some() || blind == "adopt") {
                let adopted = manifest_head.clone().or_else(|| journal_head.map(|head| Entry { hlc: head.hlc, operation: Operation::Put { sha256: sha256.clone(), bytes: head.bytes, executable: head.executable } }));
                if let Some(entry) = adopted {
                    updates.push((path.clone(), Known { entry, mtime_ms, seen_ms: Some(wall_ms), unverified: false }));
                    self.queue.remove(path);
                    report.touched += 1;
                    continue;
                }
            }
            let grave = self.manifest.get(path).filter(|entry| matches!(entry.operation, Operation::Delete) && hlc_origin(&entry.hlc) != self.settings.origin).cloned();
            if let Some(grave) = grave.filter(|_| base.is_none() && !revert && !intended && shared_path) {
                let journal = history::journal_readable(&self.settings.store);
                let git = if !journal { "error" } else if history::path_contents(&self.settings.store, &mut path_history, path).any(|(_, held)| held == Some(sha256.as_str())) { "known" } else if fs::symlink_metadata(self.settings.worktree.join(".git")).is_err() { "no-git" } else {
                    let limit = std::time::Duration::from_millis(blind_put_policy("replayTimeoutMilliseconds"));
                    let complete = matches!(asked_history(&mut touched_paths, path, &unheaded, |names| committed_paths(&Process, &self.settings.worktree, &ancestry_policy().refs, names, limit, &|| false)), Ok(answer) if answer.complete);
                    let blob = fs::read(&target).ok().map(|content| git_blob_id(&content));
                    match (committed_blobs(&Process, &self.settings.worktree, &[path.clone()], &ancestry_policy().refs, limit, &|| false).remove(path.as_str()).unwrap_or(Committed::Error), blob) { (Committed::NoGit, _) => "no-git", (Committed::Blobs(set), Some(id)) if set.contains(&id) => "known", (Committed::Blobs(_), Some(_)) if complete => "unknown", _ => "error" }
                };
                match deleted_path_put_verdict(git) {
                    "stale" => {
                        if follow::keep_lost(self, path, &target, &grave.hlc).is_err() || fs::remove_file(&target).is_err() { report.retry.push(path.clone()); continue; }
                        let reason = format!("{path}: an earlier version of a deleted file came back without a base (a stale checkout): the delete is applied, the bytes are kept under lost/ / {path}: eine frühere Fassung einer gelöschten Datei kam ohne Basis zurück (ein veralteter Stand): die Löschung wird angewendet, die Bytes liegen unter lost/");
                        self.note_stale_write(path, &sha256, "", &grave.hlc, reason, wall_ms as u64);
                        updates.push((path.clone(), Known { entry: grave, mtime_ms: 0.0, seen_ms: Some(wall_ms), unverified: true }));
                        report.stale.push((path.clone(), sha256.clone()));
                        continue;
                    }
                    "hold" => { self.unchecked.insert(path.clone(), "history"); report.retry.push(path.clone()); continue; }
                    _ => {}
                }
            }
            if base.is_none() && !revert && !intended && shared_path && manifest_head.is_none() {
                let candidate = match self.manifest.get(path) {
                    Some(entry) => match &entry.operation { Operation::Put { sha256: held, .. } if *held != sha256 && hlc_origin(&entry.hlc) != self.settings.origin && !self.kept_marks.get(path.as_str()).is_some_and(|(mark, base)| *mark == mtime_ms as u64 && base.is_some()) => Some(Some(entry.clone())), _ => None },
                    None => Some(None),
                };
                let candidate = match candidate {
                    _ if fs::symlink_metadata(self.settings.worktree.join(".git")).is_err() => None,
                    Some(None) => {
                        let touched = asked_history(&mut touched_paths, path, &unheaded, |names| committed_paths(&Process, &self.settings.worktree, &ancestry_policy().refs, names, std::time::Duration::from_millis(blind_put_policy("replayTimeoutMilliseconds")), &|| false));
                        match touched {
                            Err(Committed::NoGit) => None,
                            Ok(answer) if answer.complete => answer.paths.contains(path.as_str()).then_some(None),
                            answer => {
                                let untouched = matches!(answer, Ok(answer) if !answer.paths.contains(path.as_str()));
                                let readable = self.history_readable();
                                let (journal, newest) = history::path_journal(&self.settings.store, &mut path_history, path);
                                let own = journal.iter().max_by(|left, right| left.0.cmp(&right.0)).is_some_and(|event| hlc_origin(&event.0) == self.settings.origin);
                                if readable && foreign_head(newest, &sha256, &self.settings.origin).is_some() { Some(None) }
                                else if readable && (own || journal.is_empty() && untouched) { None }
                                else {
                                    self.unchecked.insert(path.clone(), if readable { "history" } else { "journal" });
                                    report.retry.push(path.clone());
                                    continue;
                                }
                            }
                        }
                    }
                    other => other,
                };
                if let Some(mut head_entry) = candidate {
                    let started = *replay_started.get_or_insert_with(|| wall(&self.settings));
                    let spent = wall(&self.settings).saturating_sub(started);
                    if replay_asked >= blind_put_policy("replayMaximumPaths") as usize || spent >= blind_put_policy("replayTimeoutMilliseconds") {
                        replay_held += 1;
                        self.unchecked.insert(path.clone(), "limit");
                        report.retry.push(path.clone());
                        continue;
                    }
                    replay_asked += 1;
                    let blob = fs::read(&target).ok().map(|content| git_blob_id(&content));
                    let remaining = std::time::Duration::from_millis(blind_put_policy("replayTimeoutMilliseconds").saturating_sub(spent));
                    let answer = committed_blobs(&Process, &self.settings.worktree, &[path.clone()], &ancestry_policy().refs, remaining, &|| false).remove(path.as_str()).unwrap_or(Committed::Error);
                    let git = match (&answer, &blob) { (Committed::NoGit, _) => "no-git", (Committed::Error, _) | (_, None) => "error", (Committed::Blobs(set), Some(id)) => if set.contains(id) { "known" } else { "unknown" } };
                    let mut head_state = if head_entry.is_some() { "foreign" } else { "other" };
                    if head_entry.is_none() && (git == "known" || git == "error") {
                        if self.history_readable() {
                            let (journal, newest) = history::path_journal(&self.settings.store, &mut path_history, path);
                            let own = journal.iter().max_by(|left, right| left.0.cmp(&right.0)).is_some_and(|event| hlc_origin(&event.0) == self.settings.origin);
                            if let Some(newest) = foreign_head(newest, &sha256, &self.settings.origin) {
                                head_entry = Some(Entry { hlc: newest.hlc, operation: Operation::Put { sha256: newest.sha256, bytes: newest.bytes, executable: newest.executable } });
                                head_state = "foreign";
                            } else if git == "error" && !own { head_state = "unreadable"; }
                        } else { head_state = "unreadable"; }
                    }
                    match replay_verdict(None, head_state, git) {
                        "retry" => {
                            let reason = format!("{path}: the committed history or the journal could not be read in time, nothing is published and the check is repeated / {path}: die festgeschriebene Geschichte oder das Journal war nicht rechtzeitig lesbar, nichts wird veröffentlicht und die Prüfung wiederholt");
                            if !self.faults.open().any(|fault| fault.kind == "stale-base-write" && fault.path.as_deref() == Some(path.as_str()) && fault.reason == reason) {
                                self.faults.note(faults::Fault { kind: "stale-base-write", origin: self.settings.origin.clone(), path: Some(path.clone()), segment: None, byte: None, event: None, reason, since_ms: wall_ms as u64, last_ms: wall_ms as u64, count: 0 }, wall_ms as u64);
                            }
                            self.unchecked.insert(path.clone(), if git == "error" { "history" } else { "journal" });
                            report.retry.push(path.clone());
                            continue;
                        }
                        "replay" => {
                            if let Some(entry) = head_entry {
                                let Operation::Put { sha256: head_sha, .. } = entry.operation.clone() else { continue };
                                match keep_then_replace(self, path, &sha256, &entry.hlc, &head_sha, (mtime_ms as u64, bytes), wall_ms as u64, "replay") {
                                    Held::Replaced => { updates.push((path.clone(), Known { entry, mtime_ms, seen_ms: Some(wall_ms), unverified: false })); report.stale.push((path.clone(), sha256.clone())); }
                                    Held::Changed | Held::KeptFailed => report.retry.push(path.clone()),
                                }
                                continue;
                            }
                        }
                        _ => {}
                    }
                }
            }
            let mut merged_text: Option<Vec<u8>> = None;
            let mut merged_here = false;
            let mut base_verdict = "publish";
            let mut base_head: Option<(String, String)> = None;
            if !revert && shared_path && !intended {
                if let Some(Entry { hlc: head_hlc, operation: Operation::Put { sha256: head_sha, .. } }) = self.manifest.get(path).cloned().filter(|_| manifest_head.is_none()) {
                    let kept_row = current.as_ref().is_some_and(|known| known.unverified && known.entry.hlc == head_hlc && matches!(&known.entry.operation, Operation::Put { sha256: held, .. } if *held == head_sha));
                    let applied = current.as_ref().filter(|known| !known.unverified && matches!(known.entry.operation, Operation::Put { .. }));
                    let kept_base = if kept_row { self.kept_marks.get(path.as_str()).filter(|(mark, _)| *mark == mtime_ms as u64).and_then(|(_, base)| base.clone()) } else { None };
                    let tracked = kept_base.is_some() && hlc_origin(&head_hlc) != self.settings.origin;
                    let base_sha = kept_base.clone().or_else(|| applied.and_then(|known| match &known.entry.operation { Operation::Put { sha256: held, .. } => Some(held.clone()), _ => None }));
                    let ring = self.rings.of(path, &head_sha).ring.clone();
                    let mut earlier: Vec<String> = ring[..ring.iter().position(|item| *item == head_sha).unwrap_or(ring.len())].to_vec();
                    earlier.extend(journal_older.iter().cloned());
                    let head_ms = hlc::parse_hlc(&head_hlc).ok().map_or(0.0, |parsed| parsed.ms as f64);
                    let content_wins = applied.is_some_and(|known| matches!(&known.entry.operation, Operation::Put { sha256: held, .. } if *held != sha256) && applied_run_continuous(known.seen_ms.map(|seen| seen as u64), self.watching_ms, self.jump_ms));
                    let before_raw = file_before_apply(&*hlc_origin(&head_hlc), &self.settings.origin, head_ms as u64, applied.map(|known| known.mtime_ms as u64), mtime_ms as u64);
                    let before = !content_wins && before_raw;
                    let head_applied = base_sha.as_deref() == Some(head_sha.as_str());
                    let mut state = "unavailable";
                    if let Some(base_sha) = base_sha.as_ref().filter(|base| **base != head_sha && sha256 != head_sha && bytes <= policy("mergeBytes")) {
                        let read = |sha: &str| blob_path(&self.settings.store, sha).ok().and_then(|file| fs::read(file).ok());
                        if let (Some(base_bytes), Ok(ours), Some(theirs)) = (read(base_sha), fs::read(&target), read(&head_sha)) {
                            if semio_framework_hash::sha256_hex(&base_bytes) == *base_sha && semio_framework_hash::sha256_hex(&theirs) == head_sha {
                                match merge_text(&base_bytes, &ours, &theirs) { Merged::Clean(text) => { state = "clean"; merged_text = Some(text); } Merged::Refused(Reason::Conflict) => state = "conflict", Merged::Refused(_) => {} }
                            }
                        }
                    }
                    base_verdict = publish_base_verdict(Some(&head_sha), base_sha.as_deref(), &sha256, &earlier, head_applied, before, state);
                    if content_wins && before_raw && !kept_row && matches!(publish_base_verdict(Some(&head_sha), base_sha.as_deref(), &sha256, &earlier, head_applied, true, state), "old-file" | "hold") { stamp_override = true; }
                    if base_verdict == "hold" && (kept_row || hlc_origin(&head_hlc) == self.settings.origin) { base_verdict = "publish"; }
                    if kept_row && self.kept_marks.get(path.as_str()).is_some_and(|(mark, base)| *mark == mtime_ms as u64 && base.is_none()) && sha256 != head_sha && hlc_origin(&head_hlc) != self.settings.origin && mtime_ms as u64 >= stale_base_floor_milliseconds() && (mtime_ms as u64) + stale_base_slack_seconds() * 1000 < head_ms as u64 {
                        let (journal, _) = history::path_journal(&self.settings.store, &mut path_history, path);
                        let rows: Vec<(String, Option<String>)> = journal.into_iter().map(|event| (event.0, event.1)).collect();
                        let run = content_first_seen(&rows, &head_sha).and_then(|start| hlc::parse_hlc(&start).ok()).map(|start| start.ms as u64);
                        if kept_edit_verdict(&hlc_origin(&head_hlc), &self.settings.origin, head_ms as u64, run, mtime_ms as u64, false, stale_base_slack_seconds(), stale_base_floor_milliseconds()) == "hold" {
                            match keep_then_replace(self, path, &sha256, &head_hlc, &head_sha, (mtime_ms as u64, bytes), wall_ms as u64, "before-head") {
                                Held::Replaced => {
                                    if let Some(entry) = self.manifest.get(path).cloned() { updates.push((path.clone(), Known { entry, mtime_ms, seen_ms: Some(wall_ms), unverified: false })); }
                                    report.stale.push((path.clone(), sha256.clone()));
                                }
                                Held::Changed | Held::KeptFailed => report.retry.push(path.clone()),
                            }
                            continue;
                        }
                    }
                    if base_verdict == "merge" && kept_row && !tracked { base_verdict = "publish"; }
                    if kept_row && !tracked && sha256 != head_sha && hlc_origin(&head_hlc) != self.settings.origin && base_verdict == "publish" && self.kept_marks.get(path.as_str()).is_some_and(|(_, held)| held.is_some()) {
                        if let Err(error) = record_on_top(self, path, &head_hlc, &head_sha, &hlc, &sha256, None) { ledger_refused(self, path, &error, wall_ms as u64); report.retry.push(path.clone()); continue; }
                    }
                    if tracked && kept_base.as_deref() != Some(sha256.as_str()) {
                        let (journal, _) = history::path_journal(&self.settings.store, &mut path_history, path);
                        let rows: Vec<(String, Option<String>)> = journal.into_iter().map(|event| (event.0, event.1)).collect();
                        let moment = content_first_seen(&rows, &head_sha).and_then(|start| hlc::parse_hlc(&start).ok()).map_or(head_ms as u64, |start| (start.ms as u64).min(head_ms as u64));
                        let older = mtime_ms as u64 >= stale_base_floor_milliseconds() && (mtime_ms as u64) + stale_base_slack_seconds() * 1000 < moment;
                        let standing = match kept_base.as_deref() { Some(base) => content_standing_of(self, path, &sha256, base, &head_sha), None => "unknown" };
                        let clash = kept_clash_verdict(state, "differs", standing, burst.contains_key(path.as_str()), older, &kept_clash_older_policy());
                        base_verdict = match clash { "merge" => "merge", "head-stays" => "clash-head-stays", "replay" => "clash-replay", "burst" => "clash-burst", _ => "publish" };
                        if clash == "on-top" {
                            if let Err(error) = record_on_top(self, path, &head_hlc, &head_sha, &hlc, &sha256, kept_base.as_deref()) { ledger_refused(self, path, &error, wall_ms as u64); report.retry.push(path.clone()); continue; }
                            if standing == "behind" {
                                on_top = true;
                                base = Some(head_sha.clone());
                            }
                        }
                        if clash == "burst" && !burst_noted {
                            burst_noted = true;
                            let (files, window) = (burst.len(), kept_burst_policy().1);
                            let mut names: Vec<&String> = burst.keys().collect();
                            names.sort();
                            let shown = names.iter().take(3).map(|name| name.as_str()).collect::<Vec<_>>().join(", ");
                            let reason = format!("{files} files ({shown}) were put back to known older content within {window} s after the apply (a checkout or restore): they are not published, the bytes of each are kept under lost/ with one ledger record per file and the head replaces them (conflict) / {files} Dateien ({shown}) wurden innerhalb von {window} s nach dem Anwenden auf bekannten älteren Inhalt zurückgesetzt (ein Checkout oder eine Wiederherstellung): sie werden nicht veröffentlicht, die Bytes jeder Datei liegen unter lost/ mit einem Ledger-Eintrag je Datei und der Stand ersetzt sie (Konflikt)");
                            self.note_stale_write(path, &sha256, &head_sha, &head_hlc, reason, wall_ms as u64);
                        }
                        if clash != "merge" && clash != "replay" && clash != "burst" {
                            let (mine, theirs) = (&sha256[..12.min(sha256.len())], &head_sha[..12.min(head_sha.len())]);
                            let where_ = follow::lost_copy(&self.settings.worktree, &head_hlc, path).display().to_string();
                            let (outcome, outcome_de) = if clash == "head-stays" { (format!("the head stays, the local bytes are kept under {where_}"), format!("der Stand bleibt, die lokalen Bytes liegen unter {where_}")) } else { (format!("the local edit is published on top of the head, the head is kept under {where_}"), format!("die lokale Änderung wird auf dem Stand veröffentlicht, der Stand liegt unter {where_}")) };
                            let reason = format!("{path}: the local version {mine} (written on an older base) and the head {theirs} of another origin clash and cannot be merged; {outcome} (conflict) / {path}: die lokale Fassung {mine} (auf einer älteren Basis geschrieben) und der Stand {theirs} eines anderen Ursprungs widersprechen sich und lassen sich nicht zusammenführen; {outcome_de} (Konflikt)");
                            if !self.faults.open().any(|fault| fault.kind == "stale-base-write" && fault.path.as_deref() == Some(path.as_str()) && fault.reason == reason) {
                                self.note_stale_write(path, &sha256, &head_sha, &head_hlc, reason, wall_ms as u64);
                            }
                        }
                    }
                    base_head = Some((head_hlc, head_sha));
                }
            }
            if base_verdict != "publish" && own_successor(self, &mut path_history, path, &sha256) { base_verdict = "publish"; }
            if base_verdict == "merge" {
                if let (Some(text), Some((head_hlc, head_sha))) = (merged_text.take(), base_head.clone()) {
                    merged_here = true;
                    let head_entry = self.manifest.get(path).cloned();
                    let unchanged = fs::symlink_metadata(&target).ok().filter(|meta| meta.is_file()).map(|meta| (mtime_of(&meta) as u64, meta.len())) == Some((mtime_ms as u64, bytes));
                    if !unchanged { report.retry.push(path.clone()); continue; }
                    let stored = follow::keep_lost(self, path, &target, &head_hlc).is_ok() && fs::write(&target, &text).is_ok();
                    if stored {
                        if let Some(entry) = head_entry { updates.push((path.clone(), Known { entry, mtime_ms: fs::metadata(&target).map_or(mtime_ms, |meta| mtime_of(&meta)), seen_ms: Some(wall_ms), unverified: false })); }
                        report.retry.push(path.clone());
                        continue;
                    }
                    base_verdict = "hold";
                    let _ = head_sha;
                } else { base_verdict = "hold"; }
            }
            if base_verdict == "clash-head-stays" || base_verdict == "clash-replay" || base_verdict == "clash-burst" {
                if let Some((head_hlc, head_sha)) = base_head.clone() {
                    match keep_then_replace(self, path, &sha256, &head_hlc, &head_sha, (mtime_ms as u64, bytes), wall_ms as u64, if base_verdict == "clash-replay" { "replay" } else if base_verdict == "clash-burst" { "burst" } else { "clash" }) {
                        Held::Replaced => {
                            if let Some(entry) = self.manifest.get(path).cloned() { updates.push((path.clone(), Known { entry, mtime_ms, seen_ms: Some(wall_ms), unverified: false })); }
                            report.stale.push((path.clone(), sha256.clone()));
                        }
                        Held::Changed | Held::KeptFailed => report.retry.push(path.clone()),
                    }
                    continue;
                }
            }
            if base_verdict == "old-file" || base_verdict == "hold" {
                if let (Some((head_hlc, head_sha)), Some(entry)) = (base_head.clone(), self.manifest.get(path).cloned()) {
                    if let Err(error) = record_replaced_local(self, path, &target, &sha256, bytes, &head_hlc, &head_sha, None) { ledger_refused(self, path, &error, wall_ms as u64); report.retry.push(path.clone()); continue; }
                    let _ = follow::keep_lost(self, path, &target, &head_hlc);
                    let (mine, theirs) = (&sha256[..12.min(sha256.len())], &head_sha[..12.min(head_sha.len())]);
                    let reason = if base_verdict == "old-file" { format!("{path}: {mine} is an earlier version of the head {theirs}, not an edit; it is not published, the bytes are kept under lost/ and the head is applied / {path}: {mine} ist ein früherer Stand des aktuellen Stands {theirs}, keine Änderung; er wird nicht veröffentlicht, die Bytes liegen unter lost/ und der aktuelle Stand wird angewendet") } else { format!("{path}: {mine} was written on an unknown or older base and clashes with the head {theirs}; it is not published, the bytes are kept under lost/ and the head stays (conflict) / {path}: {mine} wurde auf einer unbekannten oder älteren Basis geschrieben und widerspricht dem aktuellen Stand {theirs}; er wird nicht veröffentlicht, die Bytes liegen unter lost/ und der Stand bleibt (Konflikt)") };
                    self.note_stale_write(path, &sha256, &head_sha, &head_hlc, reason, wall_ms as u64);
                    updates.push((path.clone(), Known { entry, mtime_ms: current.as_ref().map_or(mtime_ms, |known| known.mtime_ms), seen_ms: current.as_ref().and_then(|known| known.seen_ms).or(Some(wall_ms)), unverified: false }));
                    self.restore_later(path);
                    report.stale.push((path.clone(), sha256.clone()));
                    continue;
                }
            }
            if let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = self.manifest.get(path).cloned() {
                if !revert && !intended && base.as_deref() != Some(head.as_str()) && own_successor(self, &mut path_history, path, &sha256) { (base, on_top) = (Some(head), true); }
            }
            if blind == "stale" && !revert && shared_path && !on_top {
                let head_entry = self.manifest.get(path).filter(|entry| matches!(entry.operation, Operation::Put { .. })).cloned();
                let head_hlc = head_entry.as_ref().map(|entry| entry.hlc.clone()).unwrap_or_default();
                let _ = follow::keep_lost(self, path, &target, &head_hlc);
                let reason = format!("content {} is an older content of {} that a blind put (no register row, no base) would republish over the newer head, the head stays", &sha256[..12.min(sha256.len())], path);
                self.note_stale_write(path, &sha256, head_entry.as_ref().map_or("", |entry| match &entry.operation { Operation::Put { sha256: held, .. } => held.as_str(), _ => "" }), &head_hlc, reason, wall_ms as u64);
                if let Some(entry) = head_entry { updates.push((path.clone(), Known { entry, mtime_ms, seen_ms: Some(wall_ms), unverified: false })); }
                self.restore_later(path);
                report.stale.push((path.clone(), sha256.clone()));
                continue;
            }
            if !revert && !path.starts_with(".git/") && !path.starts_with(".cache/f/") {
                if let Some((head_entry, head)) = self.manifest.get(path).and_then(|entry| match &entry.operation { Operation::Put { sha256: head, .. } => Some((entry.clone(), head.clone())), _ => None }) {
                    let head_hlc = head_entry.hlc.clone();
                    let ring = self.rings.of(path, &head).ring.clone();
                    if !on_top && stale_writer_holds(&ring, &head, &sha256, base.as_deref(), hlc_age_seconds(&head_hlc, &hlc), stale_writer_grace_seconds()) {
                        let _ = follow::keep_lost(self, path, &target, &head_hlc);
                        let reason = format!("content {} is written on base {} while the head {} is older than the grace of a concurrent edit, the head stays", &sha256[..12.min(sha256.len())], base.as_deref().map_or("-", |each| &each[..12.min(each.len())]), &head[..12.min(head.len())]);
                        self.note_stale_write(path, &sha256, &head, &head_hlc, reason, wall_ms as u64);
                        updates.push((path.clone(), Known { entry: head_entry, mtime_ms: current.as_ref().map_or(mtime_ms, |known| known.mtime_ms), seen_ms: current.as_ref().and_then(|known| known.seen_ms).or(Some(wall_ms)), unverified: false }));
                        self.restore_later(path);
                        report.stale.push((path.clone(), sha256.clone()));
                        continue;
                    }
                }
            }
            if !on_top && lineage::stale(&self.lineage, path, self.manifest.get(path), self.bases.get(path).map(String::as_str), &sha256, base.as_deref()) {
                self.stale_refused += 1;
                self.queue.insert(path.clone());
                continue;
            }
            if shared_path {
                let store_head = if base.is_none() && self.manifest.get(path).is_none() {
                    let (journal, _) = history::path_journal(&self.settings.store, &mut path_history, path);
                    journal.into_iter().max_by(|one, two| one.0.cmp(&two.0)).map(|row| Entry { hlc: row.0, operation: match row.1 { Some(sha256) => Operation::Put { sha256, bytes: 0, executable: false }, None => Operation::Delete } })
                } else { None };
                if let Some(entry) = self.manifest.get(path).cloned().or(store_head) {
                    let head_hlc = entry.hlc.clone();
                    let (head_kind, head_sha) = match &entry.operation { Operation::Put { sha256: held, .. } => ("put", Some(held.clone())), Operation::Delete => ("delete", None), _ => ("none", None) };
                    let mark = self.kept_marks.get(path.as_str()).filter(|(mark, _)| *mark == mtime_ms as u64).map(|(_, base)| base.clone());
                    let kept = (self.kept_marks.get(path.as_str()).is_some_and(|(_, held)| held.is_some()) || merged_here) && current.as_ref().is_some_and(|known| known.unverified && known.entry.hlc == head_hlc);
                    let kept_over_delete = mark.is_some() || self.kept_edits.get(path.as_str()) == Some(&(mtime_ms as u64));
                    let applied_removed = mark.clone().flatten();
                    let after_delete = (mtime_ms as u64) < stale_base_floor_milliseconds() || hlc::parse_hlc(&head_hlc).ok().is_none_or(|parsed| mtime_ms as u64 >= parsed.ms as u64);
                    let saw_delete = applied_removed.is_some() || (!kept_over_delete && after_delete && current.as_ref().is_some_and(|known| known.entry.hlc == head_hlc && matches!(known.entry.operation, Operation::Delete)));
                    let verdict = put_base_verdict(head_kind, base.is_some(), head_sha.as_deref() == Some(sha256.as_str()), hlc_origin(&head_hlc) == self.settings.origin, kept, saw_delete);
                    let mut nothing_removed = false;
                    let deleted_content = if verdict == "deleted" && applied_removed.is_some() { applied_removed.clone() } else if verdict == "deleted" { let (journal, _) = history::path_journal(&self.settings.store, &mut path_history, path); nothing_removed = !journal.iter().any(|row| row.0 < head_hlc && row.1.is_some()); journal.into_iter().filter(|row| row.0 < head_hlc).filter_map(|row| row.1.map(|sha| (row.0, sha))).max().map(|row| row.1) } else { None };
                    match (verdict, &head_sha, &deleted_content) {
                        ("head", Some(held), _) => { base = Some(held.clone()); }
                        ("deleted", _, Some(content)) => { base = Some(content.clone()); }
                        ("deleted", _, None) if nothing_removed => {}
                        ("hold", _, _) | ("deleted", _, None) => {
                            let theirs = head_sha.as_deref().map_or("a delete".to_owned(), |held| held[..12.min(held.len())].to_owned());
                            let reason = format!("{path}: a put without a base over {theirs} of another origin is refused, the bytes are kept under lost/ and recorded and the head replaces the file (conflict) / {path}: ein Put ohne Basis über {theirs} eines anderen Ursprungs wird abgelehnt, die Bytes liegen unter lost/ und sind festgehalten und der Stand ersetzt die Datei (Konflikt)");
                            self.note_stale_write(path, &sha256, head_sha.as_deref().unwrap_or_default(), &head_hlc, reason, wall_ms as u64);
                            if let Some(held) = &head_sha {
                                match keep_then_replace(self, path, &sha256, &head_hlc, held, (mtime_ms as u64, bytes), wall_ms as u64, "clash") {
                                    Held::Replaced => {
                                        if let Some(entry) = self.manifest.get(path).cloned() { updates.push((path.clone(), Known { entry, mtime_ms, seen_ms: Some(wall_ms), unverified: false })); }
                                        report.stale.push((path.clone(), sha256.clone()));
                                    }
                                    Held::Changed | Held::KeptFailed => report.retry.push(path.clone()),
                                }
                            } else {
                                let head_origin = hlc_origin(&head_hlc);
                                let recorded = conflicts::record_conflict(&ledger_home(self), &conflicts::Input { path, loser_origin: &self.settings.origin, loser_sha256: &sha256, loser_bytes: bytes, winner_origin: &head_origin, winner_hlc: &head_hlc, winner_operation: conflicts::WinnerOperation::Delete, winner_sha256: None, base_sha256: None, reason: conflicts::Reason::StaleFile, losing: conflicts::Losing::File(&target) });
                                if let Err(error) = recorded { ledger_refused(self, path, &error, wall_ms as u64); report.retry.push(path.clone()); continue; }
                                let copy = follow::lost_copy(&self.settings.worktree, &head_hlc, path);
                                let kept = follow::keep_lost(self, path, &target, &head_hlc).is_ok() && hash_file(&copy).is_ok_and(|hashed| hashed.sha256 == sha256);
                                if !kept { report.retry.push(path.clone()); continue; }
                                if fs::symlink_metadata(&target).ok().filter(|meta| meta.is_file()).map(|meta| (mtime_of(&meta) as u64, meta.len())) != Some((mtime_ms as u64, bytes)) { report.retry.push(path.clone()); continue; }
                                let _ = fs::remove_file(&target);
                                updates.push((path.clone(), Known { entry: entry.clone(), mtime_ms: 0.0, seen_ms: Some(wall_ms), unverified: false }));
                                report.stale.push((path.clone(), sha256.clone()));
                            }
                            continue;
                        }
                        _ => {}
                    }
                }
            }
            if stamp_override && !on_top {
                if let Some(Entry { hlc: head_hlc, operation: Operation::Put { sha256: head_sha, .. } }) = self.manifest.get(path).cloned() {
                    if hlc_origin(&head_hlc) != self.settings.origin || true {
                        if let Err(error) = record_on_top(self, path, &head_hlc, &head_sha, &hlc, &sha256, base.as_deref()) { ledger_refused(self, path, &error, wall_ms as u64); report.retry.push(path.clone()); continue; }
                    }
                }
            }
            if self.sampling { self.latency.publish(wall_ms - mtime_ms); }
            let stored = self.settings.mutate("blob", || Ok(store_blob(&self.settings.store, &self.settings.origin, &target, StoreOptions { known: Some((sha256.clone(), bytes)), ..StoreOptions::plain(&never) })?))?;
            if !stored.stable {
                if stored.sha256 != sha256 { self.pack_checks.remove(path); self.damaged_seen.remove(path); }
                report.retry.push(path.clone());
                continue;
            }
            self.note_staged(&stored.sha256, stored.created);
            events.push(Event { hlc: hlc.clone(), path: path.clone(), operation: Operation::Put { sha256: sha256.clone(), bytes, executable: exec }, base: base.clone(), kind: Some(if current.as_ref().is_some_and(|known| matches!(known.entry.operation, Operation::Delete)) && base.is_none() && self.lineage.knows(path, &sha256) { Kind::Reassert } else { Kind::File { executable: None } }) });
            updates.push((path.clone(), Known { entry: Entry { hlc, operation: Operation::Put { sha256, bytes, executable: exec } }, mtime_ms, seen_ms: Some(wall_ms), unverified: false }));
            report.bytes += bytes;
            if events.len() >= policy("appendBatchFiles") as usize || appended.elapsed() >= std::time::Duration::from_millis(policy("appendBatchMilliseconds") as u64) {
                let waiting: Vec<String> = pending.iter().filter(|(at, _)| *at > index).map(|(_, path)| path.clone()).collect();
                self.commit_published(&mut events, Vec::new(), &mut updates, &mut report, &waiting, bulk)?;
                appended = Instant::now();
            }
        }
        if replay_held > 0 {
            let reason = format!("{replay_held} puts without a base wait for a later round: a round checks at most {} against the committed history within {} ms, nothing is published unchecked / {replay_held} Puts ohne Basis warten auf eine spätere Runde: eine Runde prüft höchstens {} gegen die festgeschriebene Geschichte innerhalb von {} ms, nichts wird ungeprüft veröffentlicht", blind_put_policy("replayMaximumPaths"), blind_put_policy("replayTimeoutMilliseconds"), blind_put_policy("replayMaximumPaths"), blind_put_policy("replayTimeoutMilliseconds"));
            self.faults.note(faults::Fault { kind: "stale-base-write", origin: self.settings.origin.clone(), path: None, segment: None, byte: None, event: None, reason, since_ms: wall_ms as u64, last_ms: wall_ms as u64, count: 0 }, wall_ms as u64);
        }
        round.cache = Cache { stored, history, path_history, touched_paths };
        history::keep_held_puts(&self.settings.worktree, &self.unchecked);
        if cut { report.left.append(&mut deletions); } else {
        deletions.sort();
        for path in std::mem::take(&mut deletions) { if modules::delete_blocks(&self.settings, &mut self.module_hold, &path) { report.retry.push(path); } else { deletions.push(path); } }
        { let rules = self.rules(); deletions.retain(|path| rules.may_retire(path)); }
        self.expand_retired_packs(&mut deletions);
        retire::derive_retired_packs(&self.settings, &self.manifest, &mut self.files, &mut self.faults, &mut self.retire_checked, &mut deletions);
        let mut gate = std::mem::take(&mut self.gate);
        let admitted = { let files = &self.files; gate.admit_own(&self.settings, &mut deletions, &|prefix| gate::tracked_below(files, prefix), &|| files.values().filter(|known| !matches!(known.entry.operation, Operation::Delete)).count() as u64) };
        self.paused = admitted.paused;
        self.gate = gate;
        if !deletions.is_empty() { self.ensure_home()?; self.gate.record_batch(&self.settings, &deletions, &self.files, &admitted.audit)?; }
        }
        history::keep_reassertions(&self.settings.worktree, &reasserts, &[report.retry.as_slice(), report.left.as_slice()].concat());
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
        let waiting = report.left.clone();
        self.commit_published(&mut events, removed, &mut updates, &mut report, &waiting, bulk)?;
        if !report.stale.is_empty() { self.stats.unsaved_events += 1; }
        self.alive_ms = wall(&self.settings);
        Ok(report)
    }
    fn commit_published(&mut self, events: &mut Vec<Event>, removed: Vec<Event>, updates: &mut Vec<(String, Known)>, report: &mut Report, waiting: &[String], bulk: bool) -> Result<(), Error> {
        let all: Vec<Event> = events.iter().chain(removed.iter()).cloned().collect();
        let mut record = self.open_set_record(&all, waiting, &report.retry);
        if let Some(record) = &record { self.ensure_home()?; self.write_open_set(record)?; }
        if !all.is_empty() {
            self.ensure_home()?;
            let marks = if !bulk && self.group_sets && self.fleet_reads_sets() { mark_sets(&all) } else { Vec::new() };
            self.settings.mutate("append", || Ok(append_events_marked(&self.settings.store, &self.settings.origin, &all, &marks, &mut |_| {}, &never).map(|_| ())?))?;
        }
        report.published += events.len() as u64;
        report.deleted += removed.len() as u64;
        for event in events.iter() {
            if let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = self.manifest.get(&event.path) { self.lineage.supersede(&event.path, head); }
            self.manifest.insert(event.path.clone(), event.entry());
            match &event.base { Some(base) => { self.bases.insert(event.path.clone(), base.clone()); } None => { self.bases.remove(&event.path); } }
        }
        for (path, known) in updates.drain(..) { self.files.insert(path, known); }
        if let Some(record) = record.as_mut().filter(|record| record["planned"].as_array().is_some_and(Vec::is_empty)) {
            record["complete"] = Value::Bool(true);
            self.write_open_set(record)?;
        }
        for event in &removed {
            self.manifest.insert(event.path.clone(), event.entry());
            self.files.insert(event.path.clone(), Known { entry: event.entry(), mtime_ms: 0.0, seen_ms: None, unverified: true });
            follow::prune(&self.settings.worktree, &event.path);
        }
        events.clear();
        Ok(())
    }
    fn publish_reasserted(&mut self) -> Result<(), Error> {
        let Ok(text) = fs::read_to_string(self.settings.worktree.join(".cache").join("f").join("reassert-queue.jsonl")) else { return Ok(()) };
        let paths: Vec<String> = text.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()).filter_map(|row| row["path"].as_str().map(str::to_owned)).collect();
        if paths.is_empty() { return Ok(()); }
        self.publish_paths(&paths).map(|_| ())
    }
    fn echo_verdict(&mut self, path: &str, sha256: &str, write_ms: u64, now_ms: u64) -> EchoVerdict {
        let held = self.echo_held.get(path).is_some_and(|sha| sha == sha256);
        let verdict = echo_revert_verdict(self.echoes.get(path), sha256, write_ms, now_ms, echo_revert_window_seconds(), held);
        match verdict {
            EchoVerdict::Publish => { self.echo_held.remove(path); }
            EchoVerdict::Hold => { self.echo_held.insert(path.to_owned(), sha256.to_owned()); }
            EchoVerdict::Restore => { self.restore_later(path); }
        }
        verdict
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
    fn joining_marker(marker_text: Option<&str>) -> bool { marker_text.and_then(|text| serde_json::from_str::<Value>(text).ok()).is_some_and(|value| value["by"] == "join") }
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
        if retired {
            if self.faults.has_kind("unpublished-kept") { self.start_own_rebaseline(serde_json::json!({"by": "retired", "hlc": hlc})); }
            return;
        }
        let done = fs::read_to_string(absolute(&self.settings.worktree, RESYNCED_FILE)).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["hlc"].as_str().map(str::to_owned));
        if lift_resync_verdict(Some((hlc.as_str(), retired)), done.as_deref()) != "resync" { return; }
        self.start_own_rebaseline(serde_json::json!({"by": "lift", "hlc": hlc}));
    }
    fn start_own_rebaseline(&mut self, why: Value) -> bool {
        let file = self.settings.worktree.join(".cache").join("f").join("rebaseline-confirm.json");
        let confirmed = fs::read(&file).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()).filter(|value| value["version"] == 1).and_then(|value| value["count"].as_u64());
        if confirmed.is_none() && self.faults.has_kind("rebaseline-at-risk") { return false; }
        let paths = self.walk_paths(&|| false);
        let at_risk = paths.iter().filter(|path| self.holds_unpublished(path)).count() as u64;
        if at_risk > confirmed.unwrap_or(0) {
            let now = wall(&self.settings);
            self.faults.note(faults::Fault { kind: "rebaseline-at-risk", origin: self.settings.origin.clone(), path: None, segment: None, byte: None, event: None, reason: at_risk.to_string(), since_ms: now, last_ms: now, count: 0 }, now);
            return false;
        }
        let _ = fs::remove_file(&file);
        self.faults.resolve_kind("rebaseline-at-risk");
        self.faults.resolve_kind("unpublished-kept");
        self.mark_rebaseline(why);
        true
    }
    fn open_set_record(&self, events: &[Event], waiting: &[String], held: &[String]) -> Option<Value> {
        let file = store_paths(&self.settings.store).origins.join(&self.settings.origin).join("open-set.json");
        let open = fs::read(&file).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let rows: Vec<(&str, &str)> = events.iter().map(|event| (event.hlc.as_str(), event.path.as_str())).collect();
        let differs = |path: &str| fs::symlink_metadata(absolute(&self.settings.worktree, path)).is_ok_and(|meta| !self.unchanged(path, &meta));
        semio_framework_replica_tiers::open_set_record(open.as_ref(), &rows, waiting, held, &differs)
    }
    fn write_open_set(&self, record: &Value) -> io::Result<()> {
        let file = store_paths(&self.settings.store).origins.join(&self.settings.origin).join("open-set.json");
        let temporary = file.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temporary, record.to_string())?;
        fs::rename(&temporary, &file)
    }
    fn history_readable(&self) -> bool { history::journal_readable(&self.settings.store) || self.cursors.is_empty() && self.manifest.is_empty() && never_written(&self.settings.store) }
    fn retired_on_record(&self) -> bool { self.retirements.get(&self.settings.origin).is_some_and(|(_, record)| record.as_ref().is_some_and(|(_, retired, _)| *retired)) }
    fn holds_unpublished(&self, path: &str) -> bool {
        if path.starts_with(".git/") || path.starts_with(".cache/f/") { return false; }
        let target = absolute(&self.settings.worktree, path);
        let Some(meta) = fs::symlink_metadata(&target).ok().filter(|meta| meta.is_file()) else { return false };
        !self.unchanged(path, &meta) && shared(path, false, &self.rules()) && hash_file(&target).is_ok_and(|hashed| !self.event_knows(&hashed.sha256))
    }
    fn manifest_queued(&self, path: &str) -> bool {
        self.manifest.get(path).is_some_and(|entry| self.files.get(path).is_none_or(|known| known.entry.hlc != entry.hlc))
    }
    fn mint(&mut self) -> Result<String, Error> {
        let wall = wall(&self.settings);
        if self.clock.ms > wall + policy("futureMilliseconds") { return Err(Error::ClockAhead((self.clock.ms - wall).div_ceil(1000))); }
        self.clock = hlc::tick(self.clock, wall)?;
        Ok(hlc::format_hlc(self.clock, &self.settings.origin)?)
    }
    fn note_stale_write(&mut self, path: &str, loser: &str, head_sha: &str, head_hlc: &str, reason: String, wall_ms: u64) {
        self.faults.note(faults::Fault { kind: "stale-base-write", origin: self.settings.origin.clone(), path: Some(path.to_owned()), segment: None, byte: None, event: None, reason, since_ms: wall_ms, last_ms: wall_ms, count: 0 }, wall_ms);
        let log = absolute(&self.settings.worktree, STALE_WRITES_FILE);
        let line = serde_json::json!({"version": 1, "path": path, "loser": {"sha256": loser, "origin": self.settings.origin}, "head": {"sha256": head_sha, "origin": hlc_origin(head_hlc)}, "atMs": wall_ms});
        use std::io::Write;
        let _ = (|| -> io::Result<()> {
            if let Some(parent) = log.parent() { fs::create_dir_all(parent)?; }
            if fs::metadata(&log).is_ok_and(|meta| meta.len() > STALE_WRITES_LIMIT_BYTES) { fs::rename(&log, log.with_extension("jsonl.old"))?; }
            let mut file = fs::OpenOptions::new().create(true).append(true).open(&log)?;
            writeln!(file, "{line}")
        })();
    }
    fn held_by_others(&self, sha256: &str) -> bool { !self.staged_here.contains(sha256) && blob_path(&self.settings.store, sha256).is_ok_and(|blob| blob.exists()) }
    fn note_staged(&mut self, sha256: &str, created: bool) {
        if created { if self.staged_here.len() >= 8192 { self.staged_here.clear(); } self.staged_here.insert(sha256.to_owned()); }
    }
    fn rebaseline_joining(&self) -> bool { Self::joining_marker(self.compare_marker().as_deref()) }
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
        let _ = fs::remove_file(absolute(&self.settings.worktree, compare::COMPARE_FILE));
        self.compare = None;
    }
    fn unchanged(&self, path: &str, meta: &fs::Metadata) -> bool {
        if !meta.is_file() { return false; }
        let Some(Known { entry: Entry { operation: Operation::Put { bytes, executable: recorded, .. }, .. }, mtime_ms, .. }) = self.files.get(path) else { return false };
        let known = &self.files[path];
        let executable = !self.settings.modeless && executable_of(meta);
        *bytes == meta.len() && *mtime_ms == mtime_of(meta) && !known.racy() && (self.settings.modeless || *recorded == executable)
    }
}

/// 🧓️ The log of the held stale writes, relative to the worktree (schema `📣️stale-report` `ReportPolicy.logPath`).
const STALE_WRITES_FILE: &str = ".cache/f/lost/stale-writes.jsonl";

/// 🧓️ The size after which the log of the held stale writes is rotated to `.old` (the reporter reads at most its last mebibyte).
const STALE_WRITES_LIMIT_BYTES: u64 = 4 * 1024 * 1024;

/// 🎚️ Gives the executable bit back to a file whose content changed while the fleet records it as executable: an editor that saves atomically drops the bit, a content change alone never clears it.
#[cfg(unix)]
fn restore_executable(target: &Path) { use std::os::unix::fs::PermissionsExt; let _ = fs::set_permissions(target, fs::Permissions::from_mode(0o755)); }
#[cfg(not(unix))]
fn restore_executable(_: &Path) {}

/// 🧳️ The change-set marks of the events of one quiet window (schema `SetPlanCase`, twin of `markSetsV1`): puts and deletes are planned together, the id of a set is the hlc of its first member in path order, `None` for an event outside every set.
pub(crate) fn mark_sets(events: &[Event]) -> Vec<Option<(String, u64)>> {
    use semio_framework_replica_tiers::{set_plan, SET_MAX_BYTES, SET_MAX_MEMBERS, SET_MIN_MEMBERS};
    let members: Vec<(String, u64)> = events.iter().filter_map(|event| match &event.operation { Operation::Put { bytes, .. } => Some((event.path.clone(), *bytes)), Operation::Delete => Some((event.path.clone(), 0)), Operation::Link { .. } => None }).collect();
    let (sets, _) = set_plan(&members, SET_MIN_MEMBERS, SET_MAX_MEMBERS, SET_MAX_BYTES);
    let by: HashMap<&str, &str> = events.iter().map(|event| (event.path.as_str(), event.hlc.as_str())).collect();
    let mut mark: HashMap<&str, (String, u64)> = HashMap::new();
    for set in &sets { let id = by[set[0].as_str()].to_owned(); for path in set { mark.insert(path.as_str(), (id.clone(), set.len() as u64)); } }
    events.iter().map(|event| mark.get(event.path.as_str()).cloned()).collect()
}
