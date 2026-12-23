//! 🥀️ Retires the stale entries of a unit cache root: every entry is judged against the synchronized tree of this machine by the native staleness judge, the stale and unreached ones go (variant files first, then the directory), the live ones are bounded by age and count, and the objects only the removed entries referenced go back to the host store, which keeps whatever a pin, a lease, a holder or a recent access protects.
//! @see ../🧬️schema/🔣️.json
//! @see ../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession/🟦️.ts
//! @see https://doc.rust-lang.org/std/fs/fn.remove_file.html

#[path = "✂️cut/🦀️.rs"]
pub mod cut;
use super::prune;
use semio_framework_repo_cas_reclaim as cas;
use semio_framework_repo_remote_cache_staleness as staleness;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

fn rule(name: &str) -> &'static Value { &super::policy()["retire"][name] }
fn number(name: &str) -> u64 { rule(name).as_u64().expect("retire policy number") }
fn text(name: &str) -> &'static str { rule(name).as_str().expect("retire policy word") }

/// 🧾️ One entry key as the scan sees it: when it was stored, when it was last used, its directory, its newest variant and files, the objects all variants reference and what it declared.
#[derive(Debug, Clone)]
pub struct Row { pub key: String, pub stored_at: u64, pub accessed: u64, pub directory: PathBuf, pub newest: String, pub files: Vec<String>, pub refs: Vec<String>, pub declaration: Option<staleness::Declaration>, pub cut: Option<cut::Cut> }

fn modified_ms(path: &Path) -> Option<u64> { std::fs::metadata(path).and_then(|meta| meta.modified()).ok().map(|at| at.duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64)) }
fn names(path: &Path) -> Vec<String> { let mut found: Vec<String> = std::fs::read_dir(path).map(|rows| rows.filter_map(|row| row.ok()?.file_name().into_string().ok()).collect()).unwrap_or_default(); found.sort(); found }

/// 🧾️ The declaration an entry recorded under `retention`; `None` for one that recorded none or whose record is malformed.
pub fn declaration_of(value: &Value) -> Option<staleness::Declaration> {
    let strings = |name: &str| -> Option<Vec<String>> { value.get(name).map_or(Some(Vec::new()), |rows| rows.as_array()?.iter().map(|row| row.as_str().map(str::to_owned)).collect()) };
    let sources = value.get("sources")?.as_array()?.iter().map(|row| Some((row.get("path")?.as_str()?.to_owned(), row.get("sha256")?.as_str()?.to_owned()))).collect::<Option<Vec<_>>>()?;
    Some(staleness::Declaration { version: value.get("version")?.as_u64()? as u32, kind: value.get("kind")?.as_str()?.to_owned(), name: value.get("self").and_then(Value::as_str).map(str::to_owned), toolchain: value.get("toolchain")?.as_str()?.to_owned(), sources, externs: strings("externs")?, units: strings("units")? })
}

/// 🚶️ Reads every entry key of a cache root (`entries` and `runs`, `<shard>/<key>/<variants>`).
pub fn scan(root: &Path, now_ms: u64) -> Vec<Row> {
    let mut rows = Vec::new();
    for kind in [text("entriesDirectory"), text("runsDirectory")] {
        let base = root.join(kind);
        for shard in names(&base) { for key in names(&base.join(&shard)) {
            let directory = base.join(&shard).join(&key);
            let files: Vec<String> = names(&directory).into_iter().filter(|name| name.ends_with(".json")).collect();
            if files.is_empty() { if modified_ms(&directory).is_some_and(|at| now_ms.saturating_sub(at) > number("emptyDirectoryMilliseconds")) { let _ = std::fs::remove_dir(&directory); } continue; }
            let (mut declaration, mut cut, mut stored_at, mut accessed, mut refs) = (None, None, 0u64, 0u64, Vec::<String>::new());
            for file in &files {
                let path = directory.join(file);
                let Some(entry) = std::fs::read_to_string(&path).ok().and_then(|body| serde_json::from_str::<Value>(&body).ok()) else { continue };
                for reference in prune::references(&entry).unwrap_or_default() { if cas::is_digest(&reference) && !refs.contains(&reference) { refs.push(reference); } }
                let created = entry.get("createdMs").and_then(Value::as_f64).map(|value| value as u64).or_else(|| modified_ms(&path)).unwrap_or(0);
                if created >= stored_at { stored_at = created; declaration = entry.get("retention").and_then(declaration_of); cut = cut::cut_of(&entry); }
                accessed = accessed.max(modified_ms(&path).unwrap_or(0));
            }
            rows.push(Row { key: format!("{kind}/{shard}/{key}"), stored_at, accessed, directory, newest: files[files.len() - 1].clone(), files, refs, declaration, cut });
        } }
    }
    rows
}


