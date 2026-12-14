//! 🛬️ Applies the manifest to the worktree: a put is copied from its blob through a staged file and renamed over the target, a delete removes the file and the directories it empties, a link is recreated; a local file that differs from what the replica last wrote is kept under `lost/<hlc>/<path>` first.
//! @see ../🧬️schema/🔣️.json

use super::{absolute, faults::Fault, mtime_of, wall, Error, Known, Replica};
use semio_framework_replica_tiers::{stale_base_floor_milliseconds, stale_base_is_stale, stale_base_slack_seconds, EchoRecord};
use semio_framework_replica_boundary::{hash::hash_file, policy::{link_refusal, local_only_path, shared}};
use semio_framework_replica_apply::merge::{merge_text, Outcome as Merged};
use semio_framework_replica_journal::{blob::{blob_path, copy_verified, CopyOptions, Sync}, event::{Entry, Operation}};
use serde_json::{json, Value};
use semio_framework_replica_git::index_realm;
use semio_framework_replica_packgate::loose::loose_object_id;
use semio_framework_replica_packgate::{pack_parts, PACK_DIRECTORY};
use std::{fs, io, path::{Path, PathBuf}};

pub use semio_framework_replica_apply::partial;
use partial::Staged;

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
enum Step { Skipped, Applied, Kept }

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
            if mtime_of(&meta) == known.mtime_ms && !known.seen_ms.is_none_or(|seen| seen - known.mtime_ms < super::policy("racyMilliseconds") as f64) { return false; }
            if meta.len() > cap { return true; }
            hash_file(target).map_or(true, |hashed| hashed.sha256 != *sha256)
        }
    }
}

pub(crate) fn keep_lost(replica: &Replica, path: &str, target: &Path, hlc: &str) -> Result<(), Error> {
    replica.settings.mutate("lost", || Ok(keep_copy(replica, path, target, hlc)?))
}

fn keep_copy(replica: &Replica, path: &str, target: &Path, hlc: &str) -> io::Result<()> {
    let copy = absolute(&replica.settings.worktree.join(".cache").join("f").join("lost").join(hlc), path);
    if let Some(parent) = copy.parent() { fs::create_dir_all(parent)?; }
    let meta = fs::symlink_metadata(target)?;
    if meta.file_type().is_symlink() { return fs::write(&copy, fs::read_link(target)?.to_string_lossy().as_bytes()); }
    let _ = fs::remove_file(&copy);
    fs::copy(target, &copy)?;
    if fs::metadata(&copy)?.len() != meta.len() { let _ = fs::remove_file(&copy); return Err(io::Error::other("the copy under lost is not as long as the file")); }
    Ok(())
}

/// ⚔️ Removes the older files and links that stand where the directories of an incoming path must be: the newest entry of a file/directory clash wins on every machine, and the loser keeps its bytes under `lost` when it was edited locally.
fn retire_blockers(replica: &mut Replica, path: &str, hlc: &str) -> Result<bool, Error> {
    let mut retired = false;
    let mut cut = path.len();
    while let Some(at) = path[..cut].rfind('/') {
        cut = at;
        let ancestor = &path[..at];
        let target = absolute(&replica.settings.worktree, ancestor);
        let blocks = fs::symlink_metadata(&target).is_ok_and(|meta| !meta.is_dir());
        let older = replica.manifest.get(ancestor).is_some_and(|entry| entry.hlc.as_str() < hlc);
        if !blocks || !older { continue; }
        let known = replica.files.get(ancestor).cloned();
        if differs(&target, known.as_ref()) { keep_lost(replica, ancestor, &target, hlc)?; }
        replica.settings.mutate("remove", || Ok(fs::remove_file(&target)?))?;
        retired = true;
    }
    Ok(retired)
}

fn token(replica: &Replica, path: &str) -> String { format!("{}-{:x}", std::process::id(), wall(&replica.settings) ^ (path.len() as u64) << 40) }

/// 🛡️ Keeps the local edit over the inbound entry: the entry becomes the known state with an unknown stamp, so that the next publish hashes the file, finds it different and publishes it on top.
fn keep_local(replica: &mut Replica, path: &str) -> Result<Step, Error> {
    replica.files.insert(path.to_owned(), Known { entry: replica.manifest[path].clone(), mtime_ms: 0.0, seen_ms: None });
    Ok(Step::Kept)
}

/// 🔀️ The line merge of the local edit with the inbound content over the content the replica last applied, or `None` when there is no such base or the sides clash.
fn base_of(replica: &Replica, path: &str, known: Option<&Known>) -> Option<String> {
    match known { Some(Known { entry, .. }) => match &entry.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None }, None => replica.bases.get(path).cloned() }
}

fn merge_local(replica: &Replica, path: &str, target: &Path, known: Option<&Known>, sha256: &str, bytes: u64) -> Result<Option<Vec<u8>>, Error> {
    let Some(base_sha) = base_of(replica, path, known) else { return Ok(None) };
    let base_sha = &base_sha;
    let cap = replica.apply_state.limits.merge_bytes;
    let size = |file: Option<std::path::PathBuf>| file.and_then(|file| fs::metadata(file).ok()).map_or(u64::MAX, |meta| meta.len());
    if bytes > cap || size(Some(target.to_owned())) > cap || size(blob_path(&replica.settings.store, base_sha).ok()) > cap { return Ok(None); }
    let read = |sha: &str| blob_path(&replica.settings.store, sha).ok().and_then(|path| fs::read(path).ok());
    let (Some(base), Ok(ours), Some(theirs)) = (read(base_sha), fs::read(target), read(sha256)) else { return Ok(None) };
    if semio_framework_hash::sha256_hex(&base) != *base_sha { return Ok(None); }
    Ok(match merge_text(&base, &ours, &theirs) { Merged::Clean(merged) if merged != theirs => Some(merged), _ => None })
}

