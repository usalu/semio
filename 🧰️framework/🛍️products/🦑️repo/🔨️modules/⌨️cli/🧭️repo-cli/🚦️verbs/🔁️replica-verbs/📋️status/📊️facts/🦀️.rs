//! 📊️ The facts of `repo replica status` that need the local state and the store: files and queue from `state.ckp`, the apply disk reserve, the preserved overwritten files, the refusal record, the Git state, the lag per origin, the journal and snapshot of the store, the attested latency and the retirement of this origin; twin of `statusV1`.
//! @see ../../../../../../🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts

use semio_framework_replica_apply::guard::{judge_apply, read_apply_space};
use semio_framework_replica_boundary::{ignore::Ignore, policy::shared};
use semio_framework_replica_engine_persist::{load_state, Loaded};
use semio_framework_replica_journal::{event::Operation, hlc::parse_hlc, read::read_head, store::{list_origins, store_paths}};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, io::Read, path::Path};

const COUNT_LIMIT: u64 = 64 << 20;

fn json_of(file: &Path) -> Option<Value> { serde_json::from_str(&fs::read_to_string(file).ok()?).ok() }

fn files_below(directory: &Path) -> u64 {
    fs::read_dir(directory).into_iter().flatten().flatten().map(|item| if item.file_type().is_ok_and(|kind| kind.is_dir()) { files_below(&item.path()) } else { 1 }).sum()
}

fn segments_of(directory: &Path) -> BTreeMap<u64, u64> {
    fs::read_dir(directory).into_iter().flatten().flatten().filter_map(|item| Some((item.file_name().to_str()?.strip_suffix(".jsonl")?.parse::<u64>().ok()?, item.metadata().ok()?.len()))).collect()
}

fn newlines(file: &Path, from: u64, to: u64) -> u64 {
    let Ok(mut handle) = fs::File::open(file) else { return 0 };
    let (mut buffer, mut seen, mut count) = (vec![0u8; 1 << 20], 0u64, 0u64);
    let _ = std::io::Seek::seek(&mut handle, std::io::SeekFrom::Start(from));
    while seen < to.saturating_sub(from) {
        let wanted = buffer.len().min((to - from - seen) as usize);
        let Ok(read) = handle.read(&mut buffer[..wanted]) else { break };
        if read == 0 { break; }
        count += buffer[..read].iter().filter(|byte| **byte == b'\n').count() as u64;
        seen += read as u64;
    }
    count
}

/// 📉️ How far this replica is behind one origin: events and bytes after its cursor, and whether its segments were compacted past the cursor.
pub fn lag(store: &Path, origin: &str, cursor: Option<(u64, u64)>, head_segment: u64, head_bytes: u64, head_events: u64) -> (u64, u64, bool) {
    let directory = store_paths(store).origins.join(origin).join("segments");
    let sizes = segments_of(&directory);
    let (segment, bytes) = cursor.unwrap_or((sizes.keys().next().copied().unwrap_or(head_segment), 0));
    if cursor.is_some() && segment < head_segment && !sizes.contains_key(&segment) { return (0, 0, true); }
    let (mut behind, mut events) = (0u64, 0u64);
    let total: u64 = sizes.iter().map(|(number, size)| if *number == head_segment { head_bytes } else { *size }).sum();
    for number in segment..=head_segment {
        let end = if number == head_segment { head_bytes } else { sizes.get(&number).copied().unwrap_or(0) };
        let start = if number == segment { bytes.min(end) } else { 0 };
        behind += end - start;
    }
    if behind <= COUNT_LIMIT { for number in segment..=head_segment { let end = if number == head_segment { head_bytes } else { sizes.get(&number).copied().unwrap_or(0) }; events += newlines(&directory.join(format!("{number:012}.jsonl")), if number == segment { bytes.min(end) } else { 0 }, end); } }
    else if total > 0 { events = (head_events as f64 * behind as f64 / total as f64) as u64; }
    (events, behind, false)
}

/// 🗃️ The facts the local state and the store give.
pub struct Facts { pub files: u64, pub incoming: u64, pub lost: u64, pub held: Option<Value>, pub refused_paths: Value, pub git: Value, pub origins: Vec<Value>, pub store: Value, pub latency: Value, pub retired: Value, pub disk: Value, pub state: Option<Loaded> }

