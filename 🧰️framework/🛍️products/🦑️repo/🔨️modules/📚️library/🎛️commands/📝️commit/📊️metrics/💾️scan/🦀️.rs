//! 💾️ Repository scans: lines and bytes per language of the index or a revision, counted once per blob, cached by object id, in parallel and cancellable.

use super::super::git::Git;
use super::super::texts::Outcome;
use super::deltas::path_under_prefixes;
use super::path_rules::{classify_path, should_skip_path, MAX_METRICS_FILE_BYTES};
use super::uloc::count_unified_loc_for_file;
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// 🌐️ Counts per language bucket.
pub type ByLanguage = BTreeMap<String, i64>;

/// 📣️ Receives the phase and how many items of how many are done.
pub type Progress = Arc<dyn Fn(&'static str, usize, usize) + Send + Sync>;

/// 🌲️ The tree whose content the metrics count: the index a micro-commit records or a revision a bundle squashes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tree {
    Index,
    Revision(String),
}

/// 📊️ Repo wide lines and bytes per language of one tree; JSON counted by keys.
pub trait MetricsRunner {
    /// 🔎️ Scans one tree.
    fn scan(&self, git: &Git, tree: &Tree) -> Outcome<Scan>;
}

/// 🔎️ The result of one scan.
#[derive(Debug, Default, Clone)]
pub struct Scan {
    pub uloc: ByLanguage,
    pub size: ByLanguage,
}

impl Scan {
    /// ➕️ The sum of all language lines.
    pub fn uloc_total(&self) -> i64 { self.uloc.values().sum() }
    /// ➕️ The sum of all language bytes.
    pub fn size_total(&self) -> i64 { self.size.values().sum() }
}

/// 🧾️ The counts of one file of the tree.
#[derive(Debug, Clone)]
pub struct FileCount {
    pub rel: String,
    pub lang: &'static str,
    pub bytes: i64,
    pub loc: i64,
}

struct Entry {
    rel: String,
    oid: String,
    lang: &'static str,
}

const REGULAR_MODES: [&str; 2] = ["100644", "100755"];

fn json_unit(rel: &str) -> bool {
    rel.rfind('.').is_some_and(|index| matches!(rel[index..].to_lowercase().as_str(), ".json" | ".jsonc"))
}

fn key(oid: &str, rel: &str) -> String {
    format!("{oid} {}", if json_unit(rel) { 'j' } else { 'l' })
}

fn tree_entries(git: &Git, tree: &Tree) -> Vec<Entry> {
    let run = match tree {
        Tree::Index => git.raw(&["ls-files", "-s", "-z"], None),
        Tree::Revision(rev) => git.raw(&["ls-tree", "-r", "-z", "--full-tree", rev], None),
    };
    if run.status != 0 { return Vec::new(); }
    String::from_utf8_lossy(&run.stdout)
        .split('\0')
        .filter_map(|record| {
            let (meta, rel) = record.split_once('\t')?;
            let fields: Vec<&str> = meta.split(' ').collect();
            let (mode, oid, regular) = match tree {
                Tree::Index => (fields.first()?, fields.get(1)?, fields.get(2) == Some(&"0")),
                Tree::Revision(_) => (fields.first()?, fields.get(2)?, fields.get(1) == Some(&"blob")),
            };
            (regular && REGULAR_MODES.contains(mode) && !should_skip_path(rel)).then_some(())?;
            let lang = classify_path(rel);
            (!lang.is_empty()).then(|| Entry { rel: rel.to_owned(), oid: (*oid).to_owned(), lang })
        })
        .collect()
}

const CACHE_HEADER: &str = "semio-metrics-blobs 1";
const CACHE_FILE: &str = "compose-metrics-blobs";

fn cache_path(git: &Git) -> std::path::PathBuf {
    git.git_dir().join(CACHE_FILE)
}