/// 🪡️ Writes the clean merge over the inbound content just installed; the merge becomes a local edit and publishes on top.
fn install_merged(replica: &mut Replica, path: &str, target: &Path, merged: &[u8], executable: bool) -> Result<(), Error> {
    let staged = replica.settings.worktree.join(".cache").join("f").join("tmp").join(token(replica, &format!("{path}-merged")));
    { use std::io::Write; let mut file = fs::File::create(&staged)?; file.write_all(merged)?; file.sync_all()?; }
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&staged, fs::Permissions::from_mode(if !replica.settings.modeless && executable { 0o755 } else { 0o644 }))?; }
    if fs::rename(&staged, target).is_err() { let _ = fs::remove_file(&staged); return Ok(()); }
    if let Some(parent) = target.parent() { replica.durability.note(parent); }
    replica.files.insert(path.to_owned(), Known { entry: replica.manifest[path].clone(), mtime_ms: 0.0, seen_ms: None });
    Ok(())
}

/// 🧳️ Whether this replica holds a complete pack other than the one of `stem`: the delete of a replaced pack waits until then, so a worker never loses the only pack it has before the replacing one is here.
fn replacement_held(replica: &Replica, stem: &str) -> bool {
    let own = format!("{PACK_DIRECTORY}{stem}.pack");
    replica.manifest.iter().any(|(name, entry)| name.starts_with(PACK_DIRECTORY) && name.ends_with(".pack") && *name != own && matches!(&entry.operation, Operation::Put { bytes, .. } if fs::symlink_metadata(absolute(&replica.settings.worktree, name)).is_ok_and(|meta| meta.len() == *bytes)))
}

/// 🧬️ Whether a path is content-addressed by its own name (a loose object or a file of a pack): bytes that differ from the head are a damaged or partial copy, never a local edit, so nothing is merged or kept under `lost/`.
pub(crate) fn addressed(path: &str) -> bool { loose_object_id(path).is_some() || (path.starts_with(PACK_DIRECTORY) && pack_parts(path).is_some_and(|(stem, _)| stem.starts_with("pack-"))) }

/// 🧱️ Records the inbound content that cannot be merged with the local edit: its bytes under `lost/<hlc>/<path>` and a record with base, local and inbound hash in the local conflict ledger `conflicts.json`, which the script daemon publishes to the store.
fn hold_back(replica: &Replica, path: &str, target: &Path, hlc: &str, sha256: &str, bytes: u64, known: Option<&Known>) -> Result<(), Error> {
    let copy = absolute(&replica.settings.worktree.join(".cache").join("f").join("lost").join(hlc), path);
    if let Some(parent) = copy.parent() { fs::create_dir_all(parent)?; }
    let _ = fs::remove_file(&copy);
    fs::copy(blob_path(&replica.settings.store, sha256)?, &copy)?;
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&copy, fs::Permissions::from_mode(0o644))?; }
    let base = base_of(replica, path, known);
    let local = hash_file(target).map(|hashed| hashed.sha256).unwrap_or_default();
    let record = json!({"path": path, "loserOrigin": hlc.rsplit('-').next().unwrap_or_default(), "loserSha256": sha256, "loserBytes": bytes, "retrievable": false, "winnerOrigin": replica.settings.origin, "winnerHlc": hlc, "winnerOperation": "put", "winnerSha256": local, "baseSha256": base, "atMs": wall(&replica.settings), "kept": copy.to_string_lossy()});
    write_ledger(replica, record)
}

/// 📒️ Appends one record to the local conflict ledger unless the same loss is already in it.
fn write_ledger(replica: &Replica, record: Value) -> Result<(), Error> {
    let ledger = replica.settings.worktree.join(".cache").join("f").join("conflicts.json");
    let mut list: Vec<Value> = fs::read_to_string(&ledger).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["conflicts"].as_array().cloned()).unwrap_or_default();
    let same = |item: &Value| item["path"] == record["path"] && item["winnerHlc"] == record["winnerHlc"] && item["loserSha256"] == record["loserSha256"];
    if !list.iter().any(same) { list.push(record); }
    let skip = list.len().saturating_sub(1000);
    let text = json!({"version": 1, "originId": replica.settings.origin, "conflicts": list[skip..]}).to_string();
    let staged = ledger.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&staged, text)?;
    fs::rename(&staged, &ledger)?;
    Ok(())
}

/// 🗑️ Records that an inbound edit meets a local delete of the content it was based on: the edit is newer and wins, the delete is the loser, the deleted hash is the base.
fn delete_loss(replica: &Replica, path: &str, hlc: &str, sha256: &str, known_sha: &str, known_bytes: u64) -> Result<(), Error> {
    let record = json!({"path": path, "loserOrigin": replica.settings.origin, "loserSha256": known_sha, "loserBytes": known_bytes, "retrievable": false, "winnerOrigin": hlc.rsplit('-').next().unwrap_or_default(), "winnerHlc": hlc, "winnerOperation": "put", "winnerSha256": sha256, "baseSha256": known_sha, "atMs": wall(&replica.settings), "kept": Value::Null});
    write_ledger(replica, record)
}