fn disk_of(worktree: &Path, incoming: f64) -> Value {
    let verdict = judge_apply(read_apply_space(worktree), incoming);
    if verdict.reserve == 0.0 { return Value::Null; }
    json!({"freeBytes": verdict.free.max(0.0).floor() as u64, "reserveBytes": verdict.reserve as u64, "short": verdict.short})
}

fn git_of(worktree: &Path, state: Option<&Loaded>, attested: &Value) -> Value {
    let present = std::env::var_os("PATH").is_some_and(|paths| std::env::split_paths(&paths).any(|directory| directory.join(if cfg!(windows) { "git.exe" } else { "git" }).is_file()));
    let tree = attested["indexTree"].as_str().map(str::to_owned);
    let (shared, reason) = if !present { (false, "no-git") } else if !worktree.join(".git").exists() { (false, "no-repository") } else if state.is_some_and(|loaded| !loaded.files.contains_key(".cache/f/index-base")) { (false, "waiting-for-base") } else { (true, "shared") };
    json!({"shared": shared, "reason": reason, "indexTree": if shared { tree } else { None }})
}

fn store_of(store: &Path, reachable: bool, now: u64) -> Value {
    if !reachable { return Value::Null; }
    let (mut origins, mut segments, mut bytes) = (0u64, 0u64, 0u64);
    for origin in list_origins(store).unwrap_or_default() {
        origins += 1;
        for size in segments_of(&store_paths(store).origins.join(&origin).join("segments")).values() { segments += 1; bytes += size; }
    }
    let mut newest: Option<(String, String, u64)> = None;
    for origin in fs::read_dir(store_paths(store).snapshots).into_iter().flatten().flatten() {
        for file in fs::read_dir(origin.path()).into_iter().flatten().flatten() {
            let (name, size) = (file.file_name().to_string_lossy().into_owned(), file.metadata().map_or(0, |meta| meta.len()));
            if newest.as_ref().is_none_or(|held| name > held.1) { newest = Some((origin.file_name().to_string_lossy().into_owned(), name, size)); }
        }
    }
    let snapshot = newest.map_or(Value::Null, |(origin, name, size)| json!({"origin": origin, "ageSeconds": now.saturating_sub(name.get(..13).and_then(|digits| digits.parse::<u64>().ok()).unwrap_or(now)) / 1000, "bytes": size}));
    json!({"journal": {"origins": origins, "segments": segments, "bytes": bytes}, "snapshot": snapshot, "last": Value::Null})
}

fn ignore_of(worktree: &Path) -> Ignore { Ignore::compile(&fs::read_to_string(worktree.join(".gitignore")).unwrap_or_default(), false) }

/// 🚚️ Whether the follow pass of this machine applies a head row: the rows of paths it does not share stay recorded on purpose and are no backlog.
fn applies(path: &str, operation: &Operation, ignore: &Ignore) -> bool { matches!(operation, Operation::Delete) || shared(path, false, ignore) }

/// 🧱️ The files without a base that the publish pass holds back (`.cache/f/held-puts.json`), `None` when it holds none.
fn held_of(local: &Path) -> Option<Value> { json_of(&local.join("held-puts.json")).filter(|value| value["version"] == 1) }

