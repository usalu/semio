//! 📮️ The stage register of the shared git index: the archivist publishes its stage as a base tree and entry registers, a member follows by adopting the archivist's tree, and every step records its health in `.cache/f/git-index.json`. The state of one worktree lives in a `Stage`; the replica reaches its tables only through the `Host` trait.
//! @see ../🧬️schema/🔣️.json

use crate::{
    guards::unsafe_links,
    heal::{git_present, normalise_git_config, rebase_requested, unmerged, Tracked},
    plumbing::{change_of, diff_tree, empty_tree, fold_registers, missing_objects, observe_tree, read_tree, tree_of, update_index, write_tree, Change, Operation, Register},
    runner::{text, token, Run, Runner},
    stage_retry_delay, timing, INDEX_BASE, INDEX_PREFIX,
};
use semio_framework_replica_boundary::policy::refuse_path;
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, fs, io::Write, path::{Path, PathBuf}, sync::Mutex};

/// 📣️ One register write the replica must emit: a link with its target or a delete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event { pub link: bool, pub path: String, pub target: Option<String> }

/// 🗣️ One thing the stage tells the replica's log.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Say { pub event: &'static str, pub reason: Option<String>, pub path: Option<String>, pub count: Option<usize>, pub lost: Option<String>, pub seconds: Option<u64> }

/// 🔌️ What the stage needs of a replica: its role, the manifest winners of the realm, the registers it published or applied, the queued items and the writes.
pub trait Host {
    /// 📂️ The worktree.
    fn worktree(&self) -> &Path;
    /// 🖥️ Whether this machine is the group server (the archivist's machine).
    fn server(&self) -> bool;
    /// 🏛️ The origin id of the archivist.
    fn archivist(&self) -> String;
    /// 🕰️ The clock in milliseconds.
    fn now(&self) -> u64;
    /// 🏷️ The base register.
    fn base(&self) -> Option<Register>;
    /// 🗂️ Every manifest winner of the realm.
    fn each(&self) -> Vec<(String, Register)>;
    /// 🤝️ The registers this machine published or applied.
    fn held(&self) -> Vec<(String, Register)>;
    /// ⏳️ The queued realm items.
    fn pending(&self) -> BTreeMap<String, Register>;
    /// 📦️ Prepares the objects of a publish; `None` when the host has no preparation.
    fn prepare_stage_inputs(&self, _oids: &[String], _paths: &[String]) -> Option<bool> { None }
    /// 📤️ Emits register writes and returns their clocks; `None` when refused.
    fn emit(&self, events: &[Event]) -> Option<Vec<String>>;
    /// ✅️ Marks registers applied.
    fn settle(&self, paths: &[String]);
    /// ⏳️ Queues registers again.
    fn enqueue(&self, paths: &[String]);
    /// 🗣️ Tells the log.
    fn say(&self, event: Say);
}

/// 📒️ What a publish did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Publish { pub published: usize, pub base: bool, pub waiting: bool }

/// 🧩️ What an apply did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Apply { pub applied: usize, pub queued: usize }

/// 🔎️ The comparison of the stage with the fold of the registers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verify { pub ok: bool, pub skipped: bool, pub expected: Option<String>, pub actual: Option<String> }

/// 🚦️ Whether stage sharing works (`shared`), waits (`waiting`) or needs attention (`degraded`), with the reason and the first eight missing objects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Health { pub state: String, pub reason: Option<String>, pub waiting_for: Vec<String> }

const REASONS: [&str; 8] = ["waiting-for-base", "objects-missing", "unmerged", "write-tree-failed", "git-failed", "index-busy", "index-lock-stale", "backup-failed"];
const OWNED: [&str; 8] = ["objects-missing", "index-busy", "index-lock-stale", "git-failed", "backup-failed", "waiting-for-base", "unmerged", "write-tree-failed"];
const NAMED_OBJECTS: usize = 8;
const KEPT_STAGES: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Record { state: String, reason: Option<String>, since: u64, waiting_for: Vec<String>, applying: Option<(bool, Vec<String>)> }

impl Record {
    fn idle() -> Self { Self { state: "shared".into(), reason: None, since: 0, waiting_for: Vec::new(), applying: None } }
    fn health(&self) -> Health { Health { state: self.state.clone(), reason: self.reason.clone(), waiting_for: self.waiting_for.clone() } }
    fn to_json(&self) -> Value {
        let mut value = json!({"version": 1, "state": self.state, "reason": self.reason, "since": self.since, "applying": self.applying.as_ref().map(|(base, paths)| json!({"base": base, "paths": paths}))});
        if !self.waiting_for.is_empty() { value["waitingFor"] = json!(self.waiting_for); }
        value
    }
    fn from_json(value: &Value) -> Option<Self> {
        let state = value.get("state")?.as_str()?;
        let reason = match value.get("reason")? { Value::Null => None, Value::String(reason) => Some(reason.clone()), _ => return None };
        let stated = (state == "shared" && reason.is_none()) || ((state == "waiting" || state == "degraded") && reason.as_deref().is_some_and(|reason| REASONS.contains(&reason)));
        let applying = match value.get("applying")? {
            Value::Null => None,
            item => Some((item.get("base")?.as_bool()?, item.get("paths")?.as_array()?.iter().map(|path| path.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()?)),
        };
        let waiting_for = match value.get("waitingFor") {
            None => Vec::new(),
            Some(list) => list.as_array().filter(|list| list.len() <= NAMED_OBJECTS)?.iter().map(|oid| oid.as_str().filter(|oid| crate::runner::is_oid(oid)).map(str::to_owned)).collect::<Option<Vec<_>>>()?,
        };
        let since = value.get("since")?.as_u64()?;
        (value.get("version")?.as_u64() == Some(1) && stated).then(|| Self { state: state.to_owned(), reason, since, waiting_for, applying })
    }
}

#[derive(Clone, Debug)]
struct Known { tree: Option<String>, base_hlc: Option<String> }

#[derive(Clone, Debug, Default)]
struct Loose { path: PathBuf, objects: BTreeMap<String, String>, stamp: Option<String> }

#[derive(Clone, Debug, Default)]
struct ApplyRetry { base_hlc: String, registers: BTreeMap<String, String>, loose: BTreeMap<String, Loose> }

#[derive(Clone, Debug, Default)]
struct Retry { until: u64, attempts: u64, apply: Option<ApplyRetry> }

#[derive(Default)]
struct State { memory: Option<Known>, record: Option<Record>, retry: Option<Retry>, tree: Option<(String, String)>, signature: Option<String> }

/// 🧾️ The stat signature of `.git/index` (inode, size, modification time in nanoseconds; empty without an index).
pub fn index_signature(worktree: &Path) -> String { fs::metadata(worktree.join(".git").join("index")).map_or_else(|_| String::new(), |info| stamp_of(&info)) }

fn stamp_of(info: &fs::Metadata) -> String {
    let nanos = info.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |elapsed| elapsed.as_nanos());
    #[cfg(unix)]
    let inode = std::os::unix::fs::MetadataExt::ino(info);
    #[cfg(not(unix))]
    let inode = 0u64;
    format!("{inode}:{}:{nanos}", info.len())
}

