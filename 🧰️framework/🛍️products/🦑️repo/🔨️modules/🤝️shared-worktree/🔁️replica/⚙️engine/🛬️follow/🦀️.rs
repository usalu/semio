//! 🛬️ Applies the manifest to the worktree: a put is copied from its blob through a staged file and renamed over the target, a delete removes the file and the directories it empties, a link is recreated; a local file that differs from what the replica last wrote is kept under `lost/<hlc>/<path>` first.
//! @see ../🧬️schema/🔣️.json

use super::{absolute, faults::Fault, mtime_of, wall, Error, Known, Replica};
use semio_framework_replica_tiers::{stale_base_horizon_seconds, stale_base_is_stale, stale_base_slack_seconds, EchoRecord};
use semio_framework_replica_boundary::{hash::hash_file, policy::{link_refusal, local_only_path, shared}};
use semio_framework_replica_apply::merge::{merge_text, Outcome as Merged};
use semio_framework_replica_journal::{blob::{blob_path, copy_verified, CopyOptions, Sync}, event::{Entry, Operation}};
use serde_json::{json, Value};
use semio_framework_replica_git::index_realm;
use std::{fs, io, path::Path};

const STRUCTURAL: [&str; 7] = [".git", ".git/refs", ".git/refs/heads", ".git/refs/tags", ".git/objects", ".git/objects/pack", ".git/objects/info"];

/// 📋️ What one follow turn did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Followed { pub applied: u64, pub dropped: u64, pub kept: u64, pub more: bool }

/// ⏱️ How much one follow turn may do before it hands the thread back: at most `paths` paths and `slice` of wall time, and none once `stop` answers true.
pub struct Budget<'a> { pub paths: usize, pub slice: Option<std::time::Duration>, pub stop: &'a dyn Fn() -> bool }

impl Budget<'static> {
    pub fn unbounded() -> Self { Self { paths: usize::MAX, slice: None, stop: &|| false } }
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