fn read_cache(git: &Git) -> HashMap<String, (i64, i64)> {
    let Ok(text) = std::fs::read_to_string(cache_path(git)) else { return HashMap::new() };
    let mut lines = text.lines();
    if lines.next() != Some(CACHE_HEADER) { return HashMap::new(); }
    lines
        .filter_map(|line| {
            let mut parts = line.split(' ');
            let (oid, unit, bytes, loc) = (parts.next()?, parts.next()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
            Some((format!("{oid} {unit}"), (bytes, loc)))
        })
        .collect()
}

fn write_cache(git: &Git, counts: &HashMap<String, (i64, i64)>) {
    let mut body = String::with_capacity(counts.len() * 64 + CACHE_HEADER.len() + 1);
    body.push_str(CACHE_HEADER);
    body.push('\n');
    for (key, (bytes, loc)) in counts {
        body.push_str(&format!("{key} {bytes} {loc}\n"));
    }
    let path = cache_path(git);
    let staging = path.with_extension(format!("{}.tmp", std::process::id()));
    if std::fs::write(&staging, body).is_ok() && std::fs::rename(&staging, &path).is_err() { let _ = std::fs::remove_file(&staging); }
}

fn blob_sizes(git: &Git, oids: &[&str]) -> HashMap<String, u64> {
    if oids.is_empty() { return HashMap::new(); }
    let run = git.raw(&["cat-file", "--batch-check=%(objectname) %(objectsize)"], Some((oids.join("\n") + "\n").as_bytes()));
    if run.status != 0 { return HashMap::new(); }
    String::from_utf8_lossy(&run.stdout).lines().filter_map(|line| line.split_once(' ').and_then(|(oid, size)| Some((oid.to_owned(), size.parse().ok()?)))).collect()
}

const BLOB_BATCH_BYTES: u64 = 16 * 1024 * 1024;

fn read_batch(git: &Git, oids: &[String]) -> HashMap<String, Vec<u8>> {
    let run = git.raw(&["cat-file", "--batch"], Some((oids.join("\n") + "\n").as_bytes()));
    let mut bodies = HashMap::new();
    if run.status != 0 { return bodies; }
    let output = run.stdout;
    let mut offset = 0;
    while let Some(end) = output[offset..].iter().position(|b| *b == b'\n').map(|i| i + offset) {
        let header = String::from_utf8_lossy(&output[offset..end]).into_owned();
        offset = end + 1;
        let fields: Vec<&str> = header.split(' ').collect();
        let [oid, "blob", size] = fields.as_slice() else { continue };
        let Ok(size) = size.parse::<usize>() else { break };
        if offset + size > output.len() { break; }
        bodies.insert((*oid).to_owned(), output[offset..offset + size].to_vec());
        offset += size + usize::from(output.get(offset + size) == Some(&b'\n'));
    }
    bodies
}

fn count_missing(git: &Git, missing: &BTreeMap<String, (&str, &str)>, progress: Option<&Progress>) -> Outcome<HashMap<String, (i64, i64)>> {
    let mut counted: HashMap<String, (i64, i64)> = HashMap::new();
    if missing.is_empty() { return Ok(counted); }
    let mut oids: Vec<&str> = missing.values().map(|(oid, _)| *oid).collect();
    oids.sort_unstable();
    oids.dedup();
    let sizes = blob_sizes(git, &oids);
    git.check()?;
    let mut batches: Vec<Vec<String>> = Vec::new();
    let (mut batch, mut bytes) = (Vec::new(), 0);
    for oid in &oids {
        let size = sizes.get(*oid).copied().unwrap_or(0);
        if size == 0 || size > MAX_METRICS_FILE_BYTES { continue; }
        if !batch.is_empty() && bytes + size > BLOB_BATCH_BYTES { batches.push(std::mem::take(&mut batch)); bytes = 0; }
        batch.push((*oid).to_owned());
        bytes += size;
    }
    if !batch.is_empty() { batches.push(batch); }
    let mut readers: HashMap<&str, Vec<(&String, &str)>> = HashMap::new();
    for (key, (oid, rel)) in missing { readers.entry(*oid).or_default().push((key, *rel)); }
    let total = oids.len();
    let (next, done) = (AtomicUsize::new(0), AtomicUsize::new(oids.len() - batches.iter().map(Vec::len).sum::<usize>()));
    let shared: Mutex<HashMap<String, (i64, i64)>> = Mutex::new(HashMap::new());
    let workers = std::thread::available_parallelism().map_or(2, usize::from).clamp(1, 8).min(batches.len().max(1));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(batch) = batches.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if git.cancelled() { return; }
                    let bodies = read_batch(git, batch);
                    let mut part = Vec::new();
                    for oid in batch {
                        let Some(body) = bodies.get(oid) else { continue };
                        let text = (!body.contains(&0)).then(|| String::from_utf8_lossy(body));
                        for (key, rel) in readers.get(oid.as_str()).into_iter().flatten() {
                            let loc = text.as_deref().map_or(0, |text| count_unified_loc_for_file(rel, text) as i64);
                            part.push(((*key).clone(), (body.len() as i64, loc)));
                        }
                    }
                    shared.lock().expect("scan counts").extend(part);
                    let finished = done.fetch_add(batch.len(), Ordering::Relaxed) + batch.len();
                    if let Some(report) = progress { report("scan", finished, total); }
                }
            });
        }
    });
    git.check()?;
    counted.extend(shared.into_inner().expect("scan counts"));
    for (key, (oid, _)) in missing {
        counted.entry(key.clone()).or_insert_with(|| (sizes.get(*oid).copied().unwrap_or(0) as i64, 0));
    }
    Ok(counted)
}