fn stat_stamp(path: &Path) -> String { fs::metadata(path).map_or_else(|_| "-".to_owned(), |info| stamp_of(&info)) }

fn stage_file(worktree: &Path) -> PathBuf { worktree.join(".cache").join("f").join("git-index.json") }

fn lost_directory(worktree: &Path) -> PathBuf { worktree.join(".cache").join("f").join("lost") }

fn rebase_file(worktree: &Path) -> PathBuf { worktree.join(".cache").join("f").join("index-rebase") }

/// 🚥️ Reads the stage health the running replica recorded in `.cache/f/git-index.json`; `shared` when there is no usable record.
pub fn stage_health(worktree: &Path) -> Health {
    fs::read_to_string(stage_file(worktree)).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| Record::from_json(&value)).map_or_else(|| Record::idle().health(), |record| record.health())
}

fn at_index(index: &Path) -> Run<'_> { Run { index: Some(index), ..Run::default() } }

fn representable(path: &str) -> bool { !path.is_empty() && !path.contains(['\\', '\0']) && !path.split('/').any(|part| matches!(part, "" | "." | ".." | ".git")) && path.encode_utf16().count() <= 1000 && refuse_path(path).is_none() }

fn archived(host: &dyn Host, path: &str, entry: &Register) -> bool { path == INDEX_BASE || entry.hlc.get(21..).unwrap_or("") == host.archivist() }

fn author_change(host: &dyn Host, base_hlc: &str, path: &str, entry: &Register) -> Option<Change> { (path.starts_with(INDEX_PREFIX) && entry.hlc.as_str() > base_hlc && archived(host, path, entry)).then(|| change_of(path, entry)).flatten() }

fn registers_of(host: &dyn Host, items: Vec<(String, Register)>) -> Vec<(String, Register)> { items.into_iter().filter(|(path, entry)| archived(host, path, entry)).collect() }

fn gitlink_or_removal(change: &Change) -> bool { change.mode == "000000" || change.mode == "160000" }

/// 🧱️ Names the objects the index file refers to that the repository does not hold (every entry but gitlinks).
fn stage_missing(runner: &dyn Runner, worktree: &Path, index: &Path, cancelled: &dyn Fn() -> bool) -> Option<Vec<String>> {
    let listing = runner.run(worktree, &["ls-files", "-s", "-z"], &at_index(index), cancelled).filter(|done| done.code == 0)?;
    let mut oids: BTreeSet<String> = BTreeSet::new();
    for record in String::from_utf8_lossy(&listing.out).split('\0') {
        let Some(cut) = record.find('\t') else { continue };
        let mut head = record[..cut].split(' ');
        if let (Some(mode), Some(oid)) = (head.next(), head.next()) { if mode != "160000" { oids.insert(oid.to_owned()); } }
    }
    missing_objects(runner, worktree, &oids.into_iter().collect::<Vec<_>>(), cancelled)
}

