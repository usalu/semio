//! 💾️ Repository scans: lines and bytes per language over the tracked paths, in parallel, cancellable and cached per HEAD.

use super::super::git::Git;
use super::super::texts::Outcome;
use super::deltas::path_under_prefixes;
use super::path_rules::{classify_path, should_skip_path, MAX_METRICS_FILE_BYTES};
use super::uloc::count_unified_loc_for_file;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// 🌐️ Counts per language bucket.
pub type ByLanguage = BTreeMap<String, i64>;

/// 📣️ Receives the phase and how many items of how many are done.
pub type Progress = Arc<dyn Fn(&'static str, usize, usize) + Send + Sync>;

/// 📊️ Repo wide lines and bytes per language; the tracked files only, JSON counted by keys.
pub trait MetricsRunner {
    /// 📃️ Lines per language.
    fn uloc_by_language(&self, git: &Git) -> Outcome<ByLanguage>;
    /// 💾️ Bytes per language.
    fn size_by_language(&self, git: &Git) -> Outcome<ByLanguage>;
}

/// 🔎️ The result of one scan over the tracked paths.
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

/// 🧾️ The counts of one tracked file.
#[derive(Debug, Clone)]
pub struct FileCount {
    pub rel: String,
    pub lang: &'static str,
    pub bytes: i64,
    pub loc: i64,
}

/// 🛤️ Counts every tracked file that has a language, in parallel and cancellable.
pub fn scan_files(git: &Git, progress: Option<&Progress>) -> Outcome<Vec<FileCount>> {
    git.check()?;
    let paths: Vec<String> = git.tracked_paths().into_iter().filter(|rel| !should_skip_path(rel) && !classify_path(rel).is_empty()).collect();
    let total = paths.len();
    let done = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(2, usize::from).clamp(1, 8);
    let chunk = paths.len().div_ceil(workers).max(1);
    let parts: Vec<Vec<FileCount>> = std::thread::scope(|scope| {
        let handles: Vec<_> = paths
            .chunks(chunk)
            .map(|slice| {
                let (done, root) = (&done, &git.root);
                scope.spawn(move || {
                    let mut part = Vec::new();
                    for rel in slice {
                        if git.cancelled() { break; }
                        let count = done.fetch_add(1, Ordering::Relaxed) + 1;
                        if let (Some(report), true) = (progress, count % 2000 == 0) { report("scan", count, total); }
                        let full = root.join(rel);
                        let Ok(meta) = std::fs::metadata(&full) else { continue };
                        if !meta.is_file() { continue; }
                        let mut loc = 0;
                        if meta.len() <= MAX_METRICS_FILE_BYTES {
                            if let Ok(bytes) = std::fs::read(&full) {
                                if !bytes.contains(&0) { loc = count_unified_loc_for_file(rel, &String::from_utf8_lossy(&bytes)) as i64; }
                            }
                        }
                        if meta.len() > 0 || loc > 0 { part.push(FileCount { rel: rel.clone(), lang: classify_path(rel), bytes: meta.len() as i64, loc }); }
                    }
                    part
                })
            })
            .collect();
        handles.into_iter().map(|handle| handle.join().unwrap_or_default()).collect()
    });
    git.check()?;
    if let Some(report) = progress { report("scan", total, total); }
    Ok(parts.into_iter().flatten().collect())
}

/// 🛤️ Scans the tracked paths under optional prefixes.
pub fn scan_tracked(git: &Git, prefixes: &[String], progress: Option<&Progress>) -> Outcome<Scan> {
    Ok(fold(&scan_files(git, progress)?, prefixes))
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

const CACHE_VERSION: i64 = 5;

fn stats(counts: &ByLanguage) -> (i64, i64) {
    counts.values().filter(|n| **n > 0).fold((0, 0), |(total, langs), n| (total + n, langs + 1))
}

fn empty_history_ok(git: &Git, tracked: usize) -> Option<bool> {
    (tracked == 0).then(|| git.head().is_none())
}

fn uloc_plausible(git: &Git, counts: &ByLanguage, tracked: usize) -> bool {
    let (total, langs) = stats(counts);
    if total <= 0 || langs == 0 { return false; }
    if let Some(verdict) = empty_history_ok(git, tracked) { return verdict; }
    if tracked < 100 { return total > 0 && (langs >= 2 || total >= 50); }
    !(langs < 6 && tracked >= 300) && total >= tracked as i64 * 3
}

fn size_plausible(git: &Git, counts: &ByLanguage, tracked: usize) -> bool {
    let (total, langs) = stats(counts);
    if total <= 0 || langs == 0 { return false; }
    if let Some(verdict) = empty_history_ok(git, tracked) { return verdict; }
    if tracked < 100 { return total > 0 && langs >= 1; }
    !(langs < 3 && tracked >= 300)
}

fn cache_path(git: &Git) -> std::path::PathBuf {
    git.git_dir().join("compose-metrics-cache.json")
}

fn read_counts(value: &Value) -> Option<ByLanguage> {
    value.as_object()?.iter().map(|(lang, n)| n.as_i64().map(|n| (lang.clone(), n))).collect()
}

fn read_cache(git: &Git) -> Option<Scan> {
    let head = git.head()?;
    let parsed: Value = serde_json::from_str(&std::fs::read_to_string(cache_path(git)).ok()?).ok()?;
    if parsed["version"].as_i64()? != CACHE_VERSION || parsed["head"].as_str()? != head { return None; }
    let (uloc, size) = (read_counts(&parsed["uloc"]["counts"])?, read_counts(&parsed["size"]["counts"])?);
    let tracked = git.tracked_paths().len();
    if let Some(files) = parsed["trackedFiles"].as_i64() { if (tracked as i64 - files).abs() > 50 { return None; } }
    if !uloc_plausible(git, &uloc, tracked) || !size_plausible(git, &size, tracked) { return None; }
    let (u, s) = (stats(&uloc), stats(&size));
    if parsed["uloc"]["totalLoc"].as_i64()? != u.0 || parsed["uloc"]["langCount"].as_i64()? != u.1 || parsed["size"]["totalBytes"].as_i64()? != s.0 || parsed["size"]["langCount"].as_i64()? != s.1 { return None; }
    Some(Scan { uloc, size })
}

fn write_cache(git: &Git, scan: &Scan) {
    let Some(head) = git.head() else { return };
    let (u, s) = (stats(&scan.uloc), stats(&scan.size));
    let payload = json!({
        "version": CACHE_VERSION, "head": head, "trackedFiles": git.tracked_paths().len(),
        "uloc": { "totalLoc": u.0, "langCount": u.1, "counts": scan.uloc },
        "size": { "totalBytes": s.0, "langCount": s.1, "counts": scan.size },
    });
    let _ = std::fs::write(cache_path(git), payload.to_string());
}

/// 🐙️ The default runner: a full parallel scan cached per HEAD under the git directory.
pub struct ScanRunner {
    pub progress: Option<Progress>,
}

impl ScanRunner {
    fn scan(&self, git: &Git) -> Outcome<Scan> {
        if let Some(cached) = read_cache(git) { return Ok(cached); }
        let scan = scan_tracked(git, &[], self.progress.as_ref())?;
        write_cache(git, &scan);
        Ok(scan)
    }
}

impl MetricsRunner for ScanRunner {
    fn uloc_by_language(&self, git: &Git) -> Outcome<ByLanguage> { Ok(self.scan(git)?.uloc) }
    fn size_by_language(&self, git: &Git) -> Outcome<ByLanguage> { Ok(self.scan(git)?.size) }
}