/// 🛤️ Counts every file of a tree that has a language; blobs already counted come from the object id cache in the git directory.
pub fn scan_files(git: &Git, tree: &Tree, progress: Option<&Progress>) -> Outcome<Vec<FileCount>> {
    git.check()?;
    let entries = tree_entries(git, tree);
    let mut cache = read_cache(git);
    let mut missing: BTreeMap<String, (&str, &str)> = BTreeMap::new();
    for entry in &entries {
        let key = key(&entry.oid, &entry.rel);
        if !cache.contains_key(&key) { missing.entry(key).or_insert((&entry.oid, &entry.rel)); }
    }
    let fresh = !missing.is_empty();
    cache.extend(count_missing(git, &missing, progress)?);
    if let Some(report) = progress { report("scan", entries.len(), entries.len()); }
    let mut used: HashMap<String, (i64, i64)> = HashMap::with_capacity(entries.len());
    let files = entries
        .into_iter()
        .filter_map(|entry| {
            let key = key(&entry.oid, &entry.rel);
            let (bytes, loc) = cache.get(&key).copied()?;
            used.insert(key, (bytes, loc));
            (bytes > 0 || loc > 0).then_some(FileCount { rel: entry.rel, lang: entry.lang, bytes, loc })
        })
        .collect();
    if fresh || used.len() != cache.len() { write_cache(git, &used); }
    Ok(files)
}

/// 🗂️ Sums the file counts under prefixes; no prefixes means every file.
pub fn fold(files: &[FileCount], prefixes: &[String]) -> Scan {
    let mut scan = Scan::default();
    for file in files.iter().filter(|file| path_under_prefixes(&file.rel, prefixes)) {
        if file.bytes > 0 { *scan.size.entry(file.lang.to_owned()).or_default() += file.bytes; }
        if file.loc > 0 { *scan.uloc.entry(file.lang.to_owned()).or_default() += file.loc; }
    }
    scan
}

/// 🐙️ The default runner: every tree scanned through the object id cache.
pub struct ScanRunner {
    pub progress: Option<Progress>,
}

impl MetricsRunner for ScanRunner {
    fn scan(&self, git: &Git, tree: &Tree) -> Outcome<Scan> {
        Ok(fold(&scan_files(git, tree, self.progress.as_ref())?, &[]))
    }
}
