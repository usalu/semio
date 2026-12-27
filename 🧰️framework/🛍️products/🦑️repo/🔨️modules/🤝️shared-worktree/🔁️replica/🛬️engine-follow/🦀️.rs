//! 🛬️ Applies the manifest to the worktree: a put is copied from its blob through a staged file and renamed over the target, a delete removes the file and the directories it empties, a link is recreated; a local file that differs from what the replica last wrote is kept under `lost/<hlc>/<path>` first.
//! @see ../⚙️engine/🧬️schema/🔣️.json

use semio_framework_replica_conflicts as conflicts;
use semio_framework_replica_engine_base::{absolute, executable_of, mtime_of, policy, wall, Error, Known, Settings};
use semio_framework_replica_journal::{faults::{Fault, Faults}, lineage::Lineage};
use semio_framework_replica_apply::durable::{Durability, TornLedger};
use partial::ApplyState;
use semio_framework_replica_tiers::{base_guard_verdict, incoming_fate, kept_clash_verdict, lineage_relation, BaseGuard, EchoRecord, Relation, REBASELINE_FILE};
use semio_framework_replica_boundary::{case::{case_rename_plan, fold_path, rename_case}, hash::hash_file, policy::local_only_path};
use semio_framework_replica_apply::merge::{merge_text, Outcome as Merged};
use semio_framework_replica_journal::{blob::{self, blob_path, copy_verified, CopyOptions, Sync}, event::{Entry, Operation}};
use serde_json::{json, Value};
use semio_framework_replica_packgate::loose::loose_object_id;
use semio_framework_replica_packgate::{pack_parts, PACK_DIRECTORY};
use std::{collections::{BTreeMap, BTreeSet, HashMap, HashSet}, fs, io, path::{Path, PathBuf}};

use semio_framework_replica_apply::partial;
use partial::Staged;

#[path = "🔒️holds/🦀️.rs"]
pub mod holds;

#[path = "🧳️sets/🦀️.rs"]
pub mod sets;

/// 🧲️ What the apply of the manifest needs of a replica: its settings, what it knows of the worktree and the manifest, the bookkeeping of one apply turn, and the three steps only the engine can take (absorb a loose object, miss a blob, judge an edit after a rebaseline).
pub trait Follower {
    fn settings(&self) -> &Settings;
    fn files(&self) -> &BTreeMap<String, Known>;
    fn files_mut(&mut self) -> &mut BTreeMap<String, Known>;
    fn manifest(&self) -> &HashMap<String, Entry>;
    fn queue(&self) -> &BTreeSet<String>;
    fn dropped(&self) -> &HashMap<String, String>;
    fn bases(&self) -> &HashMap<String, String>;
    fn lineage(&self) -> &Lineage;
    fn receive_only(&self) -> bool;
    fn event_knows(&self, sha256: &str) -> bool;
    fn folded_events(&self) -> u64;
    fn apply_state(&self) -> &ApplyState;
    fn apply_state_mut(&mut self) -> &mut ApplyState;
    fn durability_mut(&mut self) -> &mut Durability;
    fn torn_mut(&mut self) -> &mut TornLedger;
    fn faults_mut(&mut self) -> &mut Faults;
    fn stuck_mut(&mut self) -> &mut HashMap<String, (String, &'static str)>;
    fn prestaged(&self) -> &HashMap<String, (String, PathBuf, u64)>;
    fn prestaged_mut(&mut self) -> &mut HashMap<String, (String, PathBuf, u64)>;
    fn echoes_mut(&mut self) -> &mut HashMap<String, EchoRecord>;
    fn sets(&self) -> &semio_framework_replica_engine_sets::Sets;
    fn sets_mut(&mut self) -> &mut semio_framework_replica_engine_sets::Sets;
    fn echo_held_mut(&mut self) -> &mut HashMap<String, String>;
    fn echo_restores(&self) -> &HashSet<String>;
    fn echo_restores_mut(&mut self) -> &mut HashSet<String>;
    fn kept_edits_mut(&mut self) -> &mut HashMap<String, u64>;
    fn kept_marks_mut(&mut self) -> &mut HashMap<String, (u64, Option<String>)>;
    fn twin_index(&self) -> &Option<(usize, u64, HashMap<String, String>)>;
    fn twin_index_mut(&mut self) -> &mut Option<(usize, u64, HashMap<String, String>)>;
    fn miss(&mut self, path: &str, hlc: &str, sha256: &str, now: u64);
    fn want_blob(&mut self, path: &str, sha256: &str);
    fn absorb_loose(&mut self, path: &str) -> bool;
    fn edited_after_rebaseline(&self, path: &str, target: &Path) -> bool;
}

/// 📝️ The replica knows `path` as the manifest row it holds now, applied at `mtime_ms` and seen at `seen_ms`.
fn learn(replica: &mut impl Follower, path: &str, mtime_ms: f64, seen_ms: Option<f64>, unverified: bool) {
    let entry = replica.manifest()[path].clone();
    replica.files_mut().insert(path.to_owned(), Known { entry, mtime_ms, seen_ms, unverified });
}

const STRUCTURAL: [&str; 7] = [".git", ".git/refs", ".git/refs/heads", ".git/refs/tags", ".git/objects", ".git/objects/pack", ".git/objects/info"];

/// 📋️ What one follow turn did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Followed { pub applied: u64, pub dropped: u64, pub kept: u64, pub held: u64, pub more: bool }

/// ⏱️ How much one follow turn may do before it hands the thread back: at most `paths` paths and `slice` of wall time, and none once `stop` answers true; `room` answers whether the volume has room for a write of that many bytes, a put that finds no room stays queued (counted as `held`) while smaller ones and deletions go on.
pub struct Budget<'a> { pub paths: usize, pub slice: Option<std::time::Duration>, pub stop: &'a dyn Fn() -> bool, pub room: &'a dyn Fn(u64) -> bool }

impl Budget<'static> {
    pub fn unbounded() -> Self { Self { paths: usize::MAX, slice: None, stop: &|| false, room: &|_| true } }
}

/// 🧾️ How one path was settled.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Step { Skipped, Applied, Kept }

/// 🧹️ Removes the empty directories above a deleted path, never the structural ones of git nor local-only ones.
pub fn prune(worktree: &Path, path: &str) {
    let mut relative = path.rsplit_once('/').map(|(parent, _)| parent.to_owned());
    while let Some(directory) = relative {
        if STRUCTURAL.contains(&directory.as_str()) || local_only_path(&directory) || fs::remove_dir(absolute(worktree, &directory)).is_err() { return; }
        relative = directory.rsplit_once('/').map(|(parent, _)| parent.to_owned());
    }
}

fn differs(target: &Path, known: Option<&Known>) -> bool { differs_within(target, known, u64::MAX) }

/// 🔎️ `differs` that answers "may differ" instead of hashing a file longer than `cap`: the caller then reads it in slices.
fn differs_within(target: &Path, known: Option<&Known>, cap: u64) -> bool {
    let Some(known) = known else { return true };
    let Ok(meta) = fs::symlink_metadata(target) else { return !matches!(known.entry.operation, Operation::Delete) };
    match &known.entry.operation {
        Operation::Delete => true,
        Operation::Link { target: link } => !meta.file_type().is_symlink() || fs::read_link(target).map_or(true, |read| read.to_string_lossy() != *link),
        Operation::Put { sha256, bytes, .. } => {
            if !meta.is_file() || meta.len() != *bytes { return true; }
            if mtime_of(&meta) == known.mtime_ms && !known.seen_ms.is_none_or(|seen| seen - known.mtime_ms < policy("racyMilliseconds") as f64) { return false; }
            if meta.len() > cap { return true; }
            hash_file(target).map_or(true, |hashed| hashed.sha256 != *sha256)
        }
    }
}