/// 📌️ One session pin file as the scan sees it: its name, when it was last written, its size and its text.
#[derive(Debug, Clone)]
pub struct PinFile { pub name: String, pub modified_ms: u64, pub size: u64, pub body: String }

/// 📌️ The entry keys a live session pinned: the keys (`pinKeyCharacters` lower-case hexadecimal characters, one per line) of the `.jsonl` pin files that are no larger than `pinMaximumFileBytes` and not older than `pinTtlMilliseconds`; a file of a dead session pins nothing. Pure: the same files give the same keys, the rule of `pinnedUnitEntriesV1` of the host store collector.
/// @see ../../../../../🏗️build/🗄️cas/🫂️holders/eviction.ts
pub fn pinned_keys(files: &[PinFile], now_ms: u64) -> std::collections::BTreeSet<String> {
    let length = number("pinKeyCharacters") as usize;
    let key = |line: &str| line.len() == length && line.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    files.iter()
        .filter(|file| file.name.ends_with(".jsonl") && file.size <= number("pinMaximumFileBytes") && now_ms.saturating_sub(file.modified_ms) <= number("pinTtlMilliseconds"))
        .flat_map(|file| file.body.lines().filter(|line| key(line)).map(str::to_owned))
        .collect()
}

/// 📌️ Reads the pin files of a cache root (`pinsDirectory`) and answers the keys they pin now; unreadable files pin nothing, and a lane pin file `<lane>.<build>.jsonl` pins nothing once its lane folder (`lanesDirectory`) is gone.
pub fn pinned(root: &Path, now_ms: u64) -> std::collections::BTreeSet<String> {
    let directory = root.join(text("pinsDirectory"));
    let files: Vec<PinFile> = names(&directory).into_iter().filter_map(|name| {
        let lane = name.strip_suffix(".jsonl").and_then(|stem| stem.rsplit_once('.')).filter(|(_, build)| build.parse::<u64>().is_ok()).map(|(lane, _)| lane);
        if lane.is_some_and(|lane| !root.join(text("lanesDirectory")).join(lane).is_dir()) { return None; }
        let path = directory.join(&name);
        let meta = std::fs::metadata(&path).ok().filter(|meta| meta.is_file())?;
        if meta.len() > number("pinMaximumFileBytes") { return None; }
        Some(PinFile { modified_ms: modified_ms(&path)?, size: meta.len(), body: std::fs::read_to_string(&path).ok()?, name })
    }).collect();
    pinned_keys(&files, now_ms)
}

/// 📏️ The bound of live entries: those unused for longer than `maximum_age_ms` go first, then the least recently used beyond `maximum_keys`. Pure: the same rows give the same two lists, each in removal order.
pub fn bounded(live: &[(String, u64)], now_ms: u64, maximum_keys: usize, maximum_age_ms: u64) -> (Vec<String>, Vec<String>) {
    let mut by_use: Vec<&(String, u64)> = live.iter().collect();
    by_use.sort_by(|left, right| left.1.cmp(&right.1).then_with(|| left.0.cmp(&right.0)));
    let aged: Vec<&(String, u64)> = by_use.iter().copied().filter(|row| now_ms.saturating_sub(row.1) > maximum_age_ms).collect();
    let kept = &by_use[aged.len()..];
    let surplus = &kept[..kept.len().saturating_sub(maximum_keys)];
    (aged.iter().map(|row| row.0.clone()).collect(), surplus.iter().map(|row| row.0.clone()).collect())
}

/// 📊️ What one retirement pass saw and did (or, in `dry-run`, would do).
#[derive(Debug, Clone)]
pub struct Retired { pub mode: String, pub scanned: usize, pub declared: usize, pub live: usize, pub grace: usize, pub stale: BTreeMap<String, usize>, pub unreached: usize, pub removed_keys: usize, pub removed_files: usize, pub aged: usize, pub surplus: usize, pub removed: Vec<String>, pub would_remove: usize, pub examples: Vec<String>, pub reclaimed: cas::Reclaim, pub dropped_jobs: u64, pub pinned: usize }