/// 🚧️ Notes that the entry of `path` cannot be applied now: the path stays queued, every other path goes on.
fn fault(replica: &mut Replica, kind: &'static str, path: &str, hlc: &str, reason: &str) {
    let now = wall(&replica.settings);
    let origin = hlc.rsplit('-').next().unwrap_or_default().to_owned();
    replica.faults.note(Fault { kind, origin, path: Some(path.to_owned()), segment: None, byte: None, event: Some(hlc.to_owned()), reason: reason.to_owned(), since_ms: now, last_ms: now, count: 0 }, now);
}

/// 🧓️ Whether the file at `target` is an older copy that the inbound entry (`hlc`) has moved past, not an edit on top of it: its modification time lies more than the stale-base slack before the entry's HLC time and at or after the stale-base floor, or, for an older (synthetic) stamp, its bytes are ones the fleet published before, a blob of that hash is in the store (the TypeScript `olderCopyV1`). Such a file is never kept as the local edit: the entry is applied and the old bytes go to `lost/`, so the record never claims content the disk does not hold.
pub fn is_older_copy(target: &Path, store: &Path, hlc: &str, now_ms: u64) -> bool {
    let Ok(meta) = fs::symlink_metadata(target) else { return false };
    let base = semio_framework_replica_journal::hlc::parse_hlc(hlc).ok().map(|parsed| parsed.ms);
    let (slack, mtime) = (stale_base_slack_seconds(), mtime_of(&meta) as u64);
    if !meta.is_file() || !base.is_some_and(|base| mtime + slack * 1000 < base) { return false; }
    stale_base_is_stale(base, mtime, slack, stale_base_floor_milliseconds()) || hash_file(target).is_ok_and(|hashed| semio_framework_replica_journal::blob::blob_path(store, &hashed.sha256).is_ok_and(|blob| blob.exists()))
}

/// 🔠️ Makes the disk spell the directories and the file of a put the way the head does (twin of `alignSpellingV1`): a component held under another spelling of its fold is renamed, a directory in one step with its subtree, unless a live path of the store still has the old spelling.
fn align_spelling(replica: &Replica, path: &str) {
    let root = &replica.settings.worktree;
    let listing = |directory: &str| fs::read_dir(directory.split('/').filter(|part| !part.is_empty()).fold(root.to_path_buf(), |at, part| at.join(part))).map(|entries| entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).collect()).unwrap_or_default();
    let plan = crate::case_rename_plan(path, &listing);
    if plan.is_empty() || plan.iter().any(|step| semio_framework_replica_boundary::normalize::nfc(&step.from) != step.from) { return; }
    let held = |old: &str| replica.manifest.iter().any(|(name, entry)| !matches!(entry.operation, Operation::Delete) && (name == old || name.starts_with(&format!("{old}/"))));
    if plan.iter().any(|step| held(&if step.directory.is_empty() { step.from.clone() } else { format!("{}/{}", step.directory, step.from) })) { return; }
    let _ = crate::rename_case(root, path);
}