static LOST_POLICY: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../🗃️lost-layout/🧬️schema/🔣️.json")).expect("lost layout schema")["definitions"]["Policy"]["const"].clone());

/// 🗃️ Where the replica keeps the bytes it set aside for `path` and the loss caused by `hlc`, relative to `.cache/f/lost`: the folder `<ms>-<digest>` and the file name cut to its last characters, so the depth of the source never reaches the location (twin of `lostLocationV1`).
/// @see ../🗃️lost-layout/🧬️schema/🔣️.json
pub fn lost_location(hlc: &str, path: &str) -> (String, String) {
    let policy = &*LOST_POLICY;
    let first = hlc.split('-').next().unwrap_or_default();
    let ms = if first.len() == 13 && first.bytes().all(|byte| byte.is_ascii_digit()) { first } else { policy["zeroMilliseconds"].as_str().unwrap_or("0000000000000") };
    let digest = semio_framework_hash::sha256_hex(format!("{hlc}\n{path}").as_bytes());
    let base = path.rsplit('/').next().unwrap_or(path);
    let manifest = policy["manifestName"].as_str().unwrap_or(".lost.json");
    let named = if base == manifest { format!("{}{base}", policy["reservedPrefix"].as_str().unwrap_or("_")) } else { base.to_owned() };
    let chars: Vec<char> = named.chars().collect();
    let keep = policy["maximumNameCharacters"].as_u64().unwrap_or(80) as usize;
    let name: String = chars[chars.len().saturating_sub(keep)..].iter().collect();
    (format!("{ms}-{}", &digest[..policy["digestCharacters"].as_u64().unwrap_or(12) as usize]), name)
}

/// 🗃️ The file under `.cache/f/lost` that keeps the bytes of `path` for the loss caused by `hlc`.
pub fn lost_copy(worktree: &Path, hlc: &str, path: &str) -> PathBuf {
    let (folder, name) = lost_location(hlc, path);
    worktree.join(".cache").join("f").join("lost").join(folder).join(name)
}

/// 🧾️ Writes the manifest of the folder of a kept file: the original path, the hlc, its origin, the name and the size and digest of the kept bytes; a failing write never fails the keep.
fn write_lost_manifest(copy: &Path, hlc: &str, path: &str) {
    let Some(folder) = copy.parent() else { return };
    let kept = hash_file(copy).ok();
    let manifest = json!({"version": 1, "path": path, "hlc": hlc, "origin": hlc.splitn(3, '-').nth(2).unwrap_or_default(), "name": copy.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(), "bytes": kept.as_ref().map_or(0, |hashed| hashed.bytes), "sha256": kept.map(|hashed| hashed.sha256).unwrap_or_default()});
    let _ = fs::write(folder.join(LOST_POLICY["manifestName"].as_str().unwrap_or(".lost.json")), format!("{manifest}\n"));
}

pub fn keep_lost(replica: &impl Follower, path: &str, target: &Path, hlc: &str) -> Result<(), Error> {
    replica.settings().mutate("lost", || Ok(keep_copy(replica, path, target, hlc)?))
}

fn keep_copy(replica: &impl Follower, path: &str, target: &Path, hlc: &str) -> io::Result<()> {
    let copy = lost_copy(&replica.settings().worktree, hlc, path);
    if let Some(parent) = copy.parent() { fs::create_dir_all(parent)?; }
    let meta = fs::symlink_metadata(target)?;
    if meta.file_type().is_symlink() { fs::write(&copy, fs::read_link(target)?.to_string_lossy().as_bytes())?; write_lost_manifest(&copy, hlc, path); return Ok(()); }
    let _ = fs::remove_file(&copy);
    fs::copy(target, &copy)?;
    if fs::metadata(&copy)?.len() != meta.len() { let _ = fs::remove_file(&copy); return Err(io::Error::other("the copy under lost is not as long as the file")); }
    write_lost_manifest(&copy, hlc, path);
    Ok(())
}

/// ⚔️ Removes the older files and links that stand where the directories of an incoming path must be: the newest entry of a file/directory clash wins on every machine, and the loser keeps its bytes under `lost` when it was edited locally.
fn retire_blockers(replica: &mut impl Follower, path: &str, hlc: &str) -> Result<bool, Error> {
    let mut retired = false;
    let mut cut = path.len();
    while let Some(at) = path[..cut].rfind('/') {
        cut = at;
        let ancestor = &path[..at];
        let target = absolute(&replica.settings().worktree, ancestor);
        let blocks = fs::symlink_metadata(&target).is_ok_and(|meta| !meta.is_dir());
        let older = replica.manifest().get(ancestor).is_some_and(|entry| entry.hlc.as_str() < hlc);
        if !blocks || !older { continue; }
        let known = replica.files().get(ancestor).cloned();
        if differs(&target, known.as_ref()) { keep_lost(replica, ancestor, &target, hlc)?; }
        replica.settings().mutate("remove", || Ok(fs::remove_file(&target)?))?;
        retired = true;
    }
    Ok(retired)
}

fn token(replica: &impl Follower, path: &str) -> String { format!("{}-{:x}", std::process::id(), wall(replica.settings()) ^ (path.len() as u64) << 40) }

/// 🛡️ Keeps the local edit over the inbound entry: the entry becomes the known state with an unknown stamp, so that the next publish hashes the file, finds it different and publishes it on top.
fn keep_local(replica: &mut impl Follower, path: &str) -> Result<Step, Error> {
    let kept = fs::symlink_metadata(absolute(&replica.settings().worktree, path)).ok().filter(|meta| meta.is_file()).map(|meta| mtime_of(&meta) as u64);
    let head = replica.manifest().get(path).and_then(|entry| match &entry.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None });
    let applied: Option<Option<String>> = match replica.files().get(path) {
        None => Some(None),
        Some(known) => match &known.entry.operation { Operation::Delete => Some(None), Operation::Put { sha256, .. } if !known.unverified => Some(Some(sha256.clone())), _ => None },
    };
    if let Some(mtime) = kept {
        replica.kept_edits_mut().insert(path.to_owned(), mtime);
        match applied { Some(base) => { replica.kept_marks_mut().insert(path.to_owned(), (mtime, base)); } None if replica.kept_marks_mut().get(path).is_some_and(|(held, _)| *held == mtime) => {} None => { replica.kept_marks_mut().remove(path); } }
    }
    learn(replica, path, 0.0, None, true);
    Ok(Step::Kept)
}

/// 🔀️ The line merge of the local edit with the inbound content over the content the replica last applied, or `None` when there is no such base or the sides clash.
/// Known defect (blocker `g1-server-1301`): an unverified row names a head that was never applied.
fn base_of(replica: &impl Follower, path: &str, known: Option<&Known>) -> Option<String> {
    match known { Some(Known { entry, .. }) => match &entry.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None }, None => replica.bases().get(path).cloned() }
}

fn merge_local(replica: &impl Follower, path: &str, target: &Path, known: Option<&Known>, sha256: &str, bytes: u64) -> Result<Option<Vec<u8>>, Error> {
    let Some(base_sha) = base_of(replica, path, known) else { return Ok(None) };
    let base_sha = &base_sha;
    let cap = replica.apply_state().limits.merge_bytes;
    let size = |file: Option<std::path::PathBuf>| file.and_then(|file| fs::metadata(file).ok()).map_or(u64::MAX, |meta| meta.len());
    if bytes > cap || size(Some(target.to_owned())) > cap || size(blob_path(&replica.settings().store, base_sha).ok()) > cap { return Ok(None); }
    let read = |sha: &str| blob_path(&replica.settings().store, sha).ok().and_then(|path| fs::read(path).ok());
    let (Some(base), Ok(ours), Some(theirs)) = (read(base_sha), fs::read(target), read(sha256)) else { return Ok(None) };
    if semio_framework_hash::sha256_hex(&base) != *base_sha { return Ok(None); }
    Ok(match merge_text(&base, &ours, &theirs) { Merged::Clean(merged) => Some(merged).filter(|merged| *merged != theirs), _ => None })
}