/// 🔌️ What a pass needs from outside: the synchronized tree, the host store, the clock, the mode (`enforce`, `dry-run` or `off`), the cancellation and the count of upload jobs of retired entries dropped from the spool.
pub struct Options<'a> { pub cut_base: Option<&'a Path>, pub workspace: &'a Path, pub store: &'a cas::Store, pub now_ms: u64, pub mode: &'a str, pub cancelled: &'a (dyn Fn() -> bool + Sync), pub skipped: &'a dyn Fn(u64) }

fn spooled(root: &Path, keys: &HashSet<String>) -> u64 {
    if keys.is_empty() { return 0; }
    let directory = root.join(text("spoolDirectory"));
    names(&directory).into_iter().filter(|name| name.ends_with(".json")).filter(|name| {
        let path = directory.join(name);
        let key = std::fs::read_to_string(&path).ok().and_then(|body| serde_json::from_str::<Value>(&body).ok()).and_then(|job| job.get("localKey")?.as_str().map(str::to_owned));
        key.is_some_and(|key| keys.contains(&key)) && std::fs::remove_file(&path).is_ok()
    }).count() as u64
}

/// 🥀️ One retirement pass over a cache root.
pub fn retire(root: &Path, options: &Options<'_>) -> Retired {
    let mode = options.mode.to_owned();
    let nothing = || Retired { mode: mode.clone(), scanned: 0, declared: 0, live: 0, grace: 0, stale: BTreeMap::new(), unreached: 0, removed_keys: 0, removed_files: 0, aged: 0, surplus: 0, removed: Vec::new(), would_remove: 0, examples: Vec::new(), reclaimed: cas::Reclaim::default(), dropped_jobs: 0, pinned: 0 };
    if mode == "off" { return nothing(); }
    let rows = scan(root, options.now_ms);
    let retained = options.cut_base.map(|base| cut::retained(&rows, base, &options.workspace.to_string_lossy(), options.now_ms)).unwrap_or_default();
    let entries: Vec<staleness::Entry> = rows.iter().map(|row| staleness::Entry { key: row.key.clone(), stored_at: row.stored_at as i64, refs: row.refs.clone(), declaration: retained.declarations.get(&row.key).cloned().or_else(|| row.declaration.clone()) }).collect();
    let tree = staleness::Tree::open(options.workspace, Some(&root.join(text("digestsFile"))));
    let digest_of = |path: &str| tree.digest(path);
    let tombstones = HashMap::new();
    let input = staleness::Input { now: options.now_ms as i64, grace_milliseconds: number("graceMilliseconds") as i64, unreached_grace_milliseconds: Some(number("unreachedGraceMilliseconds") as i64), digest: &digest_of, toolchains: None, roots: Some(&retained.roots), retired: &tombstones, cancelled: options.cancelled };
    let Ok(verdicts) = staleness::judge(&entries, &input) else { return nothing() };
    let _ = tree.flush();
    let state_of: HashMap<&str, staleness::State> = verdicts.iter().map(|(key, verdict)| (key.as_str(), verdict.state)).collect();
    let report = staleness::report(&mode, options.now_ms as i64, &verdicts, 0, &BTreeMap::new(), number("examples") as usize);
    let dead: Vec<&Row> = rows.iter().filter(|row| matches!(state_of.get(row.key.as_str()), Some(staleness::State::Stale | staleness::State::Unreached))).collect();
    let live: Vec<(String, u64)> = rows.iter().filter(|row| state_of.get(row.key.as_str()) == Some(&staleness::State::Live)).map(|row| (row.key.clone(), row.accessed)).collect();
    let (aged, surplus) = bounded(&live, options.now_ms, number("maximumKeys") as usize, number("maximumAgeMilliseconds"));
    let by_key: HashMap<&str, &Row> = rows.iter().map(|row| (row.key.as_str(), row)).collect();
    let pins = pinned(root, options.now_ms);
    let is_pinned = |row: &Row| pins.contains(row.key.rsplit('/').next().unwrap_or_default());
    let doomed: Vec<&Row> = dead.iter().copied().chain(aged.iter().chain(&surplus).filter_map(|key| by_key.get(key.as_str()).copied())).filter(|row| !is_pinned(row)).collect();
    let kept_pinned = dead.iter().copied().chain(aged.iter().chain(&surplus).filter_map(|key| by_key.get(key.as_str()).copied())).filter(|row| is_pinned(row)).count();
    let (mut removed, mut removed_files): (Vec<&Row>, usize) = (Vec::new(), 0);
    if mode == "enforce" { for row in &doomed {
        if (options.cancelled)() { break; }
        let present: Vec<String> = names(&row.directory).into_iter().filter(|name| name.ends_with(".json")).collect();
        if present.last() != Some(&row.newest) || present.len() != row.files.len() { continue; }
        for name in &present { if std::fs::remove_file(row.directory.join(name)).is_ok() { removed_files += 1; } }
        let _ = std::fs::remove_dir(&row.directory);
        removed.push(row);
    } }
    let local_keys: HashSet<String> = removed.iter().map(|row| row.key.rsplit('/').next().unwrap_or_default().to_owned()).collect();
    let dropped_jobs = spooled(root, &local_keys);
    if dropped_jobs > 0 { (options.skipped)(dropped_jobs); }
    let mut reclaimed = cas::Reclaim::default();
    if !removed.is_empty() {
        let gone: HashSet<&str> = removed.iter().map(|row| row.key.as_str()).collect();
        let still: HashSet<&str> = rows.iter().filter(|row| !gone.contains(row.key.as_str())).flat_map(|row| row.refs.iter().map(String::as_str)).collect();
        let mut candidates: Vec<String> = removed.iter().flat_map(|row| row.refs.iter()).filter(|digest| !still.contains(digest.as_str())).cloned().collect();
        candidates.sort();
        candidates.dedup();
        reclaimed = cas::reclaim(options.store, &candidates, &cas::Options { now_ms: options.now_ms, dry_run: false, cancelled: &|| (options.cancelled)() });
    }
    let mut line = serde_json::to_value(&report).unwrap_or_else(|_| json!({}));
    line["retired"] = json!(removed.len());
    line["aged"] = json!(aged.len());
    line["surplus"] = json!(surplus.len());
    line["pinned"] = json!(kept_pinned);
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(root.join(text("logFile"))) { use std::io::Write; let _ = writeln!(file, "{line}"); }
    Retired { mode, scanned: rows.len(), declared: report.declared, live: report.live, grace: report.grace, stale: report.stale.clone(), unreached: report.unreached, removed_keys: removed.len(), removed_files, aged: aged.len(), surplus: surplus.len(), removed: removed.iter().map(|row| row.key.clone()).collect(), would_remove: doomed.len(), examples: report.examples.clone(), reclaimed, dropped_jobs, pinned: kept_pinned }
}

