//! 📊️ The facts of `repo replica status`: the counts and store facts of the daemon's summary, joined with what the checkout itself holds; `--deep` alone reads the whole local state.
//! @see ../../../../../../🤝️shared-worktree/🔁️replica/🏃️daemon/🧾️summary/🦀️.rs

use semio_framework_replica_apply::guard::{judge_apply, read_apply_space};
use semio_framework_replica_boundary::{ignore::Ignore, policy::shared};
use semio_framework_replica_engine_persist::Loaded;
use semio_framework_replica_journal::event::Operation;
use serde_json::{json, Value};
use std::{fs, path::Path};

fn json_of(file: &Path) -> Option<Value> { serde_json::from_str(&fs::read_to_string(file).ok()?).ok() }

fn files_below(directory: &Path) -> u64 {
    fs::read_dir(directory).into_iter().flatten().flatten().map(|item| if item.file_type().is_ok_and(|kind| kind.is_dir()) { files_below(&item.path()) } else { 1 }).sum()
}

/// 🗃️ The facts of the summary and of the checkout; a fact nobody has gathered is null or empty.
pub struct Facts { pub files: Value, pub incoming: Value, pub lost: u64, pub refused_paths: Value, pub git: Value, pub origins: Value, pub store: Value, pub latency: Value, pub retired: Value, pub disk: Value }

fn disk_of(worktree: &Path, incoming: f64) -> Value {
    let verdict = judge_apply(read_apply_space(worktree), incoming);
    if verdict.reserve == 0.0 { return Value::Null; }
    json!({"freeBytes": verdict.free.max(0.0).floor() as u64, "reserveBytes": verdict.reserve as u64, "short": verdict.short})
}

fn git_of(worktree: &Path, index_base: Option<bool>, tree: &Value) -> Value {
    let present = std::env::var_os("PATH").is_some_and(|paths| std::env::split_paths(&paths).any(|directory| directory.join(if cfg!(windows) { "git.exe" } else { "git" }).is_file()));
    let (shared, reason) = if !present { (false, "no-git") } else if !worktree.join(".git").exists() { (false, "no-repository") } else if index_base == Some(false) { (false, "waiting-for-base") } else { (true, "shared") };
    json!({"shared": shared, "reason": reason, "indexTree": if shared { tree.clone() } else { Value::Null }})
}

/// 🔍️ Counts the paths whose file differs from what this replica holds or that were never published (`--deep`); stops with `None` when cancelled.
pub fn outgoing(worktree: &Path, state: &Loaded, cancelled: &dyn Fn() -> bool) -> Option<u64> {
    let ignore = Ignore::compile(&fs::read_to_string(worktree.join(".gitignore")).unwrap_or_default(), false);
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

/// 🗃️ Joins the summary and the store facts with the checkout; reads neither the state nor the store.
pub fn gather(worktree: &Path, summary: &Value, gathered: &Value) -> Facts {
    let local = worktree.join(".cache").join("f");
    let refused = json_of(&local.join("refused-paths.json")).filter(|value| value["version"] == 1).unwrap_or_else(|| json!({"version": 1, "total": 0, "recent": []}));
    Facts { files: summary["files"].clone(), incoming: summary["incoming"].clone(), lost: files_below(&local.join("lost")), refused_paths: refused, git: git_of(worktree, summary["indexBase"].as_bool(), &gathered["indexTree"]), origins: gathered.get("origins").cloned().unwrap_or_else(|| json!([])), store: gathered["store"].clone(), latency: gathered["latency"].clone(), retired: gathered["retired"].clone(), disk: disk_of(worktree, summary["incomingBytes"].as_f64().unwrap_or(0.0)) }
}
