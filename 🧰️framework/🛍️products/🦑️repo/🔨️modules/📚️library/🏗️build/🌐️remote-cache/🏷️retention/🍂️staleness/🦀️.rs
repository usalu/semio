//! 🍂️ Judges every cache entry against the synchronized tree, natively: a function of the entries and the tree alone, shared by the unit-cache collector and the remote cache.
//! @see ./🟦️.ts

use semio_framework_hash::sha256_hex;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

/// 🧾️ What an entry declared it was built from: the kind, the identity it is known by, the toolchain, the workspace sources with the digest recorded, the blobs it consumed and the named units it consumed.
#[derive(Clone, Debug, Default)]
pub struct Declaration {
    pub version: u32,
    pub kind: String,
    pub name: Option<String>,
    pub toolchain: String,
    pub sources: Vec<(String, String)>,
    pub externs: Vec<String>,
    pub units: Vec<String>,
}

/// 🧾️ One stored entry as the judge sees it: its key, when it was stored (server clock, milliseconds), the blobs it references and its declaration (`None` for an entry that declared nothing).
#[derive(Clone, Debug)]
pub struct Entry {
    pub key: String,
    pub stored_at: i64,
    pub refs: Vec<String>,
    pub declaration: Option<Declaration>,
}

/// 🥀️ The root of a stale chain: a source that differs or is gone, or a toolchain that is not the fleet's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Cause {
    Path { path: String, sha256: String },
    Toolchain { toolchain: String },
}

/// 🥀️ Why an entry is out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Reason {
    Edited,
    Deleted,
    Toolchain,
    Extern,
    Unreached,
}

/// 🚦️ The state of one judged entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Live,
    Grace,
    Stale,
    Unreached,
    Undeclared,
}

/// 🚦️ The verdict on one entry, with the cause at the root of its chain when stale.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Verdict {
    pub state: State,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<Reason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<Cause>,
}

impl Verdict {
    fn plain(state: State) -> Self { Verdict { state, reason: None, detail: None, cause: None } }

    /// 🏷️ `stale:<reason>` for a stale entry, the state name otherwise: the label of the shared vectors.
    pub fn label(&self) -> String {
        match (self.state, self.reason) {
            (State::Stale, Some(reason)) => format!("stale:{}", serde_json::to_value(reason).ok().and_then(|value| value.as_str().map(str::to_string)).unwrap_or_default()),
            (state, _) => serde_json::to_value(state).ok().and_then(|value| value.as_str().map(str::to_string)).unwrap_or_default(),
        }
    }
}

/// 🛑️ The judgement was cancelled before it finished.
#[derive(Debug, PartialEq, Eq)]
pub struct Cancelled;

/// 🗂️ The inputs of one judgement: the clock and grace, the digest of a tree file, the toolchains that are the fleet's (`None` judges no toolchain), the tombstones (blob to the cause that keeps its content stale) and the cancellation.
pub struct Input<'a> {
    pub now: i64,
    pub grace_milliseconds: i64,
    pub unreached_grace_milliseconds: Option<i64>,
    pub digest: &'a (dyn Fn(&str) -> Option<String> + Sync),
    pub toolchains: Option<&'a HashSet<String>>,
    pub roots: Option<&'a HashSet<String>>,
    pub retired: &'a HashMap<String, Cause>,
    pub cancelled: &'a (dyn Fn() -> bool + Sync),
}

#[derive(Clone)]
struct Stale {
    reason: Reason,
    detail: String,
    cause: Cause,
}

const WORKERS: usize = 32;
const CANCEL_STRIDE: usize = 1024;

fn head(text: &str) -> String { text.chars().take(12).collect() }
fn tail(text: &str) -> String { let chars: Vec<char> = text.chars().collect(); chars[chars.len().saturating_sub(12)..].iter().collect() }

fn digests_of(paths: Vec<String>, digest: &(dyn Fn(&str) -> Option<String> + Sync)) -> HashMap<String, Option<String>> {
    let next = AtomicUsize::new(0);
    let found = Mutex::new(HashMap::with_capacity(paths.len()));
    std::thread::scope(|scope| {
        for _ in 0..WORKERS.min(paths.len()) {
            scope.spawn(|| loop {
                let at = next.fetch_add(1, Ordering::SeqCst);
                let Some(path) = paths.get(at) else { return };
                let hex = digest(path);
                found.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).insert(path.clone(), hex);
            });
        }
    });
    found.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct Judge<'a> {
    rows: &'a [Entry],
    declarations: Vec<Option<&'a Declaration>>,
    owners: HashMap<&'a str, Vec<usize>>,
    names: HashMap<&'a str, Vec<usize>>,
    own: HashMap<usize, Stale>,
    settled: HashMap<usize, Option<Stale>>,
    visiting: Vec<bool>,
    input: &'a Input<'a>,
    cause_paths: HashMap<String, Option<String>>,
}