/// 🌳️ The synchronized tree a cache root belongs to: the workspace the launcher names, else the nearest ancestor of the root that holds a `.git` entry.
pub fn workspace_of(root: &Path, named: Option<&str>) -> Option<PathBuf> {
    if let Some(path) = named.filter(|path| !path.is_empty()) { return Some(PathBuf::from(path)); }
    root.parent()?.ancestors().find(|at| at.join(".git").exists()).map(Path::to_path_buf)
}

/// 🥀️ The pass the collectors run: at most once per interval, against the host store, never failing the collection. Answers the number of keys removed.
pub fn local(root: &Path, now_ms: u64, workspace: Option<&Path>, store: &cas::Store, mode: &str, cancelled: &(dyn Fn() -> bool + Sync), skipped: &dyn Fn(u64)) -> usize {
    let Some(workspace) = workspace else { return 0 };
    let stamp = root.join(text("stampFile"));
    if now_ms.saturating_sub(modified_ms(&stamp).unwrap_or(0)) < number("intervalMilliseconds") { return 0; }
    if std::fs::write(&stamp, now_ms.to_string()).is_err() { return 0; }
    retire(root, &Options { cut_base: None, workspace, store, now_ms, mode, cancelled, skipped }).removed_keys
}

/// 🗣️ The one line of a pass in `en` or `de`.
pub fn line(done: &Retired, language: &str, at: &str) -> String {
    let template = rule("line")[language].as_str().unwrap_or_default();
    let values = [("at", at.to_owned()), ("removed", done.removed_keys.to_string()), ("scanned", done.scanned.to_string()), ("stale", done.stale.values().sum::<usize>().to_string()), ("unreached", done.unreached.to_string()), ("aged", done.aged.to_string()), ("days", (number("maximumAgeMilliseconds") / 86_400_000).to_string()), ("surplus", done.surplus.to_string()), ("keep", number("maximumKeys").to_string()), ("bytes", done.reclaimed.bytes.to_string())];
    values.iter().fold(template.to_owned(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}