fn put(replica: &mut Replica, path: &str, hlc: &str, sha256: &str, bytes: u64, executable: bool, budget: &Budget) -> Result<Step, Error> {
    align_spelling(replica, path);
    let target = absolute(&replica.settings.worktree, path);
    let known = replica.files.get(path).cloned();
    if fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_dir()) { return Ok(Step::Skipped); }
    if fs::symlink_metadata(&target).is_err() {
        if replica.absorb_loose(path) { return Ok(Step::Applied); }
        if let Some(Known { entry: Entry { operation: Operation::Put { sha256: held, bytes: held_bytes, .. }, .. }, .. }) = &known {
            if held == sha256 { return keep_local(replica, path); }
            delete_loss(replica, path, hlc, sha256, held, *held_bytes)?;
        }
    }
    let restoring = replica.echo_restores.contains(path);
    let mut merged: Option<Vec<u8>> = None;
    if !restoring && fs::symlink_metadata(&target).is_ok() && differs_within(&target, known.as_ref(), replica.apply_state.limits.chunk_bytes) {
        let local = fs::symlink_metadata(&target).ok().filter(|meta| meta.is_file() && (meta.len() == bytes || (known.is_none() && replica.bases.contains_key(path)))).map(|meta| meta.len());
        let digest = match local { Some(length) => match partial::digest(&mut replica.apply_state, &target, length, budget.stop)? { Some(digest) => Some(digest), None => { replica.stuck.insert(path.to_owned(), (hlc.to_owned(), "verifying")); return Ok(Step::Skipped); } }, None => None };
        let same = local == Some(bytes) && digest.as_deref() == Some(sha256);
        let is_base = known.is_none() && replica.bases.get(path).is_some_and(|base| digest.as_ref().is_some_and(|digest| digest == base || replica.lineage.knows(path, digest)));
        if same && fs::symlink_metadata(&target).is_ok_and(|meta| replica.settings.modeless || super::executable_of(&meta) == executable) {
            let meta = fs::symlink_metadata(&target)?;
            replica.files.insert(path.to_owned(), Known { entry: replica.manifest[path].clone(), mtime_ms: mtime_of(&meta), seen_ms: Some(wall(&replica.settings) as f64) });
            return Ok(Step::Applied);
        }
        let object = addressed(path);
        let older = !same && !is_base && !object && ((replica.receive_only && !replica.edited_after_rebaseline(&target)) || is_older_copy(&target, &replica.settings.store, hlc, wall(&replica.settings)));
        let local_bytes = fs::symlink_metadata(&target).map_or(0, |meta| meta.len());
        if (older || (!same && !is_base && !object)) && !(budget.room)(local_bytes.max(bytes)) { replica.stuck.insert(path.to_owned(), (hlc.to_owned(), "no-room")); return Ok(Step::Skipped); }
        if older { keep_lost(replica, path, &target, hlc)?; }
        if !same && !is_base && !older && !object {
            let echo = known.as_ref().is_some_and(|held| matches!(&held.entry.operation, Operation::Put { sha256: held_sha, .. } if held_sha == sha256));
            if echo { return keep_local(replica, path); }
            merged = merge_local(replica, path, &target, known.as_ref(), sha256, bytes)?;
            if merged.is_none() { hold_back(replica, path, &target, hlc, sha256, bytes, known.as_ref())?; return keep_local(replica, path); }
            keep_lost(replica, path, &target, hlc)?;
        }
    }
    if let Some(parent) = target.parent() { if fs::create_dir_all(parent).is_err() && !(retire_blockers(replica, path, hlc)? && fs::create_dir_all(parent).is_ok()) { return Ok(Step::Skipped); } }
    { let worktree = replica.settings.worktree.clone(); partial::sweep(&mut replica.apply_state, &worktree); }
    let staged = replica.settings.worktree.join(".cache").join("f").join("tmp").join(token(replica, path));
    let blob = blob_path(&replica.settings.store, sha256)?;
    if fs::metadata(&blob).is_err_and(|error| error.kind() == io::ErrorKind::NotFound) { fault(replica, "blob-missing", path, hlc, sha256); let now = wall(&replica.settings); replica.strand.miss(path, hlc, sha256, now); return Ok(Step::Skipped); }
    let staged = if bytes > replica.apply_state.limits.chunk_bytes {
        let worktree = replica.settings.worktree.clone();
        match partial::advance(&mut replica.apply_state, &worktree, &blob, sha256, bytes, budget.stop, budget.room)? {
            Staged::Ready(file) => file,
            Staged::More => { replica.stuck.insert(path.to_owned(), (hlc.to_owned(), "copying")); return Ok(Step::Skipped); }
            Staged::NoRoom => { replica.stuck.insert(path.to_owned(), (hlc.to_owned(), "no-room")); return Ok(Step::Skipped); }
            Staged::Corrupt => { fault(replica, "blob-corrupt", path, hlc, sha256); replica.strand.wants.want_blob(path, sha256); return Ok(Step::Skipped); }
        }
    } else {
        match replica.prestaged.remove(path) {
            Some((sha, file, length)) if sha == sha256 && length == bytes && fs::metadata(&file).is_ok_and(|meta| meta.len() == bytes) => file,
            other => {
                if let Some((_, file, _)) = other { let _ = fs::remove_file(file); }
                let modelled = replica.apply_state.flush_model() > 0;
                if !replica.settings.mutate("stage", || Ok(copy_verified(&blob, &staged, sha256, &mut CopyOptions { sync: if modelled { Sync::No } else { Sync::Yes }, ..CopyOptions::plain(&|| false) })?))? { let _ = fs::remove_file(&staged); fault(replica, "blob-corrupt", path, hlc, sha256); replica.strand.wants.want_blob(path, sha256); return Ok(Step::Skipped); }
                if modelled { replica.apply_state.charge_flush(1); }
                staged
            }
        }
    };
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&staged, fs::Permissions::from_mode(if !replica.settings.modeless && executable { 0o755 } else { 0o644 }))?; }
    if fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_dir()) { let _ = fs::remove_file(&staged); return Ok(Step::Skipped); }
    let renamed = replica.settings.mutate("install", || Ok(fs::rename(&staged, &target)))?;
    if let Err(error) = renamed { let _ = fs::remove_file(&staged); return if error.kind() == io::ErrorKind::PermissionDenied { Ok(Step::Skipped) } else { Err(error.into()) }; }
    if let Some(parent) = target.parent() { replica.durability.note(parent); }
    let meta = fs::symlink_metadata(&target)?;
    replica.files.insert(path.to_owned(), Known { entry: replica.manifest[path].clone(), mtime_ms: mtime_of(&meta), seen_ms: Some(wall(&replica.settings) as f64) });
    if let Some(bytes) = merged { install_merged(replica, path, &target, &bytes, executable)?; }
    note_echo(replica, path, known.as_ref(), sha256, restoring);
    Ok(Step::Applied)
}