impl<'a> Judge<'a> {
    fn holds(&self, cause: &Cause) -> bool {
        match cause {
            Cause::Path { path, sha256 } => self.cause_paths.get(path).and_then(|digest| digest.as_deref()) != Some(sha256.as_str()),
            Cause::Toolchain { toolchain } => self.input.toolchains.is_some_and(|toolchains| !toolchains.contains(toolchain)),
        }
    }

    fn every_stale(&mut self, holders: &[usize], row: usize) -> i64 {
        let mut first: i64 = -1;
        for &other in holders {
            if other == row { continue; }
            if self.stale_of(other).is_none() { return -2; }
            if first < 0 { first = other as i64; }
        }
        first
    }

    fn stale_of(&mut self, row: usize) -> Option<Stale> {
        if let Some(known) = self.settled.get(&row) { return known.clone(); }
        let declaration = self.declarations[row]?;
        if let Some(direct) = self.own.get(&row) {
            let direct = direct.clone();
            self.settled.insert(row, Some(direct.clone()));
            return Some(direct);
        }
        if self.visiting[row] { return None; }
        self.visiting[row] = true;
        let mut verdict: Option<Stale> = None;
        for hash in &declaration.externs {
            let holders = self.owners.get(hash.as_str()).cloned().unwrap_or_default();
            let first = self.every_stale(&holders, row);
            if first == -1 {
                if let Some(cause) = self.input.retired.get(hash).filter(|cause| self.holds(cause)) {
                    verdict = Some(Stale { reason: Reason::Extern, detail: format!("{} gone", head(hash)), cause: cause.clone() });
                    break;
                }
            } else if first >= 0 {
                let other = self.stale_of(first as usize).expect("a holder every_stale counted is settled");
                verdict = Some(Stale { reason: Reason::Extern, detail: format!("{} {}", head(hash), tail(&self.rows[first as usize].key)), cause: other.cause });
                break;
            }
        }
        if verdict.is_none() {
            for name in &declaration.units {
                let holders = self.names.get(name.as_str()).cloned().unwrap_or_default();
                let first = self.every_stale(&holders, row);
                if first >= 0 {
                    let other = self.stale_of(first as usize).expect("a holder every_stale counted is settled");
                    verdict = Some(Stale { reason: Reason::Extern, detail: format!("unit {}", head(name)), cause: other.cause });
                    break;
                }
            }
        }
        self.visiting[row] = false;
        self.settled.insert(row, verdict.clone());
        verdict
    }
}