/// 🪡️ Writes the clean merge over the inbound content just installed; the merge becomes a local edit and publishes on top.
fn install_merged(replica: &mut impl Follower, path: &str, target: &Path, merged: &[u8], executable: bool, head: &str) -> Result<(), Error> {
    let staged = replica.settings().worktree.join(".cache").join("f").join("tmp").join(token(replica, &format!("{path}-merged")));
    { use std::io::Write; let mut file = fs::File::create(&staged)?; file.write_all(merged)?; file.sync_all()?; }
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&staged, fs::Permissions::from_mode(if !replica.settings().modeless && executable { 0o755 } else { 0o644 }))?; }
    if fs::rename(&staged, target).is_err() { let _ = fs::remove_file(&staged); return Ok(()); }
    if let Some(parent) = target.parent() { replica.durability_mut().note(parent); }
    if let Some(mtime) = fs::symlink_metadata(target).ok().map(|meta| mtime_of(&meta) as u64) { replica.kept_marks_mut().insert(path.to_owned(), (mtime, Some(head.to_owned()))); }
    learn(replica, path, 0.0, None, true);
    Ok(())
}

/// 🧳️ Whether this replica holds a complete pack other than the one of `stem`: the delete of a replaced pack waits until then, so a worker never loses the only pack it has before the replacing one is here.
pub fn replacement_held(replica: &impl Follower, stem: &str) -> bool {
    let own = format!("{PACK_DIRECTORY}{stem}.pack");
    replica.manifest().iter().any(|(name, entry)| name.starts_with(PACK_DIRECTORY) && name.ends_with(".pack") && *name != own && matches!(&entry.operation, Operation::Put { bytes, .. } if fs::symlink_metadata(absolute(&replica.settings().worktree, name)).is_ok_and(|meta| meta.len() == *bytes)))
}

/// 🧬️ Whether a path is content-addressed by its own name (a loose object or a file of a pack): bytes that differ from the head are a damaged or partial copy, never a local edit, so nothing is merged or kept under `lost/`.
pub fn addressed(path: &str) -> bool { loose_object_id(path).is_some() || (path.starts_with(PACK_DIRECTORY) && pack_parts(path).is_some_and(|(stem, _)| stem.starts_with("pack-"))) }

/// ⚖️ Takes the queued resolution commands and resolves each conflict (event `conflict-resolved`), twin of `tendResolutionsV1`: on a converged record `keep-local` copies the bytes kept under `lost/` back over the file (it publishes as a new put on the head) and `take-theirs` closes the record; on a held record `keep-local` learns the head over the local file and `take-theirs` keeps the local bytes under `lost/` and installs the head; `merge` leaves a clashing conflict open. Returns how many were closed.
pub fn tend_resolutions(replica: &mut impl Follower) -> Result<usize, Error> {
    let worktree = replica.settings().worktree.clone();
    let mut closed = 0;
    for (path, choice) in holds::take_resolutions(&worktree) {
        let Some(open) = holds::open_conflicts(&worktree).get(&path).cloned() else { continue };
        let hlc = open["hlc"].as_str().unwrap_or_default().to_owned();
        let sha256 = open["sha256"].as_str().unwrap_or_default().to_owned();
        let held = open["held"] == json!(true);
        let target = absolute(&worktree, &path);
        let head = replica.manifest().get(&path).cloned();
        let copy = lost_copy(&worktree, &hlc, &path);
        let done = if !held {
            match choice.as_str() {
                "keep-local" if copy.exists() => { if let Some(parent) = target.parent() { fs::create_dir_all(parent)?; } fs::copy(&copy, &target).is_ok() }
                "take-theirs" => true,
                _ => false,
            }
        } else if head.as_ref().is_some_and(|entry| entry.hlc == hlc && matches!(entry.operation, Operation::Put { .. })) {
            match choice.as_str() {
                "keep-local" => { keep_local(replica, &path)?; true }
                "take-theirs" => {
                    if fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_file()) { keep_lost(replica, &path, &target, &hlc)?; }
                    if let Some(parent) = target.parent() { fs::create_dir_all(parent)?; }
                    let installed = fs::copy(blob_path(&replica.settings().store, &sha256)?, &target).is_ok();
                    if installed { let meta = fs::symlink_metadata(&target)?; let seen = Some(wall(replica.settings()) as f64); learn(replica, &path, mtime_of(&meta), seen, false); }
                    installed
                }
                _ => false,
            }
        } else { false };
        if done {
            holds::append_conflict_event(&worktree, "conflict-resolved", &path, &hlc, &sha256, open["base"].as_str(), open["local"].as_str(), open["reason"].as_str().unwrap_or("diverged"), held, None, Some(choice.as_str()), wall(replica.settings()))?;
            closed += 1;
        }
    }
    Ok(closed)
}

/// 🧱️ Keeps the inbound content that cannot be merged with the local edit: its bytes under `lost/<ms>-<digest>/<name>`. The conflict ledger is written once by the publish of the kept edit, which knows the outcome (`record_conflict`).
/// @see ../📣️conflicts/🦀️.rs
fn hold_back(replica: &impl Follower, path: &str, hlc: &str, sha256: &str) -> Result<(), Error> {
    let copy = lost_copy(&replica.settings().worktree, hlc, path);
    if let Some(parent) = copy.parent() { fs::create_dir_all(parent)?; }
    let _ = fs::remove_file(&copy);
    fs::copy(blob_path(&replica.settings().store, sha256)?, &copy)?;
    write_lost_manifest(&copy, hlc, path);
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&copy, fs::Permissions::from_mode(0o644))?; }
    Ok(())
}

/// 🗑️ Records that an inbound edit meets a local delete of the content it was based on: the edit is newer and wins, the deleted bytes are the loser and the deleted hash is the base; the deleted bytes come from the store blob and a blob that is gone leaves nothing to record.
/// @see ../📣️conflicts/🦀️.rs
fn delete_loss(replica: &impl Follower, path: &str, hlc: &str, sha256: &str, known_sha: &str, known_bytes: u64) -> Result<(), Error> {
    let settings = replica.settings();
    let Ok(blob) = blob_path(&settings.store, known_sha) else { return Ok(()) };
    if !blob.is_file() { return Ok(()); }
    let home = conflicts::Home { directory: settings.worktree.join(".cache").join("f"), store: settings.store.clone(), origin: settings.origin.clone(), now: settings.now.clone() };
    let winner = hlc.rsplit('-').next().unwrap_or_default();
    let input = conflicts::Input { path, loser_origin: &settings.origin, loser_sha256: known_sha, loser_bytes: known_bytes, winner_origin: winner, winner_hlc: hlc, winner_operation: conflicts::WinnerOperation::Put, winner_sha256: Some(sha256), base_sha256: Some(known_sha), reason: conflicts::Reason::Clash, losing: conflicts::Losing::File(&blob) };
    conflicts::record_conflict(&home, &input).map(|_| ()).map_err(|error| Error::Io(io::Error::other(error.to_string())))
}

/// 🚧️ Notes that the entry of `path` cannot be applied now: the path stays queued, every other path goes on.
pub fn fault(replica: &mut impl Follower, kind: &'static str, path: &str, hlc: &str, reason: &str) {
    let now = wall(replica.settings());
    let origin = hlc.rsplit('-').next().unwrap_or_default().to_owned();
    replica.faults_mut().note(Fault { kind, origin, path: Some(path.to_owned()), segment: None, byte: None, event: Some(hlc.to_owned()), reason: reason.to_owned(), since_ms: now, last_ms: now, count: 0 }, now);
}