/// 🧺️ The files of one batch are staged ahead: the content of the next puts of the plan (small files, at most `stageBytes` in all) is copied into temporaries and flushed by a bounded pool of `stageWorkers` threads, so the flushes overlap; the rows themselves are still applied one by one in plan order (directory before file, delete before replace, a path twice), each renaming its own flushed temporary and being marked as settled only after the rename, so the register never claims more than the disk holds. A temporary that is never used is a leftover that the next start sweeps. The batch is sized from the measured cost: it doubles while a stage takes under a quarter of the slice and halves when it exceeds half of it.
pub fn stage_ahead(replica: &mut Replica, queue: &std::collections::VecDeque<String>, budget: &Budget, turn: std::time::Instant) {
    let workers = replica.apply_state.limits.stage_workers;
    if workers == 0 { return; }
    release_stale(replica, !(budget.room)(1));
    let (limit, held): (u64, u64) = (replica.apply_state.limits.stage_bytes, replica.prestaged.values().map(|row| row.2).sum());
    let want = if replica.apply_state.batch == 0 { 32 } else { replica.apply_state.batch };
    let directory = replica.settings.worktree.join(".cache").join("f").join("tmp");
    let _ = fs::create_dir_all(&directory);
    let mut items: Vec<(String, PathBuf, PathBuf, String, u64)> = Vec::new();
    let mut total = held;
    for path in queue.iter().take(want * 4) {
        if items.len() >= want || replica.prestaged.len() + items.len() >= replica.apply_state.limits.stage_rows { break; }
        if replica.prestaged.contains_key(path) || !replica.queue.contains(path) { continue; }
        let Some(Entry { operation: Operation::Put { sha256, bytes, .. }, .. }) = replica.manifest.get(path) else { continue };
        if *bytes == 0 || *bytes > STAGE_FILE_BYTES || total + *bytes > limit { continue; }
        if fs::symlink_metadata(absolute(&replica.settings.worktree, path)).is_ok_and(|meta| meta.len() == *bytes) || !(budget.room)(*bytes) { continue; }
        let Ok(blob) = blob_path(&replica.settings.store, sha256) else { continue };
        if !blob.is_file() { continue; }
        replica.apply_state.staged_serial += 1;
        items.push((path.clone(), blob, directory.join(format!("{}-s{:x}", std::process::id(), replica.apply_state.staged_serial)), sha256.clone(), *bytes));
        total += *bytes;
    }
    if items.is_empty() { return; }
    let started = std::time::Instant::now();
    let (next, done, model) = (std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::new(Vec::new()), replica.apply_state.flush_model());
    std::thread::scope(|scope| {
        for _ in 0..workers.min(items.len()) {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((_, blob, staged, sha256, _)) = items.get(index) else { break };
                if matches!(copy_verified(blob, staged, sha256, &mut CopyOptions { sync: if model > 0 { Sync::No } else { Sync::Yes }, ..CopyOptions::plain(&|| false) }), Ok(true)) {
                    done.lock().unwrap().push(index);
                } else { let _ = fs::remove_file(staged); }
            });
        }
    });
    let done = done.into_inner().unwrap();
    if model > 0 { replica.apply_state.charge_flush(done.len().div_ceil(workers.min(items.len())) as u64); }
    for index in done { let (path, _, staged, sha256, bytes) = items[index].clone(); replica.prestaged.insert(path, (sha256, staged, bytes)); }
    let target = budget.slice.map_or(std::time::Duration::from_millis(250), |slice| slice / 2).max(std::time::Duration::from_millis(1));
    let cost = started.elapsed();
    replica.apply_state.batch = if cost < target / 4 { (want * 2).min(2048) } else if cost > target / 2 { (want / 2).max(8) } else { want };
    let _ = turn;
}

/// 🧹️ Removes at once the staged temporaries whose row changed, vanished or was settled before its turn, and all of them (`all`) when the room guard trips: their bytes are given back to the disk immediately and are staged again once there is room.
pub fn release_stale(replica: &mut Replica, all: bool) {
    if replica.prestaged.is_empty() { return; }
    let stale: Vec<String> = replica.prestaged.iter().filter(|(path, (sha, _, _))| all || !replica.queue.contains(*path) || !matches!(replica.manifest.get(*path).map(|entry| &entry.operation), Some(Operation::Put { sha256, .. }) if sha256 == sha)).map(|(path, _)| path.clone()).collect();
    for path in stale { if let Some((_, file, _)) = replica.prestaged.remove(&path) { let _ = fs::remove_file(file); } }
}

/// 📏️ The largest file that is staged ahead.
const STAGE_FILE_BYTES: u64 = 4 << 20;

/// 🪞️ Notes what an apply replaced and applied, so that a local write of the replaced content inside the echo-revert window is held back; a restore clears the hold.
fn note_echo(replica: &mut Replica, path: &str, known: Option<&Known>, applied: &str, restoring: bool) {
    if restoring { replica.echoes.remove(path); replica.echo_held.remove(path); replica.echo_restores.remove(path); return; }
    match known.map(|held| &held.entry.operation) {
        Some(Operation::Put { sha256, .. }) if sha256 != applied => { replica.echoes.insert(path.to_owned(), EchoRecord { replaced: sha256.clone(), applied: applied.to_owned(), at_ms: wall(&replica.settings) }); }
        _ => { replica.echoes.remove(path); }
    }
}