/// 🧮️ Judges every entry against the tree: an entry is stale when a recorded source digest differs from the tree or the file is gone, its toolchain is not the fleet's, or every entry that produced a blob it consumed is stale (a blob nobody holds that an earlier retirement took for stale content counts as stale while the cause of its tombstone still holds); entries that are no root (no workspace sources) are live while a live entry consumes them, in grace while young and unreached otherwise. Answers the verdicts in the order they were reached.
/// @see ./🟦️.ts `judgeStalenessIndexV1`
pub fn judge(entries: &[Entry], input: &Input<'_>) -> Result<Vec<(String, Verdict)>, Cancelled> {
    let declarations: Vec<Option<&Declaration>> = entries.iter().map(|entry| entry.declaration.as_ref().filter(|declaration| declaration.version == 2)).collect();
    let mut paths: Vec<String> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    for declaration in declarations.iter().flatten() {
        for (path, _) in &declaration.sources {
            if seen.insert(path) { paths.push(path.clone()); }
        }
    }
    let causes: Vec<String> = input.retired.values().filter_map(|cause| match cause { Cause::Path { path, .. } => Some(path.clone()), _ => None }).collect::<HashSet<_>>().into_iter().collect();
    if (input.cancelled)() { return Err(Cancelled); }
    let mut digests = digests_of(paths.iter().cloned().chain(causes.iter().filter(|path| !seen.contains(path.as_str())).cloned()).collect(), input.digest);
    let cause_paths: HashMap<String, Option<String>> = causes.iter().map(|path| (path.clone(), digests.get(path).cloned().flatten())).collect();
    digests.retain(|path, _| seen.contains(path.as_str()));
    let mut owners: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut names: HashMap<&str, Vec<usize>> = HashMap::new();
    for (row, entry) in entries.iter().enumerate() {
        for blob in &entry.refs { owners.entry(blob).or_default().push(row); }
        if let Some(name) = declarations[row].and_then(|declaration| declaration.name.as_deref()) { names.entry(name).or_default().push(row); }
    }
    let mut judge = Judge { rows: entries, declarations: declarations.clone(), owners, names, own: HashMap::new(), settled: HashMap::new(), visiting: vec![false; entries.len()], input, cause_paths };
    for (row, declaration) in declarations.iter().enumerate() {
        if row % CANCEL_STRIDE == 0 && (input.cancelled)() { return Err(Cancelled); }
        let Some(declaration) = declaration else { continue };
        if let Some(toolchains) = input.toolchains {
            if !toolchains.contains(&declaration.toolchain) {
                judge.own.insert(row, Stale { reason: Reason::Toolchain, detail: head(&declaration.toolchain), cause: Cause::Toolchain { toolchain: declaration.toolchain.clone() } });
                continue;
            }
        }
        for (path, sha) in &declaration.sources {
            let current = digests.get(path).and_then(|digest| digest.as_deref());
            if current.is_none() {
                judge.own.insert(row, Stale { reason: Reason::Deleted, detail: path.clone(), cause: Cause::Path { path: path.clone(), sha256: sha.clone() } });
                break;
            }
            if declaration.kind == "input-manifest" { continue; }
            if current != Some(sha.as_str()) {
                judge.own.insert(row, Stale { reason: Reason::Edited, detail: path.clone(), cause: Cause::Path { path: path.clone(), sha256: sha.clone() } });
                break;
            }
        }
    }
    let rooted = |row: usize| -> bool { declarations[row].is_some_and(|declaration| !declaration.sources.is_empty() || matches!(declaration.kind.as_str(), "stage-output" | "graph" | "input-manifest")) || input.roots.is_some_and(|roots| roots.contains(&entries[row].key)) };
    let age = |row: usize| input.now - entries[row].stored_at;
    let young = |row: usize| age(row) < input.grace_milliseconds;
    let mut state = vec![false; entries.len()];
    let mut reached = vec![false; entries.len()];
    let mut order: Vec<(usize, Verdict)> = Vec::with_capacity(entries.len());
    let mut pending: Vec<usize> = Vec::new();
    for row in 0..entries.len() {
        if row % CANCEL_STRIDE == 0 && (input.cancelled)() { return Err(Cancelled); }
        let Some(declaration) = declarations[row] else {
            state[row] = true;
            order.push((row, Verdict::plain(State::Undeclared)));
            continue;
        };
        if declaration.kind == "graph" {
            state[row] = true;
            order.push((row, Verdict::plain(State::Live)));
            pending.push(row);
            continue;
        }
        if declaration.kind == "input-manifest" && declaration.sources.is_empty() && !judge.own.contains_key(&row) {
            state[row] = true;
            order.push((row, Verdict::plain(State::Live)));
            continue;
        }
        let stale = judge.stale_of(row);
        if let Some(stale) = &stale {
            if !young(row) {
                state[row] = true;
                order.push((row, Verdict { state: State::Stale, reason: Some(stale.reason), detail: Some(stale.detail.clone()), cause: Some(stale.cause.clone()) }));
                continue;
            }
        }
        if rooted(row) {
            state[row] = true;
            order.push((row, Verdict::plain(if young(row) && stale.is_some() { State::Grace } else { State::Live })));
            pending.push(row);
        }
    }
    let mut at = 0;
    while at < pending.len() {
        if at % CANCEL_STRIDE == 0 && (input.cancelled)() { return Err(Cancelled); }
        let row = pending[at];
        at += 1;
        let declaration = declarations[row].expect("a pending row is declared");
        let mut found: Vec<usize> = Vec::new();
        for hash in &declaration.externs { found.extend(judge.owners.get(hash.as_str()).into_iter().flatten()); }
        for name in &declaration.units { found.extend(judge.names.get(name.as_str()).into_iter().flatten()); }
        for holder in found {
            if holder == row || reached[holder] || declarations[holder].is_none() || rooted(holder) || state[holder] { continue; }
            reached[holder] = true;
            pending.push(holder);
        }
    }
    let unreached_grace = input.unreached_grace_milliseconds.unwrap_or(input.grace_milliseconds);
    for row in 0..entries.len() {
        if row % CANCEL_STRIDE == 0 && (input.cancelled)() { return Err(Cancelled); }
        if state[row] || declarations[row].is_none() { continue; }
        let verdict = if reached[row] { Verdict::plain(State::Live) } else if age(row) < unreached_grace { Verdict::plain(State::Grace) } else { Verdict { state: State::Unreached, reason: Some(Reason::Unreached), detail: Some("no live consumer".to_string()), cause: None } };
        state[row] = true;
        order.push((row, verdict));
    }
    Ok(order.into_iter().map(|(row, verdict)| (entries[row].key.clone(), verdict)).collect())
}