/// 📚️ Whether the bytes of the regular file at `target` are a version of `path` the fleet published: the lineage of the path knows the hash, or a blob of that hash is in the store. Such bytes carry no unpublished work, whatever their modification time says (schema `BaseGuardCase` `published`).
pub fn holds_published_bytes(target: &Path, store: &Path, lineage: &Lineage, path: &str) -> bool {
    if !fs::symlink_metadata(target).is_ok_and(|meta| meta.is_file()) { return false; }
    hash_file(target).is_ok_and(|hashed| lineage.knows(path, &hashed.sha256) || blob_path(store, &hashed.sha256).is_ok_and(|blob| blob.exists()))
}

/// 📐️ Where known content stands against the digest this replica applied (schema `KeptClashCase`): `ahead` when the chain of the path puts it after the applied version (never applied here, a replay), `behind` when it is older or only known elsewhere (a person's undo wins), `unknown` for new content.
/// @see ../🎣️tiers/🧬️schema/🔣️.json `KeptClashCase`
pub fn content_standing(replica: &impl Follower, path: &str, content: &str, applied: Option<&str>, known_elsewhere: bool) -> &'static str {
    let chain = replica.lineage().chain(path);
    let position = |sha: &str| chain.iter().position(|each| each == sha);
    match (position(content), applied.and_then(position)) {
        (Some(one), Some(two)) => if one > two { "ahead" } else { "behind" },
        (Some(_), None) => "behind",
        (None, _) => if known_elsewhere { "behind" } else { "unknown" },
    }
}

/// 📣️ Records the file this replica is about to replace by the inbound head (the old copy of the path or a file older than the head): the bytes are a verified blob in the store and the record is in the ledger before anything is replaced, a ledger that cannot take it stops the replacement and the path stays queued.
/// @see ../📣️conflicts/🦀️.rs
fn record_replaced(replica: &impl Follower, path: &str, target: &Path, hlc: &str, sha256: Option<&str>, applied: Option<&str>) -> Result<(), Error> {
    let settings = replica.settings();
    let Ok(local) = hash_file(target) else { return Ok(()) };
    if Some(local.sha256.as_str()) == sha256 { return Ok(()); }
    let home = conflicts::Home { directory: settings.worktree.join(".cache").join("f"), store: settings.store.clone(), origin: settings.origin.clone(), now: settings.now.clone() };
    let winner = hlc.rsplit('-').next().unwrap_or_default();
    let input = conflicts::Input { path, loser_origin: &settings.origin, loser_sha256: &local.sha256, loser_bytes: local.bytes, winner_origin: winner, winner_hlc: hlc, winner_operation: if sha256.is_some() { conflicts::WinnerOperation::Put } else { conflicts::WinnerOperation::Delete }, winner_sha256: sha256, base_sha256: applied, reason: conflicts::Reason::StaleFile, losing: conflicts::Losing::File(target) };
    conflicts::record_conflict(&home, &input).map(|_| ()).map_err(|error| Error::Io(io::Error::other(error.to_string())))
}

/// 🛡️ Whether the inbound put of `incoming` may replace the local file at `target` that differs from the `applied` row (the base-content guard, schema `BaseGuardCase`, the TypeScript `replacesLocalV1`): its bytes are published ones, or `stale_tree` declares the file the stale tree of a receive-only restart. Any other content is a local edit and conflicts: age decides nothing.
pub fn replaces_local(replica: &impl Follower, path: &str, target: &Path, incoming: &str, applied: Option<&str>, stale_tree: bool) -> bool {
    let Some(local) = fs::symlink_metadata(target).ok().filter(|meta| meta.is_file()).and_then(|_| hash_file(target).ok()).map(|hashed| hashed.sha256) else { return false };
    if unpublished(replica, &local, applied) { return false; }
    let published = holds_published_bytes(target, &replica.settings().store, replica.lineage(), path) && (applied.is_some() || replica.event_knows(&local)) && applied.is_none_or(|applied| kept_clash_verdict("conflict", "differs", content_standing(replica, path, &local, Some(applied), false), false, false, "on-top") == "replay");
    matches!(base_guard_verdict(Some(&local), applied, None, Some(incoming), Relation::Behind, published, stale_tree), BaseGuard::Apply | BaseGuard::SetBack)
}

/// 🛟️ Whether local bytes are work that only this machine holds: not the content it applied and in no journal (a stored blob alone is not a publication), while no rebaseline ordered by a person or a lift is in force.
fn unpublished(replica: &impl Follower, local: &str, applied: Option<&str>) -> bool { applied != Some(local) && !replica.event_knows(local) && !absolute(&replica.settings().worktree, REBASELINE_FILE).exists() }

/// 🕰️ Records an inbound put whose author never saw the version this replica applied (row 4 of `BaseGuardCase`, twin of `staleWriterV1`): the chain the lineage kept puts the applied version after the base of the put, so the unedited local bytes are kept under `lost/` and a `conflict-detected` event of reason `stale-base` names them; the head is applied after it, a resolve verb can republish the kept bytes.
fn dropping_put(replica: &mut impl Follower, path: &str, hlc: &str, sha256: &str, target: &Path, known: Option<&Known>) {
    let Some(Known { entry: Entry { operation: Operation::Put { sha256: applied, .. }, hlc: head_hlc, .. }, .. }) = known else { return };
    let origin = |stamp: &str| stamp.splitn(3, '-').nth(2).map(str::to_owned);
    if applied == sha256 || replica.bases().contains_key(path) || origin(head_hlc) == origin(hlc) || path.starts_with(".git/") || path.starts_with(".cache/") || path.ends_with("Cargo.lock") || !fs::symlink_metadata(target).is_ok_and(|meta| meta.is_file()) || differs(target, known) { return; }
    let read = |sha: &str| blob_path(&replica.settings().store, sha).ok().filter(|file| fs::metadata(file).is_ok_and(|meta| meta.len() <= 2 * 1024 * 1024)).and_then(|file| fs::read_to_string(file).ok());
    let chain = replica.lineage().chain(path);
    let previous = match chain.iter().position(|content| content == applied) { Some(at) => at.checked_sub(1), None => chain.len().checked_sub(1) };
    let Some(before) = previous.and_then(|at| read(&chain[at])) else { return };
    let (Some(head), Some(incoming)) = (read(applied), read(sha256)) else { return };
    if semio_framework_replica_tiers::dropped_lines(&before, &head, &incoming) == 0 || keep_lost(replica, path, target, hlc).is_err() { return; }
    let _ = holds::append_conflict_event(&replica.settings().worktree, "conflict-detected", path, hlc, sha256, None, Some(applied), "dropped-lines", false, None, None, wall(replica.settings()));
}

fn stale_writer(replica: &mut impl Follower, path: &str, hlc: &str, sha256: &str, target: &Path, known: Option<&Known>) {
    let Some(Known { entry: Entry { operation: Operation::Put { sha256: applied, .. }, .. }, .. }) = known else { return };
    if applied == sha256 || !fs::symlink_metadata(target).is_ok_and(|meta| meta.is_file()) || differs(target, known) { return; }
    let Some(base) = replica.bases().get(path).cloned() else { return };
    if lineage_relation(&replica.lineage().chain(path), Some(applied), Some(&base)) != Relation::Ahead { return; }
    if keep_lost(replica, path, target, hlc).is_err() { return; }
    let now = wall(replica.settings());
    let _ = holds::append_conflict_event(&replica.settings().worktree, "conflict-detected", path, hlc, sha256, Some(&base), Some(applied), "stale-base", false, None, None, now);
}

/// ⏱️ How long the directory listings of the spelling check stay valid: one burst of applies reads each directory once instead of once per file (a loose-object directory of 2600 entries was listed again for each of them).
const LISTED_MILLISECONDS: u128 = 1000;