fn link(replica: &mut Replica, path: &str, text: &str) -> Result<Step, Error> {
    let target = absolute(&replica.settings.worktree, path);
    let known = replica.files.get(path).cloned();
    if fs::symlink_metadata(&target).is_ok() {
        if differs(&target, known.as_ref()) { return keep_local(replica, path); }
        replica.settings.mutate("remove", || Ok(fs::remove_file(&target)?))?;
    }
    let hlc = replica.manifest[path].hlc.clone();
    if let Some(parent) = target.parent() { if fs::create_dir_all(parent).is_err() && !(retire_blockers(replica, path, &hlc)? && fs::create_dir_all(parent).is_ok()) { return Ok(Step::Skipped); } }
    #[cfg(unix)]
    std::os::unix::fs::symlink(text, &target)?;
    #[cfg(unix)]
    if let Some(parent) = target.parent() { replica.durability.note(parent); }
    #[cfg(not(unix))]
    return Ok(Step::Skipped);
    let meta = fs::symlink_metadata(&target)?;
    replica.files.insert(path.to_owned(), Known { entry: replica.manifest[path].clone(), mtime_ms: mtime_of(&meta), seen_ms: Some(wall(&replica.settings) as f64) });
    Ok(Step::Applied)
}

/// 👯️ The live manifest row that names the same file as `path` under another spelling (case or NFC, found by the fold index that is built once per change of the manifest, not per delete) when both spellings resolve to one file on this disk (same device and inode where the platform tells, else both existing): a delete head for a spelling that was renamed must never unlink the file of the live one.
pub(crate) fn live_twin(replica: &mut Replica, path: &str, target: &Path, meta: &fs::Metadata) -> Option<String> {
    let key = (replica.manifest.len(), replica.stats.folded_events);
    if !replica.twin_index.as_ref().is_some_and(|(len, folded, _)| (*len, *folded) == key) {
        let mut index: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        for (name, entry) in &replica.manifest { if !matches!(entry.operation, Operation::Delete) { index.entry(crate::fold_path(name)).or_insert_with(|| name.clone()); } }
        replica.twin_index = Some((key.0, key.1, index));
    }
    let twin = replica.twin_index.as_ref()?.2.get(&crate::fold_path(path)).filter(|twin| twin.as_str() != path)?.clone();
    let other = fs::symlink_metadata(absolute(&replica.settings.worktree, &twin)).ok()?;
    let _ = target;
    #[cfg(unix)]
    { use std::os::unix::fs::MetadataExt; return (other.dev() == meta.dev() && other.ino() == meta.ino()).then_some(twin); }
    #[cfg(not(unix))]
    { let _ = (&other, meta); Some(twin) }
}

fn remove(replica: &mut Replica, path: &str) -> Result<Step, Error> {
    let target = absolute(&replica.settings.worktree, path);
    let known = replica.files.get(path).cloned();
    if let Ok(meta) = fs::symlink_metadata(&target) {
        if meta.is_dir() { return Ok(Step::Skipped); }
        if let Some(twin) = live_twin(replica, path, &target, &meta) { let _ = twin; replica.files.remove(path); return Ok(Step::Applied); }
        let is_base = known.is_none() && replica.bases.get(path).is_some_and(|base| hash_file(&target).is_ok_and(|hashed| hashed.sha256 == *base || replica.lineage.knows(path, &hashed.sha256)));
        if !is_base && differs(&target, known.as_ref()) { return keep_local(replica, path); }
        replica.settings.mutate("remove", || Ok(fs::remove_file(&target)?))?;
        if let Some(parent) = target.parent() { replica.durability.note(parent); }
        prune(&replica.settings.worktree, path);
    }
    replica.files.insert(path.to_owned(), Known { entry: replica.manifest[path].clone(), mtime_ms: 0.0, seen_ms: None });
    Ok(Step::Applied)
}

/// 🩹️ Re-applies the recorded put `(sha256, bytes)` of `path` from the store over a file that turned into NUL bytes of that size: the blob is copied verified and fsynced, renamed over the file and noted for the barrier, the known row takes the new modification time and the restore is counted for the bilingual finding. A missing or corrupt blob or a refused rename gives `false`: nothing is published and the next round tries again.
pub fn restore_torn(replica: &mut Replica, path: &str, sha256: &str, bytes: u64, executable: bool) -> Result<bool, Error> {
    let target = absolute(&replica.settings.worktree, path);
    let staged = replica.settings.worktree.join(".cache").join("f").join("tmp").join(token(replica, &format!("{path}-torn")));
    if let Some(parent) = staged.parent() { fs::create_dir_all(parent)?; }
    let blob = blob_path(&replica.settings.store, sha256)?;
    if !matches!(copy_verified(&blob, &staged, sha256, &mut CopyOptions { sync: Sync::Yes, ..CopyOptions::plain(&|| false) }), Ok(true)) { let _ = fs::remove_file(&staged); return Ok(false); }
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&staged, fs::Permissions::from_mode(if !replica.settings.modeless && executable { 0o755 } else { 0o644 }))?; }
    if fs::rename(&staged, &target).is_err() { let _ = fs::remove_file(&staged); return Ok(false); }
    if let Some(parent) = target.parent() { replica.durability.note(parent); }
    let meta = fs::symlink_metadata(&target)?;
    let hlc = replica.files.get(path).map(|known| known.entry.hlc.clone()).unwrap_or_default();
    let now = wall(&replica.settings);
    replica.files.insert(path.to_owned(), Known { entry: Entry { hlc, operation: Operation::Put { sha256: sha256.to_owned(), bytes, executable } }, mtime_ms: mtime_of(&meta), seen_ms: Some(now as f64) });
    replica.torn.note(path, now);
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
const PLAN_PATHS: usize = 65_536;