/// 📋️ What one staleness sweep found, ready for the status endpoint and the log: counts per state and per reason, how many entries a run in enforce mode retired, the refusals of the publish gate and the first examples.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Report {
    pub version: u32,
    pub mode: String,
    #[serde(rename = "sweptAt")]
    pub swept_at: i64,
    pub entries: usize,
    pub declared: usize,
    pub live: usize,
    pub grace: usize,
    pub stale: BTreeMap<String, usize>,
    pub unreached: usize,
    pub retired: usize,
    pub refused: BTreeMap<String, usize>,
    pub examples: Vec<String>,
}

/// 📋️ Counts the verdicts of one sweep.
/// @see ./🟦️.ts `stalenessReportV1`
pub fn report(mode: &str, now: i64, verdicts: &[(String, Verdict)], retired: usize, refused: &BTreeMap<String, usize>, examples: usize) -> Report {
    let mut stale: BTreeMap<String, usize> = BTreeMap::new();
    let mut found: Vec<String> = Vec::new();
    let (mut declared, mut live, mut grace, mut unreached) = (0, 0, 0, 0);
    for (key, verdict) in verdicts {
        if verdict.state != State::Undeclared { declared += 1; }
        match verdict.state {
            State::Live => live += 1,
            State::Grace => grace += 1,
            State::Unreached => {
                unreached += 1;
                if found.len() < examples { found.push(format!("unreached {key} ({})", verdict.detail.as_deref().unwrap_or(""))); }
            }
            State::Stale => {
                let reason = verdict.reason.and_then(|reason| serde_json::to_value(reason).ok()).and_then(|value| value.as_str().map(str::to_string)).unwrap_or_default();
                *stale.entry(reason.clone()).or_default() += 1;
                if found.len() < examples { found.push(format!("{reason} {key} ({})", verdict.detail.as_deref().unwrap_or(""))); }
            }
            State::Undeclared => {}
        }
    }
    Report { version: 1, mode: mode.to_string(), swept_at: now, entries: verdicts.len(), declared, live, grace, stale, unreached, retired, refused: refused.clone(), examples: found }
}

/// 🌳️ The digests of the files of a synchronized tree: a regular file below the root is read once and remembered by its size, modification time and inode, so an unchanged file costs one `stat`; the memory is persisted beside the store in the lines `[path,size,mtimeMs,ino,sha256]`.
pub struct Tree {
    root: PathBuf,
    memo_path: Option<PathBuf>,
    memo: Mutex<HashMap<String, (u64, f64, u64, String)>>,
    dirty: Mutex<bool>,
    hashed: AtomicUsize,
}

fn lexical(path: &Path) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            Component::ParentDir => { parts.pop(); }
            _ => {}
        }
    }
    parts
}

impl Tree {
    /// 🌳️ Opens the digests of a tree and loads the memory when one is given.
    pub fn open(root: &Path, memo_path: Option<&Path>) -> Tree {
        let mut memo = HashMap::new();
        if let Some(text) = memo_path.and_then(|path| std::fs::read_to_string(path).ok()) {
            for line in text.lines().filter(|line| !line.is_empty()) {
                if let Ok((path, size, mtime, inode, sha)) = serde_json::from_str::<(String, u64, f64, u64, String)>(line) { memo.insert(path, (size, mtime, inode, sha)); }
            }
        }
        Tree { root: root.to_path_buf(), memo_path: memo_path.map(Path::to_path_buf), memo: Mutex::new(memo), dirty: Mutex::new(false), hashed: AtomicUsize::new(0) }
    }