type Listed = (HashSet<String>, HashSet<String>);

thread_local! { static LISTED: std::cell::RefCell<(Option<std::time::Instant>, HashMap<PathBuf, Listed>)> = std::cell::RefCell::new((None, HashMap::new())); }

/// 🔠️ Whether the disk has no other spelling of any component of `path` than the one asked for, decided from the cached listing of each directory on the way (a component listed exactly goes on, a component whose fold nothing lists ends the walk, both exactly like `case_rename_plan`); only a component listed under another spelling needs the full plan.
fn spelling_settled(root: &Path, path: &str) -> bool {
    LISTED.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.0.is_none_or(|since| since.elapsed().as_millis() >= LISTED_MILLISECONDS) || cache.1.len() > 4096 { cache.1.clear(); cache.0 = Some(std::time::Instant::now()); }
        let mut directory = root.to_path_buf();
        for component in path.split('/') {
            let listed = cache.1.entry(directory.clone()).or_insert_with(|| {
                let names: HashSet<String> = fs::read_dir(&directory).map(|entries| entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).collect()).unwrap_or_default();
                let folds = names.iter().map(|name| fold_path(name)).collect();
                (names, folds)
            });
            if listed.0.contains(component) { directory.push(component); continue; }
            return !listed.1.contains(&fold_path(component));
        }
        true
    })
}

/// 🔠️ Notes that the apply created the file `path`, so the cached listings of its directories know it.
fn spelling_added(root: &Path, path: &str) {
    LISTED.with(|cache| {
        let mut cache = cache.borrow_mut();
        let mut directory = root.to_path_buf();
        for component in path.split('/') {
            if let Some(listed) = cache.1.get_mut(&directory) { listed.1.insert(fold_path(component)); listed.0.insert(component.to_owned()); }
            directory.push(component);
        }
    });
}

/// 🔠️ Makes the disk spell the directories and the file of a put the way the head does (twin of `alignSpellingV1`): a component held under another spelling of its fold is renamed, a directory in one step with its subtree, unless a live path of the store still has the old spelling.
fn align_spelling(replica: &impl Follower, path: &str) {
    let root = &replica.settings().worktree;
    if spelling_settled(root, path) { return; }
    let listing = |directory: &str| fs::read_dir(directory.split('/').filter(|part| !part.is_empty()).fold(root.to_path_buf(), |at, part| at.join(part))).map(|entries| entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).collect()).unwrap_or_default();
    let plan = case_rename_plan(path, &listing);
    if plan.is_empty() || plan.iter().any(|step| semio_framework_replica_boundary::normalize::nfc(&step.from) != step.from) { return; }
    let held = |old: &str| replica.manifest().iter().any(|(name, entry)| !matches!(entry.operation, Operation::Delete) && (name == old || name.starts_with(&format!("{old}/"))));
    if plan.iter().any(|step| held(&if step.directory.is_empty() { step.from.clone() } else { format!("{}/{}", step.directory, step.from) })) { return; }
    let _ = rename_case(root, path);
    LISTED.with(|cache| cache.borrow_mut().1.clear());
}

/// 🪶️ Whether the incoming put carries the content, size and mode the replica already applied at `path` and the file on disk still is that applied version (stamp, else a local hash): the row settles at the new head from the register and the disk alone, so the blob is neither read from the store nor written again (g1-m13 2026-12-20: 120k republished unchanged files cost a store read, a flushed copy and a rename each, 5 to 10 paths a second over NFS).
fn settles_unchanged(replica: &impl Follower, target: &Path, known: Option<&Known>, sha256: &str, bytes: u64, executable: bool) -> bool {
    let Some(known) = known else { return false };
    let Operation::Put { sha256: held, bytes: held_bytes, executable: held_executable } = &known.entry.operation else { return false };
    if held != sha256 || *held_bytes != bytes { return false; }
    let Ok(meta) = fs::symlink_metadata(target) else { return false };
    meta.is_file() && (replica.settings().modeless || (*held_executable == executable && executable_of(&meta) == executable)) && !differs_within(target, Some(known), replica.apply_state().limits.chunk_bytes)
}