fn missing_base_trees(runner: &dyn Runner, worktree: &Path, base: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<String>> {
    let listing = runner.run(worktree, &["rev-list", "--objects", "--no-object-names", "--missing=print", "--filter=blob:none", base], &Run::default(), cancelled).filter(|done| done.code == 0)?;
    Some(String::from_utf8_lossy(&listing.out).lines().filter_map(|line| line.strip_prefix('?')).filter(|oid| crate::runner::is_oid(oid)).map(str::to_owned).collect())
}

/// 🧮️ Folds the base tree and the entries in a temporary index; `diagnose` names the missing objects when it fails.
fn fold_diag(runner: &dyn Runner, worktree: &Path, base_tree: &str, entries: &[Change], diagnose: bool, cancelled: &dyn Fn() -> bool) -> (Option<String>, Vec<String>) {
    let directory = worktree.join(".cache").join("f").join("tmp");
    let _ = fs::create_dir_all(&directory);
    let index = directory.join(format!("index-{}", token()));
    let result = (|| {
        if !read_tree(runner, worktree, base_tree, &at_index(&index), cancelled) { return (None, if diagnose { missing_base_trees(runner, worktree, base_tree, cancelled).unwrap_or_default() } else { Vec::new() }); }
        if !update_index(runner, worktree, entries, &Run { index: Some(&index), hash: Some(base_tree.len()), ..Run::default() }, cancelled) { return (None, Vec::new()); }
        let tree = write_tree(runner, worktree, &at_index(&index), cancelled);
        let missing = if tree.is_none() && diagnose { stage_missing(runner, worktree, &index, cancelled).unwrap_or_default() } else { Vec::new() };
        (tree, missing)
    })();
    let _ = fs::remove_file(&index);
    let _ = fs::remove_file(format!("{}.lock", index.display()));
    result
}

struct Failure { reason: &'static str, missing: Vec<String> }

fn failure(reason: &'static str) -> Failure { Failure { reason, missing: Vec::new() } }

fn lock_age(worktree: &Path, now: u64) -> Option<u64> {
    let modified = fs::metadata(worktree.join(".git").join("index.lock")).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u64;
    Some(now.saturating_sub(modified))
}

/// 📮️ How a snapshot of the index is observed: `write-tree` of the private copy, or the observed object directory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Observer { Write, Observe }

fn observe_with(observer: Observer, runner: &dyn Runner, worktree: &Path, options: &Run<'_>, cancelled: &dyn Fn() -> bool) -> Option<String> {
    match observer { Observer::Write => write_tree(runner, worktree, options, cancelled), Observer::Observe => observe_tree(runner, worktree, options, cancelled) }
}

/// 📮️ The state of the stage of one worktree.
#[derive(Default)]
pub struct Stage { state: Mutex<State> }

impl Stage {
    fn with<T>(&self, change: impl FnOnce(&mut State) -> T) -> T { change(&mut self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())) }

    fn record(&self, worktree: &Path) -> Record {
        if let Some(record) = self.with(|state| state.record.clone()) { return record; }
        let record = fs::read_to_string(stage_file(worktree)).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| Record::from_json(&value)).unwrap_or_else(Record::idle);
        self.with(|state| state.record = Some(record.clone()));
        record
    }

    fn write_record(&self, worktree: &Path, record: Record) {
        self.with(|state| state.record = Some(record.clone()));
        let (file, temporary) = (stage_file(worktree), stage_file(worktree).with_extension(format!("json.{}", token())));
        let _ = fs::create_dir_all(worktree.join(".cache").join("f"));
        let written = fs::File::create(&temporary).and_then(|mut handle| { handle.write_all(record.to_json().to_string().as_bytes())?; handle.sync_all() }).and_then(|()| fs::rename(&temporary, &file));
        if written.is_err() { let _ = fs::remove_file(&temporary); }
    }

    /// 🚦️ The stage health this process recorded last, from memory; `None` before it recorded one.
    pub fn recorded(&self) -> Option<Health> { self.with(|state| state.record.as_ref().map(Record::health)) }

    /// 🔏️ Whether the index still has the signature certified by publication or comparison with the register tree.
    pub fn index_certified(&self, worktree: &Path) -> bool { self.with(|state| state.signature.clone()).is_some_and(|signature| !signature.is_empty() && index_signature(worktree) == signature) }

    fn set_health(&self, host: &dyn Host, state: &str, reason: Option<&str>, seconds: Option<u64>, waiting_for: &[String]) {
        let current = self.record(host.worktree());
        let mut named: Vec<String> = waiting_for.iter().cloned().collect::<BTreeSet<_>>().into_iter().take(NAMED_OBJECTS).collect();
        if state == "shared" { named.clear(); }
        let same = current.state == state && current.reason.as_deref() == reason;
        if same && current.waiting_for == named { return; }
        self.write_record(host.worktree(), Record { state: state.to_owned(), reason: reason.map(str::to_owned), since: if same { current.since } else { host.now() }, waiting_for: named, applying: current.applying.clone() });
        if same { return; }
        if state == "shared" { host.say(Say { event: "repaired", reason: Some(current.reason.unwrap_or_else(|| "shared".into())), ..Say::default() }); }
        else { host.say(Say { event: "blocked", reason: reason.map(str::to_owned), seconds, ..Say::default() }); }
    }

    fn clear_health(&self, host: &dyn Host, owned: &[&str]) {
        if self.record(host.worktree()).reason.is_some_and(|reason| owned.contains(&reason.as_str())) { self.set_health(host, "shared", None, None, &[]); }
    }

    fn mark(&self, worktree: &Path, applying: Option<(bool, Vec<String>)>) {
        let current = self.record(worktree);
        if applying.is_none() && current.applying.is_none() { return; }
        self.write_record(worktree, Record { applying, ..current });
    }

    fn backoff(&self, host: &dyn Host, reason: &str, apply: Option<ApplyRetry>, waiting_for: &[String]) {
        let worktree = host.worktree();
        let attempts = self.with(|state| state.retry.as_ref().map_or(0, |retry| retry.attempts)) + 1;
        let age = (reason == "index-busy").then(|| lock_age(worktree, host.now())).flatten();
        let stale = age.is_some_and(|age| age > timing("staleLockMilliseconds"));
        if stale && !host.server() {
            let _ = fs::remove_file(worktree.join(".git").join("index.lock"));
            self.with(|state| state.retry = None);
            host.say(Say { event: "repaired", reason: Some("index-lock-stale".into()), seconds: age.map(|age| age / 1000), ..Say::default() });
            return;
        }
        self.with(|state| state.retry = Some(Retry { until: host.now() + stage_retry_delay(attempts), attempts, apply }));
        if reason != "backup-failed" { self.set_health(host, if stale { "degraded" } else { "waiting" }, Some(if stale { "index-lock-stale" } else { reason }), age.map(|age| age / 1000), if reason == "objects-missing" { waiting_for } else { &[] }); }
    }

    fn apply_retry(&self, host: &dyn Host, base_hlc: &str, pending: &BTreeMap<String, Register>, missing: &[String]) -> ApplyRetry {
        let previous = self.with(|state| state.retry.as_ref().and_then(|retry| retry.apply.clone()));
        let mut found = ApplyRetry { base_hlc: base_hlc.to_owned(), ..ApplyRetry::default() };
        for (path, entry) in pending { if author_change(host, base_hlc, path, entry).is_some() { found.registers.insert(path.clone(), entry.hlc.clone()); } }
        for oid in missing {
            let (prefix, name) = (oid[..2].to_owned(), oid[2..].to_owned());
            let group = found.loose.entry(prefix.clone()).or_insert_with(|| Loose { path: host.worktree().join(".git").join("objects").join(&prefix), ..Loose::default() });
            let before = previous.as_ref().and_then(|apply| apply.loose.get(&prefix)).and_then(|loose| loose.objects.get(&name)).cloned().unwrap_or_else(|| "-".to_owned());
            group.objects.insert(name, before);
        }
        found
    }

    fn apply_waiting(&self, host: &dyn Host, pending: &BTreeMap<String, Register>) -> bool {
        let Some(retry) = self.with(|state| state.retry.clone()) else { return false };
        if host.now() >= retry.until { return false; }
        let Some(mut waiting) = retry.apply else { return true };
        if host.base().map(|base| base.hlc) != Some(waiting.base_hlc.clone()) { return false; }
        let mut matches = 0;
        for (path, entry) in pending {
            if waiting.registers.get(path) == Some(&entry.hlc) { matches += 1; }
            else if author_change(host, &waiting.base_hlc, path, entry).is_some() { return false; }
        }
        if matches != waiting.registers.len() { return false; }
        let mut arrived = false;
        for group in waiting.loose.values_mut() {
            let stamp = stat_stamp(&group.path);
            if group.stamp.as_deref() == Some(stamp.as_str()) { continue; }
            for (name, before) in group.objects.iter_mut() {
                let after = if stamp == "-" { "-".to_owned() } else { stat_stamp(&group.path.join(name)) };
                if after != "-" && *before != after { arrived = true; }
                *before = after;
            }
            group.stamp = Some(stamp);
        }
        self.with(|state| if let Some(retry) = state.retry.as_mut() { retry.apply = Some(waiting); });
        !arrived
    }

    fn fold_all(&self, runner: &dyn Runner, host: &dyn Host, cancelled: &dyn Fn() -> bool) -> Option<String> {
        let base = host.base()?;
        fold_registers(runner, host.worktree(), &base, &registers_of(host, host.each()), cancelled)
    }

    fn known_of(&self, runner: &dyn Runner, host: &dyn Host, cancelled: &dyn Fn() -> bool) -> Option<Known> {
        if let Some(cached) = self.with(|state| state.memory.clone()) { return Some(cached); }
        let held = registers_of(host, host.held());
        let Some(base) = held.iter().find(|(path, _)| path == INDEX_BASE).map(|(_, entry)| entry.clone()).filter(|entry| tree_of(entry).is_some()) else { return Some(Known { tree: None, base_hlc: None }) };
        let tree = fold_registers(runner, host.worktree(), &base, &held, cancelled)?;
        let value = Known { tree: Some(tree), base_hlc: Some(base.hlc.clone()) };
        self.with(|state| state.memory = Some(value.clone()));
        Some(value)
    }

    fn remember(&self, worktree: &Path, tree: &str, base_hlc: &str) {
        let signature = index_signature(worktree);
        self.with(|state| { state.memory = Some(Known { tree: Some(tree.to_owned()), base_hlc: Some(base_hlc.to_owned()) }); state.signature = Some(signature); });
    }

    /// 🔏️ Certifies a stable on-disk index through a private copy without taking its writer lock; `Err` carries the observation reason (`None` when the call was cancelled).
    pub fn snapshot(&self, runner: &dyn Runner, worktree: &Path, signature: &str, require_lock: bool, allow_absent: bool, observer: Observer, cancelled: &dyn Fn() -> bool) -> Result<String, Option<&'static str>> {
        let source = worktree.join(".git").join("index");
        let lock = PathBuf::from(format!("{}.lock", source.display()));
        let failed = || Err(Some(if lock.is_file() { "locked-snapshot-failed" } else { "write-tree-failed" }));
        if cancelled() { return Err(None); }
        if signature.is_empty() && (!allow_absent || source.exists()) { return Err(Some("index-missing")); }
        if require_lock && !lock.is_file() { return Err(Some("write-tree-failed")); }
        if index_signature(worktree) != signature { return Err(Some("index-changed")); }
        if let Some((cached, tree)) = self.with(|state| state.tree.clone()) { if !signature.is_empty() && cached == signature { return Ok(tree); } }
        let directory = worktree.join(".cache").join("f").join("tmp");
        let index = directory.join(format!("index-observe-{}", token()));
        let result = (|| {
            if fs::create_dir_all(&directory).is_err() { return failed(); }
            if !signature.is_empty() && fs::copy(&source, &index).is_err() { return failed(); }
            if index_signature(worktree) != signature { return Err(Some("index-changed")); }
            let tree = observe_with(observer, runner, worktree, &at_index(&index), cancelled);
            if cancelled() { return Err(None); }
            if index_signature(worktree) != signature { return Err(Some("index-changed")); }
            let Some(tree) = tree else { return failed() };
            if !signature.is_empty() { self.with(|state| state.tree = Some((signature.to_owned(), tree.clone()))); }
            Ok(tree)
        })();
        let _ = fs::remove_file(&index);
        let _ = fs::remove_file(format!("{}.lock", index.display()));
        result
    }

    fn keep_stage(&self, host: &dyn Host, differing: usize) -> bool {
        let lost = lost_directory(host.worktree());
        let name = format!("index-{}-{}", host.now(), token());
        if fs::create_dir_all(&lost).and_then(|()| fs::copy(host.worktree().join(".git").join("index"), lost.join(&name)).map(|_| ())).is_err() { self.set_health(host, "degraded", Some("backup-failed"), None, &[]); return false; }
        host.say(Say { event: "overwritten", reason: Some("local-stage-replaced".into()), count: Some(differing), lost: Some(format!("lost/{name}")), ..Say::default() });
        let mut old: Vec<String> = fs::read_dir(&lost).map(|list| list.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).filter(|item| item.starts_with("index-")).collect()).unwrap_or_default();
        old.sort();
        let drop = old.len().saturating_sub(KEPT_STAGES);
        for item in &old[..drop] { let _ = fs::remove_file(lost.join(item)); }
        true
    }

    fn build_stage(&self, runner: &dyn Runner, host: &dyn Host, tree: &str, work: &Path, cancelled: &dyn Fn() -> bool) -> Option<Failure> {
        let worktree = host.worktree();
        let index = worktree.join(".git").join("index");
        let mut built = false;
        if index.is_file() {
            let _ = fs::copy(&index, work);
            built = runner.run(worktree, &["read-tree", "-m", tree], &at_index(work), cancelled).is_some_and(|done| done.code == 0);
            if !built { let _ = fs::remove_file(work); }
        }
        if !built && !read_tree(runner, worktree, tree, &at_index(work), cancelled) { return Some(failure("objects-missing")); }
        let _ = runner.run(worktree, &["update-index", "-q", "--refresh", "--ignore-missing"], &at_index(work), cancelled);
        let absent = stage_missing(runner, worktree, work, cancelled);
        if let Some(absent) = absent.as_ref().filter(|absent| !absent.is_empty()) { return Some(Failure { reason: "objects-missing", missing: absent.clone() }); }
        (absent.is_none() || write_tree(runner, worktree, &at_index(work), cancelled).as_deref() != Some(tree)).then(|| failure("objects-missing"))
    }

    fn adopt_stage(&self, runner: &dyn Runner, host: &dyn Host, tree: &str, local: Option<&str>, cancelled: &dyn Fn() -> bool) -> Option<Failure> {
        let worktree = host.worktree();
        let index = worktree.join(".git").join("index");
        let lock = PathBuf::from(format!("{}.lock", index.display()));
        let mut handle = match fs::OpenOptions::new().write(true).create_new(true).open(&lock) { Ok(handle) => handle, Err(error) => return Some(failure(if error.kind() == std::io::ErrorKind::AlreadyExists { "index-busy" } else { "git-failed" })) };
        let directory = worktree.join(".cache").join("f").join("tmp");
        let work = directory.join(format!("index-adopt-{}", token()));
        let mut placed = false;
        let result = (|| {
            fs::create_dir_all(&directory).map_err(|_| failure("git-failed"))?;
            if let Some(found) = self.build_stage(runner, host, tree, &work, cancelled) { return Err(found); }
            if !host.server() && cancelled() { return Err(failure("git-failed")); }
            if index.is_file() {
                let differing = local.map_or(0, |local| diff_tree(runner, worktree, Some(local), tree, cancelled).map_or(0, |list| list.len()));
                if !self.keep_stage(host, differing) { return Err(failure("backup-failed")); }
            }
            let bytes = fs::read(&work).map_err(|_| failure("git-failed"))?;
            handle.write_all(&bytes).and_then(|()| handle.sync_all()).map_err(|_| failure("git-failed"))?;
            if !host.server() && cancelled() { return Err(failure("git-failed")); }
            fs::rename(&lock, &index).map_err(|_| failure("git-failed"))?;
            placed = true;
            Ok(())
        })();
        let _ = fs::remove_file(&work);
        let _ = fs::remove_file(format!("{}.lock", work.display()));
        if !placed { let _ = fs::remove_file(&lock); }
        result.err()
    }

    fn restore_stage(&self, runner: &dyn Runner, host: &dyn Host, cancelled: &dyn Fn() -> bool) -> Publish {
        let none = Publish::default();
        let known = self.known_of(runner, host, cancelled);
        let Some(base) = host.base() else { return none };
        if known.as_ref().is_some_and(|known| known.tree.is_none()) { return none; }
        let target = self.fold_all(runner, host, cancelled);
        let (Some(_), Some(target)) = (known.as_ref(), target) else { self.set_health(host, "waiting", Some("objects-missing"), None, &tree_of(&base).into_iter().collect::<Vec<_>>()); return Publish { waiting: true, ..none } };
        if target == empty_tree(runner, host.worktree(), cancelled) { return none; }
        if let Some(failed) = self.adopt_stage(runner, host, &target, None, cancelled) { self.backoff(host, failed.reason, None, &[]); return Publish { waiting: true, ..none }; }
        self.remember(host.worktree(), &target, &base.hlc);
        self.with(|state| state.retry = None);
        host.say(Say { event: "repaired", reason: Some("index-missing".into()), ..Say::default() });
        none
    }

    fn follow_stage(&self, runner: &dyn Runner, host: &dyn Host, before: &str, pending: &BTreeMap<String, Register>, cancelled: &dyn Fn() -> bool) -> Publish {
        let (none, worktree) = (Publish::default(), host.worktree());
        if !pending.is_empty() { return none; }
        let waiting = Publish { waiting: true, ..none };
        let Some(base) = host.base().filter(|base| tree_of(base).is_some()) else { self.set_health(host, "waiting", Some("waiting-for-base"), None, &[]); return waiting };
        let Some(known) = self.known_of(runner, host, cancelled) else { self.set_health(host, "waiting", Some("objects-missing"), None, &tree_of(&base).into_iter().collect::<Vec<_>>()); return waiting };
        let Some(known_tree) = known.tree.clone() else { return waiting };
        if self.apply_waiting(host, pending) { return waiting; }
        let local = if before.is_empty() { None } else { self.snapshot(runner, worktree, before, false, false, Observer::Write, cancelled).ok() };
        let settled = index_signature(worktree);
        if cancelled() || settled != before { return waiting; }
        if local.as_deref() == Some(known_tree.as_str()) { self.with(|state| { state.signature = Some(settled); state.retry = None; }); self.clear_health(host, &OWNED); return none; }
        if let Some(failed) = self.adopt_stage(runner, host, &known_tree, local.as_deref(), cancelled) {
            let retry = (failed.reason == "objects-missing").then(|| self.apply_retry(host, &base.hlc, pending, &failed.missing));
            self.backoff(host, failed.reason, retry, &failed.missing);
            return waiting;
        }
        let signature = index_signature(worktree);
        self.with(|state| { state.memory = Some(known); state.signature = Some(signature); state.retry = None; });
        self.clear_health(host, &OWNED);
        host.say(Say { event: "applied", count: Some(1), reason: Some(if local.is_none() { "index-rebuilt" } else { "archivist-stage" }.into()), ..Say::default() });
        none
    }

    fn voided_by(&self, runner: &dyn Runner, host: &dyn Host, local: &str, cancelled: &dyn Fn() -> bool) -> Vec<(String, String, String)> {
        let Some(base) = host.base() else { return Vec::new() };
        let registers = registers_of(host, host.each());
        let folded = fold_registers(runner, host.worktree(), &base, &registers, cancelled);
        let Some(delta) = folded.and_then(|folded| diff_tree(runner, host.worktree(), Some(&folded), local, cancelled)) else { return Vec::new() };
        let changed: BTreeSet<String> = delta.into_iter().map(|change| change.path).collect();
        registers.iter().filter(|(path, entry)| path != INDEX_BASE && entry.hlc > base.hlc && changed.contains(&path[INDEX_PREFIX.len().min(path.len())..])).map(|(path, entry)| (path[INDEX_PREFIX.len()..].to_owned(), entry.hlc.get(21..).unwrap_or("").to_owned(), match &entry.operation { Operation::Delete => "absent".to_owned(), Operation::Link(target) => target.clone(), Operation::Put => String::new() })).collect()
    }

    fn keep_voided(&self, host: &dyn Host, voided: &[(String, String, String)]) -> Option<String> {
        let name = format!("rebase-{}-{}.tsv", host.now(), token());
        let lost = lost_directory(host.worktree());
        fs::create_dir_all(&lost).ok()?;
        fs::write(lost.join(&name), voided.iter().map(|(path, origin, was)| format!("{path}\t{origin}\t{was}\n")).collect::<String>()).ok()?;
        Some(format!("lost/{name}"))
    }

    /// 📤️ The publish step: only the archivist (the group server) publishes, a member follows. `prepare` is the object preparation of a staged publish.
    pub fn publish(&self, runner: &dyn Runner, host: &dyn Host, prepare: Option<&dyn Fn(&[String], &[String]) -> bool>, cancelled: &dyn Fn() -> bool) -> Publish {
        let (none, worktree) = (Publish::default(), host.worktree());
        let waiting = Publish { waiting: true, ..none };
        if (prepare.is_some() && !host.server()) || !git_present(runner, worktree, cancelled) { return none; }
        let before = index_signature(worktree);
        let asked = rebase_requested(worktree);
        if asked && !host.server() { let _ = fs::remove_file(rebase_file(worktree)); host.say(Say { event: "skipped", reason: Some("archivist-only".into()), ..Say::default() }); }
        let forced = asked && host.server();
        if !forced && !before.is_empty() && self.with(|state| state.signature.clone()).as_deref() == Some(before.as_str()) { return none; }
        if prepare.is_some() && (before.is_empty() || forced || host.base().and_then(|base| tree_of(&base)).is_none()) { return waiting; }
        let pending = host.pending();
        let mut marker = self.record(worktree).applying;
        if marker.is_some() && pending.is_empty() { self.mark(worktree, None); marker = None; }
        if marker.as_ref().is_some_and(|(base, _)| *base) && !forced { return waiting; }
        if !host.server() { return self.follow_stage(runner, host, &before, &pending, cancelled); }
        if before.is_empty() { return if forced { none } else { self.restore_stage(runner, host, cancelled) }; }
        let incremental = !forced && host.base().and_then(|base| tree_of(&base)).is_some();
        let cached = if incremental { self.with(|state| state.tree.clone()) } else { None };
        let cached_hit = cached.as_ref().filter(|(signature, _)| *signature == before).map(|(_, tree)| tree.clone());
        let locked = incremental && cached_hit.is_none() && worktree.join(".git").join("index.lock").is_file();
        let observed: Option<Option<String>> = if cached_hit.is_some() { Some(cached_hit) } else if locked { Some(self.snapshot(runner, worktree, &before, true, false, Observer::Write, cancelled).ok()) } else { None };
        let mut local = match &observed { Some(tree) => tree.clone(), None => write_tree(runner, worktree, &Run::default(), cancelled) };
        let mut settled = index_signature(worktree);
        if observed.is_none() && local.is_none() && incremental && settled == before { local = self.snapshot(runner, worktree, &before, true, false, Observer::Write, cancelled).ok(); }
        if (observed.is_some() && settled != before) || cancelled() { return waiting; }
        let Some(local) = local else {
            let conflicted = unmerged(runner, worktree, cancelled) > 0;
            self.set_health(host, "degraded", Some(if conflicted { "unmerged" } else { "write-tree-failed" }), None, &[]);
            return if conflicted { none } else { waiting };
        };
        self.clear_health(host, &["unmerged", "write-tree-failed", "git-failed"]);
        if settled == before { self.with(|state| state.tree = Some((settled.clone(), local.clone()))); }
        let base = host.base();
        let mut recertified = false;
        let mut current = |settled: &mut String| -> bool {
            if cancelled() { return false; }
            let actual = index_signature(worktree);
            if cancelled() { return false; }
            if actual == *settled { return true; }
            if !incremental || recertified { return false; }
            recertified = true;
            if self.snapshot(runner, worktree, &actual, false, false, Observer::Write, cancelled).ok().as_deref() != Some(local.as_str()) || cancelled() { return false; }
            *settled = actual;
            true
        };
        let mut publish_base = |reason: &str, settled: &mut String| -> Publish {
            if prepare.is_some() { return waiting; }
            let voided = if reason == "rebase" { self.voided_by(runner, host, &local, cancelled) } else { Vec::new() };
            if !current(settled) { return waiting; }
            let Some(hlcs) = host.emit(&[Event { link: true, path: INDEX_BASE.into(), target: Some(format!("tree {local}")) }]) else { return waiting };
            let signature = settled.clone();
            self.with(|state| { state.memory = Some(Known { tree: Some(local.clone()), base_hlc: hlcs.first().cloned() }); state.signature = Some(signature); });
            if forced { let _ = fs::remove_file(rebase_file(worktree)); }
            let lost = if voided.is_empty() { None } else { self.keep_voided(host, &voided) };
            host.say(Say { event: "published", path: Some(INDEX_BASE.into()), count: Some(voided.len()), reason: Some(reason.into()), lost, ..Say::default() });
            Publish { published: 1, base: true, waiting: false }
        };
        let Some(base) = base.filter(|base| tree_of(base).is_some()).filter(|_| !forced) else { return publish_base(if forced { "rebase" } else { "genesis" }, &mut settled) };
        let Some(known) = self.known_of(runner, host, cancelled) else { self.set_health(host, "waiting", Some("objects-missing"), None, &tree_of(&base).into_iter().collect::<Vec<_>>()); return waiting };
        let Some(known_tree) = known.tree.clone() else { return waiting };
        if known_tree == local { self.with(|state| state.signature = Some(settled.clone())); return none; }
        let Some(changes) = diff_tree(runner, worktree, Some(&known_tree), &local, cancelled) else { self.with(|state| state.memory = None); self.set_health(host, "degraded", Some("git-failed"), None, &[]); return waiting };
        let skip: BTreeSet<String> = marker.map(|(_, paths)| paths).unwrap_or_default().into_iter().collect();
        let links: Vec<Tracked> = changes.iter().filter(|change| change.mode == "120000" && !skip.contains(&change.path)).map(|change| Tracked { mode: change.mode.clone(), oid: change.oid.clone(), path: change.path.clone() }).collect();
        let unsafe_set: BTreeSet<String> = unsafe_links(runner, worktree, &links.iter().collect::<Vec<_>>(), cancelled).into_iter().collect();
        let host_prepare = |oids: &[String], paths: &[String]| host.prepare_stage_inputs(oids, paths);
        let preparing = prepare.is_some() || host_prepare(&[], &[]).is_some();
        let (mut events, mut objects, mut withheld) = (Vec::new(), BTreeSet::new(), 0usize);
        for change in &changes {
            if skip.contains(&change.path) { continue; }
            let reason = if !representable(&change.path) { Some("unrepresentable") } else if unsafe_set.contains(&change.path) { Some("unsafe-link") } else { None };
            if let Some(reason) = reason {
                if prepare.is_some() { return waiting; }
                withheld += 1;
                host.say(Say { event: "skipped", path: Some(change.path.clone()), reason: Some(reason.into()), ..Say::default() });
                continue;
            }
            let path = format!("{INDEX_PREFIX}{}", change.path);
            events.push(if change.mode == "000000" { Event { link: false, path, target: None } } else { Event { link: true, path, target: Some(format!("{} {}", change.mode, change.oid)) } });
            if !gitlink_or_removal(change) { objects.insert(change.oid.clone()); }
        }
        if withheld > 0 { return publish_base("unrepresentable", &mut settled); }
        if !events.is_empty() && preparing {
            if cancelled() { return waiting; }
            let (oids, paths): (Vec<String>, Vec<String>) = (objects.iter().cloned().collect(), events.iter().map(|event| event.path[INDEX_PREFIX.len()..].to_owned()).collect());
            let prepared = match prepare { Some(prepare) => prepare(&oids, &paths), None => host_prepare(&oids, &paths).unwrap_or(false) };
            if !prepared { self.set_health(host, "waiting", Some("objects-missing"), None, &oids); return waiting; }
            if !current(&mut settled) { return waiting; }
        }
        if !events.is_empty() && (!current(&mut settled) || host.emit(&events).is_none()) { self.with(|state| state.memory = None); return waiting; }
        let signature = settled.clone();
        self.with(|state| { state.memory = Some(Known { tree: Some(local.clone()), ..known }); state.signature = Some(signature); });
        if !events.is_empty() {
            if preparing { self.clear_health(host, &["objects-missing"]); }
            host.say(Say { event: "published", count: Some(events.len()), ..Say::default() });
        }
        Publish { published: events.len(), base: false, waiting: false }
    }

    /// 📥️ The apply step: publishes or follows first, then applies the queued registers of the archivist; `hydrate` loads missing stage objects once.
    pub fn apply(&self, runner: &dyn Runner, host: &dyn Host, hydrate: Option<&dyn Fn()>, cancelled: &dyn Fn() -> bool) -> Apply {
        let worktree = host.worktree();
        let pending = host.pending();
        let unchecked = Apply { applied: 0, queued: pending.len() };
        if pending.is_empty() { return unchecked; }
        if !host.server() && (cancelled() || self.apply_waiting(host, &pending)) { return unchecked; }
        if !git_present(runner, worktree, cancelled) { return unchecked; }
        self.publish(runner, host, None, cancelled);
        let Some(base) = host.base() else { return unchecked };
        let Some(base_tree) = tree_of(&base) else { return unchecked };
        if host.server() && self.apply_waiting(host, &pending) { return unchecked; }
        let observer = if host.server() { Observer::Write } else { Observer::Observe };
        let later = |reason: &str, missing: &[String], remaining: &BTreeMap<String, Register>| -> Apply {
            let apply = (!host.server() && reason == "objects-missing").then(|| self.apply_retry(host, &base.hlc, remaining, missing));
            self.backoff(host, reason, apply, if reason == "objects-missing" { missing } else { &[] });
            unchecked
        };
        let hydrated = std::cell::Cell::new(false);
        let load = || -> bool { match hydrate { Some(load) if !cancelled() && !hydrated.replace(true) => { load(); !cancelled() } _ => false } };
        let mut known = self.known_of(runner, host, cancelled);
        if host.server() && known.is_none() && load() { known = self.known_of(runner, host, cancelled); }
        if host.server() && known.is_none() { return later("objects-missing", &[], &pending); }
        let recovering = known.is_none();
        let present = !recovering && !index_signature(worktree).is_empty();
        if present && host.server() && unmerged(runner, worktree, cancelled) > 0 { return later("unmerged", &[], &pending); }
        let base_change = known.as_ref().and_then(|known| known.base_hlc.as_deref()) != Some(base.hlc.as_str());
        let (mut candidates, mut voided): (BTreeMap<String, Change>, Vec<String>) = (BTreeMap::new(), Vec::new());
        let mut consider = |path: &str, entry: &Register| {
            if path == INDEX_BASE { return; }
            match author_change(host, &base.hlc, path, entry) { Some(change) => { candidates.insert(path.to_owned(), change); } None => voided.push(path.to_owned()) }
        };
        if base_change { for (path, entry) in host.each() { consider(&path, &entry); } } else { for (path, entry) in &pending { consider(path, entry); } }
        let mut wanted: BTreeSet<String> = BTreeSet::new();
        if base_change { wanted.insert(base_tree.clone()); }
        for change in candidates.values() { if !gitlink_or_removal(change) { wanted.insert(change.oid.clone()); } }
        let mut missing = missing_objects(runner, worktree, &wanted.iter().cloned().collect::<Vec<_>>(), cancelled);
        if missing.as_ref().is_some_and(|list| !list.is_empty()) && load() { missing = missing_objects(runner, worktree, &missing.clone().unwrap_or_default(), cancelled); }
        if recovering && cancelled() { return unchecked; }
        let Some(missing) = missing else { return later("objects-missing", &[], &pending) };
        if (base_change && missing.contains(&base_tree)) || (recovering && !missing.is_empty()) { return later("objects-missing", &missing, &pending); }
        let (mut ready, mut paths, mut stalled): (Vec<Change>, Vec<String>, Vec<String>) = (Vec::new(), Vec::new(), Vec::new());
        for (path, change) in &candidates {
            if !gitlink_or_removal(change) && missing.contains(&change.oid) { stalled.push(path.clone()); continue; }
            ready.push(change.clone());
            paths.push(path.clone());
        }
        let (mut ok, mut adopted): (bool, Option<String>) = (true, None);
        self.mark(worktree, Some((base_change, ready.iter().map(|change| change.path.clone()).collect())));
        if base_change {
            let local = if present { observe_with(observer, runner, worktree, &Run::default(), cancelled) } else { None };
            if present && local.is_none() && host.server() { self.mark(worktree, None); return later("write-tree-failed", &[], &pending); }
            let known_tree = known.as_ref().and_then(|known| known.tree.clone());
            if known_tree.is_some() && local == known_tree {
                let delta = diff_tree(runner, worktree, known_tree.as_deref(), &base_tree, cancelled);
                let gone = delta.as_ref().and_then(|delta| missing_objects(runner, worktree, &delta.iter().filter(|change| !gitlink_or_removal(change)).map(|change| change.oid.clone()).collect::<Vec<_>>(), cancelled));
                let Some(gone) = gone.filter(|gone| gone.is_empty()) else { self.mark(worktree, None); return later("objects-missing", &[], &pending) };
                let _ = gone;
                ok = delta.is_some_and(|delta| update_index(runner, worktree, &delta, &Run { hash: Some(base_tree.len()), ..Run::default() }, cancelled));
            } else {
                let fold = |diagnose: bool| if recovering { fold_diag(runner, worktree, &base_tree, &ready, diagnose, cancelled) } else { (self.fold_all(runner, host, cancelled), Vec::new()) };
                let mut folded = fold(true);
                if !folded.1.is_empty() && load() { folded = fold(true); }
                if recovering && cancelled() { self.mark(worktree, None); return unchecked; }
                let Some(target) = folded.0 else { self.mark(worktree, None); return later("objects-missing", &folded.1, &pending) };
                let mut failed = self.adopt_stage(runner, host, &target, local.as_deref(), cancelled);
                if recovering && failed.as_ref().is_some_and(|failed| !failed.missing.is_empty()) && load() { failed = self.adopt_stage(runner, host, &target, local.as_deref(), cancelled); }
                if let Some(failed) = failed {
                    self.mark(worktree, None);
                    return if recovering && cancelled() { unchecked } else { later(failed.reason, &failed.missing, &pending) };
                }
                adopted = Some(target);
            }
        }
        if ok && adopted.is_none() { ok = update_index(runner, worktree, &ready, &Run { hash: Some(base_tree.len()), ..Run::default() }, cancelled); }
        if !ok { return later(if lock_age(worktree, host.now()).is_none() { "git-failed" } else { "index-busy" }, &[], &pending); }
        if base_change && (!recovering || pending.contains_key(INDEX_BASE)) { normalise_git_config(runner, worktree, if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" }, cancelled); }
        let tree = if recovering { adopted.clone() } else { observe_with(observer, runner, worktree, &Run::default(), cancelled) };
        match tree {
            None => self.with(|state| state.memory = None),
            Some(tree) => {
                let signature = if recovering { None } else { Some(index_signature(worktree)) };
                self.with(|state| { state.memory = Some(Known { tree: Some(tree), base_hlc: Some(base.hlc.clone()) }); state.signature = signature; });
            }
        }
        let mut settled: Vec<String> = if recovering { paths.iter().filter(|path| pending.contains_key(*path)).cloned().collect() } else { paths.clone() };
        settled.extend(voided.iter().filter(|path| pending.contains_key(*path)).cloned());
        if pending.contains_key(INDEX_BASE) { settled.push(INDEX_BASE.to_owned()); }
        host.settle(&settled);
        self.mark(worktree, None);
        if !stalled.is_empty() { host.enqueue(&stalled); let remaining = host.pending(); later("objects-missing", &missing, &remaining); }
        else { self.with(|state| state.retry = None); self.clear_health(host, &OWNED); }
        if !ready.is_empty() || base_change { host.say(Say { event: "applied", count: Some(ready.len() + usize::from(base_change)), ..Say::default() }); }
        Apply { applied: settled.len(), queued: stalled.len() }
    }

    /// ✅️ Verifies the stage against the registers: the fold of base and newer entries must equal `write-tree` of the local stage; skipped without git, a repository or a base.
    pub fn verify(&self, runner: &dyn Runner, host: &dyn Host, cancelled: &dyn Fn() -> bool) -> Verify {
        let skipped = Verify { ok: true, skipped: true, expected: None, actual: None };
        let Some(base) = host.base().filter(|base| tree_of(base).is_some()) else { return skipped };
        if !git_present(runner, host.worktree(), cancelled) { return skipped; }
        let expected = fold_registers(runner, host.worktree(), &base, &registers_of(host, host.each()), cancelled);
        let actual = observe_with(if host.server() { Observer::Write } else { Observer::Observe }, runner, host.worktree(), &Run::default(), cancelled);
        match (&expected, &actual) { (Some(left), Some(right)) => Verify { ok: left == right, skipped: false, expected, actual }, _ => Verify { ok: false, skipped: false, expected, actual } }
    }
}

/// 🧲️ Names the loose objects that can satisfy pending incremental stage registers before other Git objects are copied; `None` when a base is pending or the stage is not incremental.
pub fn stage_objects_for_apply(host: &dyn Host, pending: &BTreeMap<String, Register>) -> Option<BTreeSet<String>> {
    if pending.is_empty() || pending.contains_key(INDEX_BASE) { return None; }
    let base = host.base().filter(|base| tree_of(base).is_some())?;
    let (mut objects, mut incremental) = (BTreeSet::new(), false);
    for (path, entry) in pending {
        let Some(change) = author_change(host, &base.hlc, path, entry) else { continue };
        incremental = true;
        if !gitlink_or_removal(&change) { objects.insert(format!(".git/objects/{}/{}", &change.oid[..2], &change.oid[2..])); }
    }
    incremental.then_some(objects)
}

/// 🩺️ The tree of the stage once observed together with the head and the commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitState { pub present: bool, pub head: Option<String>, pub commit: Option<String>, pub index_tree: Option<String>, pub observation: Option<&'static str> }

impl Stage {
    /// 🩺️ The git state of a worktree: whether git and a root exist, the symbolic ref of `HEAD`, the commit it names and the tree of the stage.
    pub fn git_state(&self, runner: &dyn Runner, worktree: &Path, observer: Observer, cancelled: &dyn Fn() -> bool) -> GitState {
        let absent = GitState { present: false, head: None, commit: None, index_tree: None, observation: None };
        if !worktree.join(".git").exists() { return absent; }
        if !git_present(runner, worktree, cancelled) || cancelled() { return GitState { observation: Some("observation-failed"), ..absent }; }
        let refs = |worktree: &Path| -> String {
            let root = worktree.join(".git");
            let head = fs::read_to_string(root.join("HEAD")).unwrap_or_default();
            let reference = head.strip_prefix("ref: ").map(|name| name.trim_end().to_owned());
            [head.clone(), reference.map_or_else(String::new, |name| stat_stamp(&root.join(name.split('/').collect::<PathBuf>()))), stat_stamp(&root.join("packed-refs"))].join("|")
        };
        let (before_refs, signature) = (refs(worktree), index_signature(worktree));
        let head_result = runner.run(worktree, &["symbolic-ref", "-q", "HEAD"], &Run::default(), cancelled);
        let commit_result = runner.run(worktree, &["rev-parse", "-q", "--verify", "HEAD^{commit}"], &Run::default(), cancelled);
        let head = text(head_result);
        let commit = text(commit_result.clone());
        let unborn = signature.is_empty() && head.as_deref().is_some_and(|head| !head.is_empty()) && commit_result.as_ref().is_some_and(|done| done.code == 1) && runner.run(worktree, &["rev-parse", "-q", "--verify", "HEAD"], &Run::default(), cancelled).is_some_and(|done| done.code == 1);
        let state = GitState { present: true, head: head.filter(|head| !head.is_empty()), commit: commit.filter(|commit| crate::runner::is_oid(commit)), index_tree: None, observation: None };
        let tree = if signature.is_empty() && !unborn { Err(Some("index-missing")) } else { self.snapshot(runner, worktree, &signature, false, unborn, observer, cancelled) };
        let tree = match tree { Ok(tree) => tree, Err(reason) => return GitState { observation: Some(reason.unwrap_or("observation-failed")), ..state } };
        if index_signature(worktree) != signature { return GitState { observation: Some("index-changed"), ..state }; }
        if refs(worktree) != before_refs { return GitState { head: None, commit: None, observation: Some("ref-changed"), ..state }; }
        if cancelled() { return GitState { observation: Some("observation-failed"), ..state }; }
        GitState { index_tree: Some(tree), ..state }
    }
}