    /// 🔢️ How many files were read and hashed since the tree was opened.
    pub fn hashed(&self) -> usize { self.hashed.load(Ordering::SeqCst) }

    /// 🔏️ The SHA-256 of the file at a portable path below the root; `None` for a path that leaves the root, a directory or an unreadable file.
    pub fn digest(&self, path: &str) -> Option<String> {
        if path.starts_with('/') || Path::new(path).has_root() { return None; }
        let mut parts: Vec<&str> = Vec::new();
        for part in path.split('/') {
            match part {
                "" | "." => {}
                ".." => { parts.pop()?; }
                other => parts.push(other),
            }
        }
        let full = parts.iter().fold(self.root.clone(), |full, part| full.join(part));
        let info = std::fs::metadata(&full).ok().filter(std::fs::Metadata::is_file)?;
        let modified = info.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
        let mtime = modified.as_secs() as f64 * 1000.0 + f64::from(modified.subsec_nanos()) / 1e6;
        #[cfg(unix)]
        let inode = std::os::unix::fs::MetadataExt::ino(&info);
        #[cfg(not(unix))]
        let inode = 0u64;
        let lock = || self.memo.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((size, known, node, sha)) = lock().get(path) {
            if *size == info.len() && *known == mtime && *node == inode { return Some(sha.clone()); }
        }
        let bytes = std::fs::read(&full).ok()?;
        let sha = sha256_hex(&bytes);
        self.hashed.fetch_add(1, Ordering::SeqCst);
        lock().insert(path.to_string(), (info.len(), mtime, inode, sha.clone()));
        *self.dirty.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = true;
        Some(sha)
    }

    /// 💾️ Persists the memory when a file was hashed since the last flush.
    pub fn flush(&self) -> std::io::Result<()> {
        let Some(path) = &self.memo_path else { return Ok(()) };
        let mut dirty = self.dirty.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if !*dirty { return Ok(()); }
        *dirty = false;
        let memo = self.memo.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut text = String::new();
        for (file, (size, mtime, inode, sha)) in memo.iter() { text.push_str(&serde_json::to_string(&(file, size, mtime, inode, sha)).unwrap_or_default()); text.push('\n'); }
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&temporary, text)?;
        std::fs::rename(&temporary, path)
    }
}

/// 🌿️ The workspace source rows of one compilation from the dependency rows it recorded: a file below the workspace root (the working directory when the root is not known) that is a regular source, not one of the generated roots, not a lane-neutral token and not unreadable; portable path with forward slashes, sorted and without duplicates.
/// @see ./🟦️.ts `workspaceRowsV1`
pub fn workspace_rows(dependencies: &[(String, Option<String>)], cwd: &Path, workspace: Option<&Path>, generated_roots: &[String]) -> Vec<(String, String)> {
    let root = lexical(&if let Some(workspace) = workspace { cwd.join(workspace) } else { cwd.to_path_buf() });
    let mut rows: BTreeMap<String, String> = BTreeMap::new();
    for (path, sha) in dependencies {
        let Some(sha) = sha else { continue };
        if path.contains("@@") { continue; }
        let full = lexical(&cwd.join(path));
        if full.len() < root.len() || full[..root.len()] != root[..] || full.len() == root.len() { continue; }
        let portable = full[root.len()..].join("/");
        if generated_roots.iter().any(|generated| generated == &full[root.len()]) { continue; }
        rows.insert(portable, sha.clone());
    }
    rows.into_iter().collect()
}

/// 🚪️ The publish gate: whether a declaration still matches the tree. Answers the first source that differs (`edited` or `deleted`) or `None` when every digest matches. A difference is looked at again after the recheck (the replica of the tree may lag) before it counts.
/// @see ./🟦️.ts `stalenessOnArrivalV1`
pub fn on_arrival(declaration: &Declaration, digest: &dyn Fn(&str) -> Option<String>, toolchains: Option<&HashSet<String>>, wait: &dyn Fn()) -> Option<(Reason, String)> {
    if toolchains.is_some_and(|toolchains| !toolchains.contains(&declaration.toolchain)) { return Some((Reason::Toolchain, head(&declaration.toolchain))); }
    let differing = || -> Option<(Reason, String)> {
        for (path, sha) in &declaration.sources {
            let Some(current) = digest(path) else { return Some((Reason::Deleted, path.clone())) };
            if declaration.kind != "input-manifest" && &current != sha { return Some((Reason::Edited, path.clone())); }
        }
        None
    };
    differing()?;
    wait();
    differing()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