pub fn put(replica: &mut impl Follower, path: &str, hlc: &str, sha256: &str, bytes: u64, executable: bool, budget: &Budget) -> Result<Step, Error> {
    align_spelling(replica, path);
    let target = absolute(&replica.settings().worktree, path);
    let known = replica.files().get(path).cloned();
    if fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_dir()) { return Ok(Step::Skipped); }
    if fs::symlink_metadata(&target).is_err() {
        if replica.absorb_loose(path) { return Ok(Step::Applied); }
        if let Some(Known { entry: Entry { operation: Operation::Put { sha256: held, bytes: held_bytes, .. }, .. }, .. }) = &known {
            if held == sha256 { return keep_local(replica, path); }
            delete_loss(replica, path, hlc, sha256, held, *held_bytes)?;
        }
    }
    let restoring = replica.echo_restores().contains(path);
    if !restoring && settles_unchanged(replica, &target, known.as_ref(), sha256, bytes, executable) {
        let meta = fs::symlink_metadata(&target)?;
        { let seen = Some(wall(replica.settings()) as f64); learn(replica, path, mtime_of(&meta), seen, false); }
        note_echo(replica, path, known.as_ref(), sha256, false);
        return Ok(Step::Applied);
    }
    if restoring && fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_file()) && hash_file(&target).is_ok_and(|local| local.sha256 != sha256) { keep_lost(replica, path, &target, hlc)?; }
    if !restoring { stale_writer(replica, path, hlc, sha256, &target, known.as_ref()); dropping_put(replica, path, hlc, sha256, &target, known.as_ref()); }
    let mut merged: Option<Vec<u8>> = None;
    if !restoring && fs::symlink_metadata(&target).is_ok() && differs_within(&target, known.as_ref(), replica.apply_state().limits.chunk_bytes) {
        let local = fs::symlink_metadata(&target).ok().filter(|meta| meta.is_file() && (meta.len() == bytes || (known.is_none() && replica.bases().contains_key(path)))).map(|meta| meta.len());
        let digest = match local { Some(length) => match partial::digest(replica.apply_state_mut(), &target, length, budget.stop)? { Some(digest) => Some(digest), None => { replica.stuck_mut().insert(path.to_owned(), (hlc.to_owned(), "verifying")); return Ok(Step::Skipped); } }, None => None };
        let same = local == Some(bytes) && digest.as_deref() == Some(sha256);
        let is_base = known.is_none() && replica.bases().get(path).is_some_and(|base| digest.as_ref().is_some_and(|digest| digest == base || replica.lineage().knows(path, digest)));
        if same && fs::symlink_metadata(&target).is_ok_and(|meta| replica.settings().modeless || executable_of(&meta) == executable) {
            let meta = fs::symlink_metadata(&target)?;
            { let seen = Some(wall(replica.settings()) as f64); learn(replica, path, mtime_of(&meta), seen, false); }
            return Ok(Step::Applied);
        }
        let object = addressed(path);
        let applied = known.as_ref().and_then(|held| match &held.entry.operation { Operation::Put { sha256: held_sha, .. } => Some(held_sha.clone()), _ => None });
        let older = !same && !is_base && !object && replaces_local(replica, path, &target, sha256, applied.as_deref(), replica.receive_only() && !replica.edited_after_rebaseline(path, &target));
        let fate = incoming_fate(true, same, is_base || object, older);
        let local_bytes = fs::symlink_metadata(&target).map_or(0, |meta| meta.len());
        if (older || (!same && !is_base && !object)) && !(budget.room)(local_bytes.max(bytes)) { replica.stuck_mut().insert(path.to_owned(), (hlc.to_owned(), "no-room")); return Ok(Step::Skipped); }
        if fate == "lost-apply" || (fate == "apply" && !same && known.is_none() && is_base) { keep_lost(replica, path, &target, hlc)?; }
        if fate == "lost-apply" || (fate == "apply" && !same && !object && is_base) { record_replaced(replica, path, &target, hlc, Some(sha256), applied.as_deref())?; }
        if fate == "merge-or-hold" {
            let echo = known.as_ref().is_some_and(|held| matches!(&held.entry.operation, Operation::Put { sha256: held_sha, .. } if held_sha == sha256));
            if echo {
                if replica.receive_only() && hash_file(&target).is_ok_and(|hashed| unpublished(replica, &hashed.sha256, applied.as_deref())) { fault(replica, "unpublished-kept", path, hlc, sha256); }
                return keep_local(replica, path);
            }
            merged = merge_local(replica, path, &target, known.as_ref(), sha256, bytes)?;
            if merged.is_some() { keep_lost(replica, path, &target, hlc)?; }
            if merged.is_none() {
                if hash_file(&target).is_ok_and(|hashed| unpublished(replica, &hashed.sha256, applied.as_deref())) { fault(replica, "unpublished-kept", path, hlc, sha256); }
                if holds::holds_conflicts(&replica.settings().worktree) {
                    let local = hash_file(&target).map(|hashed| hashed.sha256).ok();
                    let base = base_of(replica, path, known.as_ref());
                    holds::append_conflict_event(&replica.settings().worktree, "conflict-detected", path, hlc, sha256, base.as_deref(), local.as_deref(), "diverged", true, None, None, wall(replica.settings()))?;
                    return Ok(Step::Kept);
                }
                hold_back(replica, path, hlc, sha256)?;
                return keep_local(replica, path);
            }
            keep_lost(replica, path, &target, hlc)?;
        }
    }
    if let Some(parent) = target.parent() { if fs::create_dir_all(parent).is_err() && !(retire_blockers(replica, path, hlc)? && fs::create_dir_all(parent).is_ok()) { return Ok(Step::Skipped); } }
    { let worktree = replica.settings().worktree.clone(); partial::sweep(replica.apply_state_mut(), &worktree); }
    let staged = replica.settings().worktree.join(".cache").join("f").join("tmp").join(token(replica, path));
    let blob = blob_path(&replica.settings().store, sha256)?;
    let prestaged = replica.prestaged().get(path).is_some_and(|(sha, file, length)| sha == sha256 && *length == bytes && fs::metadata(file).is_ok_and(|meta| meta.len() == bytes));
    if !prestaged && fs::metadata(&blob).is_err_and(|error| error.kind() == io::ErrorKind::NotFound) { fault(replica, "blob-missing", path, hlc, sha256); let now = wall(replica.settings()); replica.miss(path, hlc, sha256, now); return Ok(Step::Skipped); }
    let staged = if bytes > replica.apply_state().limits.chunk_bytes {
        let worktree = replica.settings().worktree.clone();
        match partial::advance(replica.apply_state_mut(), &worktree, &blob, sha256, bytes, budget.stop, budget.room)? {
            Staged::Ready(file) => file,
            Staged::More => { replica.stuck_mut().insert(path.to_owned(), (hlc.to_owned(), "copying")); return Ok(Step::Skipped); }
            Staged::NoRoom => { replica.stuck_mut().insert(path.to_owned(), (hlc.to_owned(), "no-room")); return Ok(Step::Skipped); }
            Staged::Corrupt => { fault(replica, "blob-corrupt", path, hlc, sha256); replica.want_blob(path, sha256); return Ok(Step::Skipped); }
        }
    } else {
        match replica.prestaged_mut().remove(path) {
            Some((sha, file, length)) if sha == sha256 && length == bytes && fs::metadata(&file).is_ok_and(|meta| meta.len() == bytes) => file,
            other => {
                if let Some((_, file, _)) = other { let _ = fs::remove_file(file); }
                let modelled = replica.apply_state().flush_model() > 0;
                if !replica.settings().mutate("stage", || Ok(copy_verified(&blob, &staged, sha256, &mut CopyOptions { sync: if modelled { Sync::No } else { Sync::Yes }, ..CopyOptions::plain(&|| false) })?))? { let _ = fs::remove_file(&staged); fault(replica, "blob-corrupt", path, hlc, sha256); replica.want_blob(path, sha256); return Ok(Step::Skipped); }
                if modelled { replica.apply_state_mut().charge_flush(1); }
                staged
            }
        }
    };
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&staged, fs::Permissions::from_mode(if !replica.settings().modeless && executable { 0o755 } else { 0o644 }))?; }
    if fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_dir()) { let _ = fs::remove_file(&staged); return Ok(Step::Skipped); }
    let renamed = replica.settings().mutate("install", || Ok(fs::rename(&staged, &target)))?;
    if let Err(error) = renamed { let _ = fs::remove_file(&staged); return if error.kind() == io::ErrorKind::PermissionDenied { Ok(Step::Skipped) } else { Err(error.into()) }; }
    if let Some(parent) = target.parent() { replica.durability_mut().note(parent); }
    spelling_added(&replica.settings().worktree, path);
    let meta = fs::symlink_metadata(&target)?;
    { let seen = Some(wall(replica.settings()) as f64); learn(replica, path, mtime_of(&meta), seen, false); }
    if let Some(bytes) = merged { install_merged(replica, path, &target, &bytes, executable, sha256)?; }
    note_echo(replica, path, known.as_ref(), sha256, restoring);
    Ok(Step::Applied)
}