/// 🥇️ `apply_key` over borrowed text, so ranking a queue of hundreds of thousands of paths allocates nothing.
fn apply_key_ref<'a>(path: &'a str, hlc: &'a str) -> (u8, std::cmp::Reverse<&'a str>, &'a str) {
    let stamp = hlc.match_indices('-').nth(1).map_or(hlc, |(end, _)| &hlc[..end]);
    (if path.starts_with(".git/objects/pack/") { 0 } else { 1 + apply_class(path) }, std::cmp::Reverse(stamp), path)
}

/// 🕰️ Whether a pack file is still missing here (absent or of another length): such a pack ranks after every other path, so source files and refs come first and one giant file never blocks the rest.
fn waiting_pack(replica: &Replica, path: &str, entry: &Entry) -> bool {
    path.starts_with(PACK_DIRECTORY) && matches!(&entry.operation, Operation::Put { bytes, .. } if !fs::symlink_metadata(absolute(&replica.settings.worktree, path)).is_ok_and(|meta| meta.len() == *bytes))
}

/// 🎯️ The first `limit` queued paths behind `cursor` in apply order (class, newest first, path), taken with a bounded heap: one pass over the queue, `limit` entries alive, no clone of the queue.
fn select_behind(replica: &Replica, cursor: Option<&(String, String)>, limit: usize) -> Vec<String> {
    let owned = cursor.map(|(hlc, last)| { let mut key = apply_key(last, hlc); if replica.manifest.get(last).is_some_and(|entry| waiting_pack(replica, last, entry)) { key.0 = 4; } key });
    let after = owned.as_ref().map(|row| (row.0, std::cmp::Reverse(row.1 .0.as_str()), row.2.as_str()));
    let mut heap: std::collections::BinaryHeap<(u8, std::cmp::Reverse<&str>, &str)> = std::collections::BinaryHeap::new();
    for path in &replica.queue {
        let Some(entry) = replica.manifest.get(path) else { continue };
        if replica.dropped.get(path) == Some(&entry.hlc) { continue; }
        let mut key = apply_key_ref(path, &entry.hlc);
        if key.0 == 0 && waiting_pack(replica, path, entry) { key.0 = 4; }
        if after.as_ref().is_some_and(|after| key <= *after) { continue; }
        if heap.len() < limit { heap.push(key); } else if heap.peek().is_some_and(|worst| key < *worst) { heap.pop(); heap.push(key); }
    }
    heap.into_sorted_vec().into_iter().map(|row| row.2.to_owned()).collect()
}

impl Replica {
    /// 🛬️ Reads the new journal events of the other origins and applies every path whose manifest entry differs from what this replica holds, the whole queue in one call; a path that is not shared or refused is dropped for that entry, a put whose blob is missing stays queued. Use `follow_within` where the thread must stay responsive.
    pub fn follow_once(&mut self) -> Result<Followed, Error> { self.follow_within(&Budget::unbounded()) }

