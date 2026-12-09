//! 📨️ The drop directory `.cache/f/hints` of a worktree: any process drops a file there (a dot name first, then renamed to `*.hint` with NUL or newline separated paths, or `*.hook` with a whole Claude Code `PostToolUse` payload) and the daemon publishes the named paths at once; twin of `🎣️tiers/🟦️.ts` `readHintsV1`.
//! @see ../../../🎣️tiers/🟦️.ts

use super::pace;
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}, time::SystemTime};

/// 📮️ The drop directory of a worktree.
pub fn directory(worktree: &Path) -> PathBuf { worktree.join(".cache").join("f").join("hints") }

fn relative(worktree: &Path, raw: &str) -> Option<String> {
    if raw.is_empty() || raw.contains('\0') { return None; }
    let given = Path::new(raw);
    let inside = if given.is_absolute() { given.strip_prefix(worktree).ok()?.to_owned() } else { given.to_owned() };
    let mut parts = Vec::new();
    for part in inside.to_string_lossy().replace('\\', "/").split('/') {
        match part { "" | "." => {} ".." => { parts.pop()?; } other => parts.push(other.to_owned()) }
    }
    let path = parts.join("/");
    (!path.is_empty() && path != ".cache/f" && !path.starts_with(".cache/f/")).then_some(path)
}

fn paths_of(name: &str, text: &str) -> Vec<String> {
    if name.ends_with(".hook") {
        let Ok(value) = serde_json::from_str::<Value>(text) else { return Vec::new() };
        return ["file_path", "notebook_path"].iter().filter_map(|key| value["tool_input"][*key].as_str().map(str::to_owned)).collect();
    }
    text.split(['\0', '\n']).map(|item| item.strip_suffix('\r').unwrap_or(item).to_owned()).filter(|item| !item.is_empty()).collect()
}

/// 🪣️ Reads and removes the finished hint files in name order: at most `hintPaths` paths, one oversized file is dropped unread, an unfinished dot file older than the stale limit is removed.
pub fn take(worktree: &Path, now_ms: u64) -> Vec<String> {
    let mut names: Vec<(String, PathBuf)> = fs::read_dir(directory(worktree)).into_iter().flatten().flatten().map(|item| (item.file_name().to_string_lossy().into_owned(), item.path())).collect();
    names.sort();
    let mut out: Vec<String> = Vec::new();
    for (name, path) in names {
        let Ok(meta) = fs::symlink_metadata(&path) else { continue };
        if name.starts_with('.') {
            let age = meta.modified().ok().and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0, |span| now_ms.saturating_sub(span.as_millis() as u64));
            if age > pace("hintStaleMilliseconds") { let _ = fs::remove_file(&path); }
            continue;
        }
        let hook = name.ends_with(".hook");
        if !(hook || name.ends_with(".hint")) || !meta.is_file() { continue; }
        if meta.len() > if hook { pace("hookBytes") } else { pace("hintBytes") } { let _ = fs::remove_file(&path); continue; }
        if !out.is_empty() && out.len() >= pace("hintPaths") as usize { break; }
        if let Ok(bytes) = fs::read(&path) {
            let text = String::from_utf8_lossy(&bytes);
            out.extend(paths_of(&name, &text).iter().filter_map(|raw| relative(worktree, raw)));
        }
        let _ = fs::remove_file(&path);
    }
    out.sort();
    out.dedup();
    out
}