fn differs(target: &Path, known: Option<&Known>) -> bool {
    let Some(known) = known else { return true };
    let Ok(meta) = fs::symlink_metadata(target) else { return !matches!(known.entry.operation, Operation::Delete) };
    match &known.entry.operation {
        Operation::Delete => true,
        Operation::Link { target: link } => !meta.file_type().is_symlink() || fs::read_link(target).map_or(true, |read| read.to_string_lossy() != *link),
        Operation::Put { sha256, bytes, .. } => {
            if !meta.is_file() || meta.len() != *bytes { return true; }
            if mtime_of(&meta) == known.mtime_ms && !known.seen_ms.is_none_or(|seen| seen - known.mtime_ms < super::policy("racyMilliseconds") as f64) { return false; }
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
    if meta.file_type().is_symlink() { fs::write(&copy, fs::read_link(target)?.to_string_lossy().as_bytes()) } else { let _ = fs::remove_file(&copy); fs::copy(target, &copy).map(|_| ()) }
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

fn merge_local(replica: &Replica, path: &str, target: &Path, known: Option<&Known>, sha256: &str) -> Result<Option<Vec<u8>>, Error> {
    let Some(base_sha) = base_of(replica, path, known) else { return Ok(None) };
    let base_sha = &base_sha;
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

/// 🧓️ Whether the file at `target` is an older copy that the inbound entry (`hlc`) has moved past, not an edit on top of it: its modification time lies more than the stale-base slack before the entry's HLC time (the TypeScript `olderCopyV1`). Such a file is never kept as the local edit: the entry is applied and the old bytes go to `lost/`, so the record never claims content the disk does not hold.
pub fn is_older_copy(target: &Path, hlc: &str, now_ms: u64) -> bool {
    let Ok(meta) = fs::symlink_metadata(target) else { return false };
    meta.is_file() && stale_base_is_stale(semio_framework_replica_journal::hlc::parse_hlc(hlc).ok().map(|parsed| parsed.ms), mtime_of(&meta) as u64, now_ms, stale_base_slack_seconds(), stale_base_horizon_seconds())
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

fn put(replica: &mut Replica, path: &str, hlc: &str, sha256: &str, bytes: u64, executable: bool) -> Result<Step, Error> {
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
    if !restoring && fs::symlink_metadata(&target).is_ok() && differs(&target, known.as_ref()) {
        let same = fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_file() && meta.len() == bytes) && hash_file(&target).is_ok_and(|hashed| hashed.sha256 == sha256);
        let is_base = known.is_none() && replica.bases.get(path).is_some_and(|base| hash_file(&target).is_ok_and(|hashed| hashed.sha256 == *base || replica.lineage.knows(path, &hashed.sha256)));
        if same && fs::symlink_metadata(&target).is_ok_and(|meta| replica.settings.modeless || super::executable_of(&meta) == executable) {
            let meta = fs::symlink_metadata(&target)?;
            replica.files.insert(path.to_owned(), Known { entry: replica.manifest[path].clone(), mtime_ms: mtime_of(&meta), seen_ms: Some(wall(&replica.settings) as f64) });
            return Ok(Step::Applied);
        }
        let older = !same && !is_base && is_older_copy(&target, hlc, wall(&replica.settings));
        if older { keep_lost(replica, path, &target, hlc)?; }
        if !same && !is_base && !older {
            let echo = known.as_ref().is_some_and(|held| matches!(&held.entry.operation, Operation::Put { sha256: held_sha, .. } if held_sha == sha256));
            if echo { return keep_local(replica, path); }
            merged = merge_local(replica, path, &target, known.as_ref(), sha256)?;
            if merged.is_none() { hold_back(replica, path, &target, hlc, sha256, bytes, known.as_ref())?; return keep_local(replica, path); }
            keep_lost(replica, path, &target, hlc)?;
        }
    }
    if let Some(parent) = target.parent() { if fs::create_dir_all(parent).is_err() && !(retire_blockers(replica, path, hlc)? && fs::create_dir_all(parent).is_ok()) { return Ok(Step::Skipped); } }
    let staged = replica.settings.worktree.join(".cache").join("f").join("tmp").join(token(replica, path));
    let blob = blob_path(&replica.settings.store, sha256)?;
    if fs::metadata(&blob).is_err_and(|error| error.kind() == io::ErrorKind::NotFound) { fault(replica, "blob-missing", path, hlc, sha256); return Ok(Step::Skipped); }
    if !replica.settings.mutate("stage", || Ok(copy_verified(&blob, &staged, sha256, &mut CopyOptions { sync: Sync::Yes, ..CopyOptions::plain(&|| false) })?))? { let _ = fs::remove_file(&staged); fault(replica, "blob-corrupt", path, hlc, sha256); return Ok(Step::Skipped); }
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

fn remove(replica: &mut Replica, path: &str) -> Result<Step, Error> {
    let target = absolute(&replica.settings.worktree, path);
    let known = replica.files.get(path).cloned();
    if let Ok(meta) = fs::symlink_metadata(&target) {
        if meta.is_dir() { return Ok(Step::Skipped); }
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

impl Replica {
    /// 🛬️ Reads the new journal events of the other origins and applies every path whose manifest entry differs from what this replica holds, the whole queue in one call; a path that is not shared or refused is dropped for that entry, a put whose blob is missing stays queued. Use `follow_within` where the thread must stay responsive.
    pub fn follow_once(&mut self) -> Result<Followed, Error> { self.follow_within(&Budget::unbounded()) }

    /// ⏱️ One bounded follow turn: applies the oldest paths of the queue that lie behind the cursor of the pass, at most `budget.paths` of them and only while `budget.slice` lasts and `budget.stop` is false, then returns with `more` set while paths remain. A path that stays queued (blob missing, refused rename) is passed over and tried again when the pass wraps, so it cannot starve the paths behind it; the order of one pass is the manifest order, oldest first. Cost per call is linear in the queue (a partial selection, no full sort and no copy of the queue).
    pub fn follow_within(&mut self, budget: &Budget) -> Result<Followed, Error> {
        self.refresh()?;
        self.drain_releases()?;
        while let Some((origin, events)) = self.gate.settle(&self.settings) { self.fold(&origin, events)?; }
        let mut followed = Followed::default();
        let bounded = budget.paths != usize::MAX;
        let behind = |replica: &Replica, cursor: &Option<(String, String)>| -> Vec<String> {
            let mut candidates: Vec<&String> = replica.queue.iter().filter(|path| replica.dropped.get(*path) != replica.manifest.get(*path).map(|entry| &entry.hlc)).filter(|path| cursor.as_ref().is_none_or(|(hlc, last)| (&replica.manifest[*path].hlc, *path) > (hlc, last))).collect();
            let order = |left: &&String, right: &&String| (&replica.manifest[*left].hlc, *left).cmp(&(&replica.manifest[*right].hlc, *right));
            if candidates.len() > budget.paths { candidates.select_nth_unstable_by(budget.paths, order); candidates.truncate(budget.paths); }
            candidates.sort_by(order);
            candidates.into_iter().cloned().collect()
        };
        let cursor = if bounded { self.follow_cursor.clone() } else { None };
        let mut queue = behind(self, &cursor);
        if bounded && queue.is_empty() && cursor.is_some() { self.follow_cursor = None; queue = behind(self, &None); }
        let started = std::time::Instant::now();
        let total = queue.len();
        let mut handled = 0usize;
        for path in queue {
            if bounded && handled > 0 && ((budget.stop)() || budget.slice.is_some_and(|slice| started.elapsed() >= slice)) { break; }
            handled += 1;
            let entry = self.manifest[&path].clone();
            if bounded { self.follow_cursor = Some((entry.hlc.clone(), path.clone())); }
            if index_realm(&path) { continue; }
            let allowed = { let rules = self.rules(); match &entry.operation {
                Operation::Delete => true,
                Operation::Link { target } => shared(&path, false, &rules) && link_refusal(&path, target).is_none(),
                Operation::Put { .. } => shared(&path, false, &rules),
            } };
            if !allowed { self.dropped.insert(path, entry.hlc); followed.dropped += 1; continue; }
            let done = match &entry.operation {
                Operation::Put { sha256, bytes, executable } => put(self, &path, &entry.hlc, sha256, *bytes, *executable),
                Operation::Link { target } => link(self, &path, target),
                Operation::Delete => remove(self, &path),
            };
            let done = match done {
                Ok(done) => done,
                Err(Error::Killed) => return Err(Error::Killed),
                Err(Error::Journal(semio_framework_replica_journal::Error::Cancelled)) => return Err(Error::Journal(semio_framework_replica_journal::Error::Cancelled)),
                Err(error) => { let reason = match &error { Error::Journal(inner) => inner.message(semio_framework_replica_journal::Language::En), Error::Io(inner) => inner.to_string(), other => format!("{other:?}") }; fault(self, "apply-failed", &path, &entry.hlc, &reason); continue; }
            };
            if done != Step::Skipped || !matches!(entry.operation, Operation::Put { .. }) { self.faults.resolve_path(&path); }
            if done == Step::Kept { self.queue.remove(&path); followed.kept += 1; }
            if done == Step::Applied {
                self.queue.remove(&path);
                followed.applied += 1;
                if path == ".gitignore" { self.reload_ignore(); }
                if let Ok(at) = semio_framework_replica_journal::hlc::parse_hlc(&entry.hlc) { if at.ms >= self.started_ms { self.latency.apply(wall(&self.settings) as f64 - at.ms as f64); } }
            }
        }
        followed.more = bounded && (handled < total || total == budget.paths);
        Ok(followed)
    }
}