    /// ⏱️ One bounded follow turn: applies the first paths of the queue (by apply class, newest first) that lie behind the cursor of the pass, at most `budget.paths` of them and only while `budget.slice` lasts and `budget.stop` is false, then returns with `more` set while paths remain. The apply itself always gets half of the slice (`applying`), however much of it the steps before it (refresh, seed, proof, re-judge, absorb, register repair) spent: on a replica with a queue of 250k paths those steps took the whole slice and the apply did 1 to 5 paths a turn. A path that stays queued (blob missing, refused rename) is passed over and tried again when the pass wraps, so it cannot starve the paths behind it; the order of one pass is the strict apply class (`apply_class`), newest first inside a class. Cost per call is linear in the queue (a partial selection, no full sort and no copy of the queue).
    pub fn follow_within(&mut self, budget: &Budget) -> Result<Followed, Error> {
        let turn = std::time::Instant::now();
        let bounded = budget.paths != usize::MAX;
        self.refresh_within(if bounded { budget.slice } else { None })?;
        self.jump_step();
        self.seed_step(budget.slice.map_or(std::time::Duration::MAX, |slice| slice / 4));
        self.proof_step(budget.slice.map_or(std::time::Duration::MAX, |slice| slice / 4));
        self.rejudge_step(budget.slice.map_or(std::time::Duration::MAX, |slice| slice / 4));
        self.refold_step();
        self.at("releases");
        self.drain_releases()?;
        self.at("gate-settle");
        while let Some((origin, events)) = self.gate.settle(&self.settings) { self.fold(&origin, events)?; }
        self.at("repair-register");
        self.receive_only = self.own_retired() || self.rebaseline_active() || self.unsealed;
        if self.receive_only { self.reapply_kept_rows(4096); }
        if self.rebaseline_active() { self.compare_step(budget.slice.map_or(std::time::Duration::MAX, |slice| slice / 2)); }
        self.repair_register_gap();
        self.at("absorb-loose");
        let mut followed = Followed::default();
        self.absorb_queued_loose(budget.slice.map_or(std::time::Duration::from_secs(2), |slice| slice / 8));
        let limit = if bounded { budget.paths.min(PLAN_PATHS) } else { usize::MAX };
        self.at("rank");
        let mut capped = false;
        let mut queue: std::collections::VecDeque<String> = if bounded { std::mem::take(&mut self.follow_plan) } else { std::collections::VecDeque::new() };
        if queue.is_empty() {
            let cursor = if bounded { self.follow_cursor.clone() } else { None };
            self.stats.rank_passes += 1;
            let mut found = select_behind(self, cursor.as_ref(), limit);
            if bounded && found.is_empty() && cursor.is_some() { self.follow_cursor = None; self.stats.rank_passes += 1; found = select_behind(self, None, limit); }
            capped = found.len() == limit;
            queue = found.into();
        }
        self.at("apply");
        let applying = std::time::Instant::now();
        stage_ahead(self, &queue, budget, turn);
        let mut handled = 0usize;
        let mut replacement: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
        while let Some(path) = queue.pop_front() {
            if bounded && handled >= budget.paths { queue.push_front(path); break; }
            if bounded && handled > 0 && ((budget.stop)() || budget.slice.is_some_and(|slice| turn.elapsed() >= slice && applying.elapsed() >= slice / 2)) { queue.push_front(path); break; }
            if !self.queue.contains(&path) { continue; }
            let Some(entry) = self.manifest.get(&path).cloned() else { continue };
            handled += 1;
            if bounded { self.follow_cursor = Some((entry.hlc.clone(), path.clone())); }
            if index_realm(&path) { continue; }
            let allowed = { let rules = self.rules(); match &entry.operation {
                Operation::Delete => true,
                Operation::Link { target } => shared(&path, false, &rules) && link_refusal(&path, target).is_none(),
                Operation::Put { .. } => shared(&path, false, &rules),
            } };
            if !allowed { self.queue.remove(&path); self.dropped.insert(path, entry.hlc); followed.dropped += 1; continue; }
            if let Operation::Put { bytes, .. } = &entry.operation {
                let present = fs::symlink_metadata(absolute(&self.settings.worktree, &path)).is_ok_and(|meta| meta.len() == *bytes);
                if !present && *bytes <= self.apply_state.limits.chunk_bytes && !(budget.room)(*bytes) { followed.held += 1; self.stuck.insert(path, (entry.hlc, "no-room")); continue; }
            }
            self.stuck.remove(&path);
            if matches!(entry.operation, Operation::Delete) && pack_parts(&path).is_some_and(|(stem, _)| stem != "multi-pack-index" && !*replacement.entry(stem).or_insert_with_key(|stem| replacement_held(self, stem))) { self.stuck.insert(path, (entry.hlc, "pack-incomplete")); continue; }
            let done = match &entry.operation {
                Operation::Put { sha256, bytes, executable } => put(self, &path, &entry.hlc, sha256, *bytes, *executable, budget),
                Operation::Link { target } => link(self, &path, target),
                Operation::Delete => remove(self, &path),
            };
            let done = match done {
                Ok(done) => done,
                Err(Error::Killed) => return Err(Error::Killed),
                Err(Error::Journal(semio_framework_replica_journal::Error::Cancelled)) => return Err(Error::Journal(semio_framework_replica_journal::Error::Cancelled)),
                Err(error) => { let reason = match &error { Error::Journal(inner) => inner.message(semio_framework_replica_journal::Language::En), Error::Io(inner) => inner.to_string(), other => format!("{other:?}") }; fault(self, "apply-failed", &path, &entry.hlc, &reason); self.stuck.insert(path, (entry.hlc.clone(), "apply-failed")); continue; }
            };
            if done != Step::Skipped || !matches!(entry.operation, Operation::Put { .. }) { self.faults.resolve_path(&path); }
            if done == Step::Skipped {
                let why = if fs::symlink_metadata(absolute(&self.settings.worktree, &path)).is_ok_and(|meta| meta.is_dir()) { "directory-in-the-way" } else if matches!(&entry.operation, Operation::Put { sha256, .. } if blob_path(&self.settings.store, sha256).is_ok_and(|blob| !blob.exists())) { "blob-missing" } else { "skipped" };
                match self.stuck.get(&path) {
                    Some((hlc, reason)) if *hlc == entry.hlc => { if *reason == "no-room" { followed.held += 1; } }
                    _ => { self.stuck.insert(path.clone(), (entry.hlc.clone(), why)); }
                }
            }
            if done == Step::Kept { self.queue.remove(&path); self.stuck.remove(&path); self.strand.settle(&path); followed.kept += 1; }
            if done == Step::Applied {
                self.queue.remove(&path);
                self.stuck.remove(&path);
                self.strand.settle(&path);
                if let Operation::Put { sha256, .. } = &entry.operation { self.strand.wants.release_blob(sha256); }
                followed.applied += 1;
                self.stats.applied += 1;
                if path == ".gitignore" { self.reload_ignore(); }
                if let Ok(at) = semio_framework_replica_journal::hlc::parse_hlc(&entry.hlc) { if at.ms >= self.started_ms { self.latency.apply(wall(&self.settings) as f64 - at.ms as f64); } }
            }
        }
        release_stale(self, false);
        self.tend_blobs()?;
        followed.more = bounded && (!queue.is_empty() || capped || handled == budget.paths || !self.pending.is_empty());
        if bounded { self.follow_plan = queue; }
        Ok(followed)
    }
}