/// 🔍️ Counts the paths whose file differs from what this replica holds or that were never published (`--deep`); stops with `None` when cancelled.
pub fn outgoing(worktree: &Path, state: &Loaded, cancelled: &dyn Fn() -> bool) -> Option<u64> {
    let ignore = ignore_of(worktree);
    let (mut count, mut seen) = (0u64, std::collections::HashSet::new());
    fn walk(root: &Path, directory: &Path, out: &mut Vec<String>, cancelled: &dyn Fn() -> bool) -> bool {
        for item in fs::read_dir(directory).into_iter().flatten().flatten() {
            if cancelled() { return false; }
            let path = item.path();
            let Ok(relative) = path.strip_prefix(root) else { continue };
            let name = relative.to_string_lossy().replace('\\', "/");
            if name == ".cache" || name == ".git" { continue; }
            if item.file_type().is_ok_and(|kind| kind.is_dir()) { if !walk(root, &path, out, cancelled) { return false; } } else { out.push(name); }
        }
        true
    }
    let mut paths = Vec::new();
    if !walk(worktree, worktree, &mut paths, cancelled) { return None; }
    for path in paths {
        if !shared(&path, false, &ignore) { continue; }
        seen.insert(path.clone());
        let target = path.split('/').fold(worktree.to_owned(), |base, part| base.join(part));
        let Ok(meta) = fs::symlink_metadata(&target) else { continue };
        let same = state.files.get(&path).is_some_and(|known| match &known.entry.operation {
            Operation::Put { bytes, .. } => meta.is_file() && meta.len() == *bytes && meta.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).is_some_and(|span| (span.as_secs() as f64 * 1000.0 + f64::from(span.subsec_nanos()) / 1e6 - known.mtime_ms).abs() < 1.0),
            Operation::Link { target: link } => meta.file_type().is_symlink() && fs::read_link(&target).is_ok_and(|read| read.to_string_lossy() == *link),
            Operation::Delete => false,
        });
        if !same { count += 1; }
    }
    count += state.files.iter().filter(|(path, known)| !matches!(known.entry.operation, Operation::Delete) && !seen.contains(*path) && !path.starts_with(".git/") && !path.starts_with(".cache/f/index-")).count() as u64;
    Some(count)
}

/// 🗃️ Gathers every fact; unreadable parts are null or empty, never an error.
pub fn gather(worktree: &Path, store: &Path, origin: &str, reachable: bool, now: u64) -> Facts {
    let state = load_state(worktree).ok().flatten();
    let local = worktree.join(".cache").join("f");
    let ignore = ignore_of(worktree);
    let waiting = || state.iter().flat_map(|loaded| loaded.manifest.iter().filter(|(path, entry)| loaded.files.get(*path).is_none_or(|known| known.entry.hlc != entry.hlc))).filter(|(path, entry)| applies(path, &entry.operation, &ignore));
    let incoming = waiting().count() as u64;
    let incoming_bytes: f64 = waiting().filter_map(|(_, entry)| match &entry.operation { Operation::Put { bytes, .. } => Some(*bytes as f64), _ => None }).sum();
    let attested = if reachable { json_of(&store_paths(store).origins.join(origin).join("attest.json")).unwrap_or(Value::Null) } else { Value::Null };
    let refused = json_of(&local.join("refused-paths.json")).filter(|value| value["version"] == 1).unwrap_or_else(|| json!({"version": 1, "total": 0, "recent": []}));
    let mut origins = Vec::new();
    let mut retired = Value::Null;
    if reachable {
        let retirements: BTreeMap<String, Value> = list_origins(store).unwrap_or_default().into_iter().filter_map(|name| Some((name.clone(), json_of(&store_paths(store).origins.join(&name).join("retired.json"))?))).collect();
        if let Some(record) = retirements.get(origin).filter(|record| record["retired"] == true) { retired = json!({"by": record["by"], "reason": record["reason"], "wallMs": record["wallMs"]}); }
        for name in list_origins(store).unwrap_or_default() {
            let Ok(Some(head)) = read_head(store, &name) else { continue };
            let is_retired = retirements.get(&name).is_some_and(|record| record["retired"] == true);
            let cursor = state.as_ref().and_then(|loaded| loaded.cursors.get(&name)).map(|cursor| (cursor.segment, cursor.bytes));
            let (events, bytes, rejoin) = if name == origin || is_retired { (0, 0, false) } else { lag(store, &name, cursor, head.segment, head.bytes, head.events) };
            origins.push(json!({"origin": name, "behindEvents": events, "behindBytes": bytes, "lastHlc": head.hlc, "ageSeconds": parse_hlc(&head.hlc).ok().map(|parsed| now.saturating_sub(parsed.ms) / 1000), "rejoinRequired": rejoin, "retired": is_retired}));
        }
    }
    Facts { files: state.as_ref().map_or(0, |loaded| loaded.files.len() as u64), incoming, lost: files_below(&local.join("lost")), held: held_of(&local), refused_paths: refused, git: git_of(worktree, state.as_ref(), &attested), origins, store: store_of(store, reachable, now), latency: attested.get("latency").cloned().unwrap_or(Value::Null), retired, disk: disk_of(worktree, incoming_bytes), state }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