/// 🧺️ The files of one batch are staged ahead (the count of staged rows is returned, so the apply loop stages the next batch when these are used up): the content of the next puts of the plan (small files, at most `stageBytes` in all) is copied into temporaries and flushed by a bounded pool of `stageWorkers` threads, so the flushes overlap; the rows themselves are still applied one by one in plan order (directory before file, delete before replace, a path twice), each renaming its own flushed temporary and being marked as settled only after the rename, so the register never claims more than the disk holds. A temporary that is never used is a leftover that the next start sweeps. The batch is sized from the measured cost: it doubles while a stage takes under a quarter of the slice and halves when it exceeds half of it.
pub fn stage_ahead(replica: &mut impl Follower, queue: &std::collections::VecDeque<String>, budget: &Budget, turn: std::time::Instant) -> usize {
    let workers = replica.apply_state().limits.stage_workers;
    if workers == 0 { return 0; }
    release_stale(replica, !(budget.room)(1));
    let (limit, held): (u64, u64) = (replica.apply_state().limits.stage_bytes, replica.prestaged().values().map(|row| row.2).sum());
    let want = if replica.apply_state_mut().batch == 0 { 32 } else { replica.apply_state_mut().batch };
    let directory = replica.settings().worktree.join(".cache").join("f").join("tmp");
    let _ = fs::create_dir_all(&directory);
    let mut items: Vec<(String, PathBuf, PathBuf, String, u64)> = Vec::new();
    let mut total = held;
    for path in queue.iter().take(want * 4) {
        if items.len() >= want || replica.prestaged().len() + items.len() >= replica.apply_state().limits.stage_rows { break; }
        if replica.prestaged().contains_key(path) || !replica.queue().contains(path) { continue; }
        let (sha256, bytes) = match replica.manifest().get(path) { Some(Entry { operation: Operation::Put { sha256, bytes, .. }, .. }) => (sha256.clone(), *bytes), _ => continue };
        if bytes == 0 || bytes > STAGE_FILE_BYTES || total + bytes > limit { continue; }
        if fs::symlink_metadata(absolute(&replica.settings().worktree, path)).is_ok_and(|meta| meta.len() == bytes) || !(budget.room)(bytes) { continue; }
        let Ok(blob) = blob_path(&replica.settings().store, &sha256) else { continue };
        replica.apply_state_mut().staged_serial += 1;
        items.push((path.clone(), blob, directory.join(format!("{}-s{:x}", std::process::id(), replica.apply_state_mut().staged_serial)), sha256, bytes));
        total += bytes;
    }
    if items.is_empty() { return 0; }
    let started = std::time::Instant::now();
    let (next, done, model) = (std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::new(Vec::new()), replica.apply_state().flush_model());
    std::thread::scope(|scope| {
        for _ in 0..workers.min(items.len()) {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((_, blob, staged, sha256, _)) = items.get(index) else { break };
                if matches!(copy_verified(blob, staged, sha256, &mut CopyOptions { sync: if model > 0 { Sync::No } else { Sync::Data }, ..CopyOptions::plain(&|| false) }), Ok(true)) {
                    done.lock().unwrap().push(index);
                } else { let _ = fs::remove_file(staged); }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    if model == 0 && !done.is_empty() && blob::barrier(&directory).is_err() { for index in done.drain(..) { let _ = fs::remove_file(&items[index].2); } }
    if model > 0 { replica.apply_state_mut().charge_flush(done.len().div_ceil(workers.min(items.len())) as u64); }
    let staged_rows = done.len();
    for index in done { let (path, _, staged, sha256, bytes) = items[index].clone(); replica.prestaged_mut().insert(path, (sha256, staged, bytes)); }
    let target = budget.slice.map_or(std::time::Duration::from_millis(250), |slice| slice / 2).max(std::time::Duration::from_millis(1));
    let cost = started.elapsed();
    replica.apply_state_mut().batch = if cost < target / 4 { (want * 2).min(2048) } else if cost > target / 2 { (want / 2).max(8) } else { want };
    let _ = turn;
    staged_rows
}

/// 🧹️ Removes at once the staged temporaries whose row changed, vanished or was settled before its turn, and all of them (`all`) when the room guard trips: their bytes are given back to the disk immediately and are staged again once there is room.
pub fn release_stale(replica: &mut impl Follower, all: bool) {
    if replica.prestaged().is_empty() { return; }
    let stale: Vec<String> = replica.prestaged().iter().filter(|(path, (sha, _, _))| all || !replica.queue().contains(*path) || !matches!(replica.manifest().get(*path).map(|entry| &entry.operation), Some(Operation::Put { sha256, .. }) if sha256 == sha)).map(|(path, _)| path.clone()).collect();
    for path in stale { if let Some((_, file, _)) = replica.prestaged_mut().remove(&path) { let _ = fs::remove_file(file); } }
}

/// 📏️ The largest file that is staged ahead.
const STAGE_FILE_BYTES: u64 = 4 << 20;

/// 🪞️ Notes what an apply replaced and applied, so that a local write of the replaced content inside the echo-revert window is held back; a restore clears the hold.
fn note_echo(replica: &mut impl Follower, path: &str, known: Option<&Known>, applied: &str, restoring: bool) {
    if restoring { replica.echoes_mut().remove(path); replica.echo_held_mut().remove(path); replica.echo_restores_mut().remove(path); return; }
    match known.map(|held| &held.entry.operation) {
        Some(Operation::Put { sha256, .. }) if sha256 != applied => { let at_ms = wall(replica.settings()); let stamp_ms = fs::metadata(absolute(&replica.settings().worktree, path)).map(|meta| mtime_of(&meta) as u64).unwrap_or(at_ms); replica.echoes_mut().insert(path.to_owned(), EchoRecord { replaced: sha256.clone(), applied: applied.to_owned(), at_ms, stamp_ms }); }
        _ => { replica.echoes_mut().remove(path); }
    }
}

pub fn link(replica: &mut impl Follower, path: &str, text: &str) -> Result<Step, Error> {
    let target = absolute(&replica.settings().worktree, path);
    let known = replica.files().get(path).cloned();
    if fs::symlink_metadata(&target).is_ok() {
        if differs(&target, known.as_ref()) { return keep_local(replica, path); }
        replica.settings().mutate("remove", || Ok(fs::remove_file(&target)?))?;
    }
    let hlc = replica.manifest()[path].hlc.clone();
    if let Some(parent) = target.parent() { if fs::create_dir_all(parent).is_err() && !(retire_blockers(replica, path, &hlc)? && fs::create_dir_all(parent).is_ok()) { return Ok(Step::Skipped); } }
    #[cfg(unix)]
    std::os::unix::fs::symlink(text, &target)?;
    #[cfg(unix)]
    if let Some(parent) = target.parent() { replica.durability_mut().note(parent); }
    #[cfg(not(unix))]
    return Ok(Step::Skipped);
    let meta = fs::symlink_metadata(&target)?;
    { let seen = Some(wall(replica.settings()) as f64); learn(replica, path, mtime_of(&meta), seen, false); }
    Ok(Step::Applied)
}

/// 👯️ The live manifest row that names the same file as `path` under another spelling (case or NFC, found by the fold index that is built once per change of the manifest, not per delete) when both spellings resolve to one file on this disk (same device and inode where the platform tells, else both existing): a delete head for a spelling that was renamed must never unlink the file of the live one.
pub fn live_twin(replica: &mut impl Follower, path: &str, target: &Path, meta: &fs::Metadata) -> Option<String> {
    let key = (replica.manifest().len(), replica.folded_events());
    if !replica.twin_index().as_ref().is_some_and(|(len, folded, _)| (*len, *folded) == key) {
        let mut index: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        for (name, entry) in replica.manifest() { if !matches!(entry.operation, Operation::Delete) { index.entry(fold_path(name)).or_insert_with(|| name.clone()); } }
        *replica.twin_index_mut() = Some((key.0, key.1, index));
    }
    let twin = replica.twin_index().as_ref()?.2.get(&fold_path(path)).filter(|twin| twin.as_str() != path)?.clone();
    let other = fs::symlink_metadata(absolute(&replica.settings().worktree, &twin)).ok()?;
    let _ = target;
    #[cfg(unix)]
    { use std::os::unix::fs::MetadataExt; return (other.dev() == meta.dev() && other.ino() == meta.ino()).then_some(twin); }
    #[cfg(not(unix))]
    { let _ = (&other, meta); Some(twin) }
}

/// 🪦️ Applies an inbound delete: a local edit stays and publishes on top (`keep_local`), except the stale tree a receive-only restart replaces, whose bytes are kept under `lost/<hlc>/<path>` before the delete applies, so the lift never republishes a file the fleet deleted.
pub fn remove(replica: &mut impl Follower, path: &str) -> Result<Step, Error> {
    let target = absolute(&replica.settings().worktree, path);
    let known = replica.files().get(path).cloned();
    if let Ok(meta) = fs::symlink_metadata(&target) {
        if meta.is_dir() { return Ok(Step::Skipped); }
        if let Some(twin) = live_twin(replica, path, &target, &meta) { let _ = twin; replica.files_mut().remove(path); return Ok(Step::Applied); }
        let is_base = known.is_none() && replica.bases().get(path).is_some_and(|base| hash_file(&target).is_ok_and(|hashed| hashed.sha256 == *base || replica.lineage().knows(path, &hashed.sha256)));
        if !is_base && differs(&target, known.as_ref()) {
            if !replica.receive_only() || replica.edited_after_rebaseline(path, &target) { return keep_local(replica, path); }
            if hash_file(&target).is_ok_and(|hashed| unpublished(replica, &hashed.sha256, None)) {
                let hlc = replica.manifest().get(path).map(|entry| entry.hlc.clone()).unwrap_or_default();
                fault(replica, "unpublished-kept", path, &hlc, "");
                return keep_local(replica, path);
            }
            let hlc = replica.manifest().get(path).map(|entry| entry.hlc.clone()).unwrap_or_default();
            if hash_file(&target).is_ok_and(|hashed| !replica.event_knows(&hashed.sha256)) { record_replaced(replica, path, &target, &hlc, None, None)?; }
            keep_lost(replica, path, &target, &hlc)?;
        }
        replica.settings().mutate("remove", || Ok(fs::remove_file(&target)?))?;
        if let Some(parent) = target.parent() { replica.durability_mut().note(parent); }
        prune(&replica.settings().worktree, path);
    }
    learn(replica, path, 0.0, None, true);
    Ok(Step::Applied)
}

/// 🩹️ Re-applies the recorded put `(sha256, bytes)` of `path` from the store over a file that turned into NUL bytes of that size: the blob is copied verified and fsynced, renamed over the file and noted for the barrier, the known row takes the new modification time and the restore is counted for the bilingual finding. A missing or corrupt blob or a refused rename gives `false`: nothing is published and the next round tries again.
pub fn restore_torn(replica: &mut impl Follower, path: &str, sha256: &str, bytes: u64, executable: bool) -> Result<bool, Error> {
    let target = absolute(&replica.settings().worktree, path);
    let staged = replica.settings().worktree.join(".cache").join("f").join("tmp").join(token(replica, &format!("{path}-torn")));
    if let Some(parent) = staged.parent() { fs::create_dir_all(parent)?; }
    let blob = blob_path(&replica.settings().store, sha256)?;
    if !matches!(copy_verified(&blob, &staged, sha256, &mut CopyOptions { sync: Sync::Yes, ..CopyOptions::plain(&|| false) }), Ok(true)) { let _ = fs::remove_file(&staged); return Ok(false); }
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&staged, fs::Permissions::from_mode(if !replica.settings().modeless && executable { 0o755 } else { 0o644 }))?; }
    if fs::rename(&staged, &target).is_err() { let _ = fs::remove_file(&staged); return Ok(false); }
    if let Some(parent) = target.parent() { replica.durability_mut().note(parent); }
    let meta = fs::symlink_metadata(&target)?;
    let hlc = replica.files().get(path).map(|known| known.entry.hlc.clone()).unwrap_or_default();
    let now = wall(replica.settings());
    replica.files_mut().insert(path.to_owned(), Known { entry: Entry { hlc, operation: Operation::Put { sha256: sha256.to_owned(), bytes, executable } }, mtime_ms: mtime_of(&meta), seen_ms: Some(now as f64), unverified: false });
    replica.torn_mut().note(path, now);
    Ok(true)
}

/// 🥇️ The strict apply class of a queued path (vectors `⚙️engine/🧪️tests/🧫️fixtures/🏷️apply-class.json`, twin of `applyClassV1`): 0 manifests and source of the working tree, 1 other working-tree paths, 2 `.git` refs and other `.git` paths, 3 the bulk `.git/objects/`. A lower class is applied before a higher one, newest first inside a class.
pub fn apply_class(path: &str) -> u8 {
    if path.starts_with(".git/objects/pack/") { return 0; }
    if path.starts_with(".git/objects/") { return 3; }
    if path.starts_with(".git/") { return 2; }
    let name = path.rsplit('/').next().unwrap_or(path);
    let source = matches!(name, "Cargo.toml" | "Cargo.lock" | "package.json" | "tsconfig.json" | "pyproject.toml" | "go.mod" | "build.rs")
        || name.rfind('.').is_some_and(|dot| dot > 0 && matches!(&name[dot + 1..], "rs" | "ts" | "tsx" | "mts" | "cts" | "mjs" | "cjs" | "js" | "py" | "toml" | "json" | "c" | "h" | "cpp" | "go"));
    if source { 0 } else { 1 }
}

/// 🥇️ The sort key of a queued path in one follow pass: apply class first, then newest manifest time first (milliseconds, then hlc counter; the origin never ranks), then the path ascending (vectors `orders` of `⚙️engine/🧪️tests/🧫️fixtures/🏷️apply-class.json`, twin of `applyOrderV1`).
pub fn apply_key(path: &str, hlc: &str) -> (u8, std::cmp::Reverse<String>, String) {
    let stamp = hlc.match_indices('-').nth(1).map_or(hlc, |(end, _)| &hlc[..end]);
    (if path.starts_with(".git/objects/pack/") { 0 } else { 1 + apply_class(path) }, std::cmp::Reverse(stamp.to_owned()), path.to_owned())
}

/// 📏️ How many paths one selection of the follow plan holds: a turn applies the head of the plan, so the whole queue is neither cloned nor sorted per turn.
pub const PLAN_PATHS: usize = 65_536;

/// 🥇️ `apply_key` over borrowed text, so ranking a queue of hundreds of thousands of paths allocates nothing.
fn apply_key_ref<'a>(path: &'a str, hlc: &'a str) -> (u8, std::cmp::Reverse<&'a str>, &'a str) {
    let stamp = hlc.match_indices('-').nth(1).map_or(hlc, |(end, _)| &hlc[..end]);
    (if path.starts_with(".git/objects/pack/") { 0 } else { 1 + apply_class(path) }, std::cmp::Reverse(stamp), path)
}

/// 🧭️ The lane of a pack that is still missing here: behind the working tree and the refs and ahead of every loose object, so the pack that witnesses the loose objects of its repository is applied (and absorbs them in bulk) before any of them is copied one by one. Declared in `🧪️tests/🧫️fixtures/🕰️waiting-pack.json`.
const WAITING_PACK_LANE: u8 = 4;

/// 🧭️ The lane of the loose objects of `.git/objects/` (apply class 3, key 4 in `apply_key`) when a missing pack ranks before them.
const LOOSE_LANE: u8 = 5;

/// 🧭️ The first element of `apply_key` for a loose object.
const LOOSE_LANE_CLASS: u8 = 4;

/// 🕰️ Whether a pack file is still missing here (absent or of another length): such a pack ranks after every other path, so source files and refs come first and one giant file never blocks the rest.
fn waiting_pack(replica: &impl Follower, path: &str, entry: &Entry) -> bool {
    path.starts_with(PACK_DIRECTORY) && matches!(&entry.operation, Operation::Put { bytes, .. } if !fs::symlink_metadata(absolute(&replica.settings().worktree, path)).is_ok_and(|meta| meta.len() == *bytes))
}

/// 🎯️ The first `limit` queued paths behind `cursor` in apply order (class, newest first, path), taken with a bounded heap: one pass over the queue, `limit` entries alive, no clone of the queue.
pub fn select_behind(replica: &impl Follower, cursor: Option<&(String, String)>, limit: usize) -> Vec<String> {
    let owned = cursor.map(|(hlc, last)| { let mut key = apply_key(last, hlc); if replica.manifest().get(last).is_some_and(|entry| waiting_pack(replica, last, entry)) { key.0 = WAITING_PACK_LANE; } else if key.0 == LOOSE_LANE_CLASS { key.0 = LOOSE_LANE; } key });
    let after = owned.as_ref().map(|row| (row.0, std::cmp::Reverse(row.1 .0.as_str()), row.2.as_str()));
    let mut heap: std::collections::BinaryHeap<(u8, std::cmp::Reverse<&str>, &str)> = std::collections::BinaryHeap::new();
    for path in replica.queue() {
        let Some(entry) = replica.manifest().get(path) else { continue };
        if replica.dropped().get(path) == Some(&entry.hlc) { continue; }
        let mut key = apply_key_ref(path, &entry.hlc);
        if key.0 == 0 && waiting_pack(replica, path, entry) { key.0 = WAITING_PACK_LANE; } else if key.0 == LOOSE_LANE_CLASS { key.0 = LOOSE_LANE; }
        if after.as_ref().is_some_and(|after| key <= *after) { continue; }
        if heap.len() < limit { heap.push(key); } else if heap.peek().is_some_and(|worst| key < *worst) { heap.pop(); heap.push(key); }
    }
    heap.into_sorted_vec().into_iter().map(|row| row.2.to_owned()).collect()
}
