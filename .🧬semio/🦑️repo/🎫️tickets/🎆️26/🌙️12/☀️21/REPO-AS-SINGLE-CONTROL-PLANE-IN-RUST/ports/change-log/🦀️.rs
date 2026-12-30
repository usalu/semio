//! 📒️ One record of what moved in a checkout, kept while commands run, so a short-lived reader learns the changes since its cursor. Step 1: the change feed of the checkout is the source.
//!
//! A line is a header, a changed path, `everything`, or the feed token up to which the lines before it are complete; lines after the last token are not yet part of the log.

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("change log policy"));

/// 🛎️ What the source of changes answers: the new token and the changed paths (folders end in `/`), no paths when it cannot say.
pub struct Answer {
    pub token: String,
    pub paths: Option<Vec<String>>,
}

/// 🔌️ The source of changes: asked for everything since a token, silent when it is not there.
pub type Source<'a> = &'a dyn Fn(&Path, &str) -> Option<Answer>;

/// 📌️ A point in one log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub log: String,
    pub position: u64,
}

/// 🔔️ One changed path; `rescan` says everything below it may have moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub rescan: bool,
}

/// 📖️ What moved since a cursor; `everything` when only a full comparison is safe.
#[derive(Debug)]
pub struct Replay {
    pub changes: Vec<Change>,
    pub everything: bool,
    pub cursor: Cursor,
}

struct Held {
    log: String,
    token: String,
    end: u64,
    lines: Vec<(u64, Value)>,
}

fn number(name: &str) -> u64 {
    POLICY[name].as_u64().expect("change log number")
}

fn folder(root: &Path) -> PathBuf {
    root.join(POLICY["directory"].as_str().expect("change log directory"))
}

fn load(folder: &Path) -> Option<Held> {
    let bytes = fs::read(folder.join("log.jsonl")).ok()?;
    let (mut at, mut lines, mut token, mut end) = (0u64, Vec::new(), None, 0);
    for line in bytes.split_inclusive(|byte| *byte == b'\n').filter(|line| line.ends_with(b"\n")) {
        at += line.len() as u64;
        let Ok(value) = serde_json::from_slice::<Value>(line) else { break };
        if let Some(found) = value["token"].as_str() {
            token = Some(found.to_string());
            end = at;
        }
        lines.push((at, value));
    }
    let log = lines.first()?.1["log"].as_str()?.to_string();
    Some(Held { log, token: token?, end, lines })
}

/// 🧺️ The rows of one answer: below build output one row per folder, the log folder itself never.
pub fn rows(paths: &[String]) -> Vec<Change> {
    let own = format!("{}/", POLICY["directory"].as_str().unwrap_or_default());
    let coalesced: Vec<&str> = POLICY["coalesced"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let mut found = BTreeMap::new();
    for path in paths.iter().filter(|path| !path.starts_with(&own)) {
        let rescan = path.ends_with('/');
        let mut path = path.trim_end_matches('/');
        if !rescan
            && let Some((parent, _)) = path.rsplit_once('/')
            && parent.split('/').any(|part| coalesced.contains(&part))
        {
            path = parent;
        }
        *found.entry(path.to_string()).or_insert(false) |= rescan;
    }
    found.into_iter().map(|(path, rescan)| Change { path, rescan }).collect()
}

fn fresh(folder: &Path, token: &str) -> io::Result<()> {
    let id = format!("{:x}-{:x}", SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |at| at.as_nanos()), std::process::id());
    let staged = folder.join(format!("log.{}.tmp", std::process::id()));
    fs::write(&staged, format!("{}\n{}\n", json!({"log": id}), json!({"token": token})))?;
    fs::rename(staged, folder.join("log.jsonl"))
}

fn step(root: &Path, folder: &Path, source: Source<'_>) -> io::Result<()> {
    let held = load(folder).filter(|held| held.end <= number("maximumBytes"));
    let Some(answer) = source(root, held.as_ref().map_or("", |held| held.token.as_str())) else { return Ok(()) };
    let Some(held) = held else { return fresh(folder, &answer.token) };
    let mut text = String::new();
    match answer.paths {
        Some(paths) => rows(&paths).iter().for_each(|change| text.push_str(&format!("{}\n", json!({"path": change.path, "rescan": change.rescan})))),
        None => text.push_str("{\"everything\":true}\n"),
    }
    text.push_str(&format!("{}\n", json!({"token": answer.token})));
    let mut log = OpenOptions::new().append(true).open(folder.join("log.jsonl"))?;
    log.set_len(held.end)?;
    log.write_all(text.as_bytes())
}

fn owner(folder: &Path) -> io::Result<Option<File>> {
    let file = OpenOptions::new().create(true).truncate(false).write(true).open(folder.join("owner"))?;
    Ok(file.try_lock().is_ok().then_some(file))
}

fn wanted(root: &Path) -> bool {
    let read = fs::metadata(folder(root).join("read")).and_then(|metadata| metadata.modified());
    root.join(".git").exists() && read.is_ok_and(|read| read.elapsed().map_or(true, |age| age < Duration::from_millis(number("idleMilliseconds"))))
}

/// 🎙️ Keeps the log of one checkout until nobody read it for the idle time, the checkout is gone or `stop` is raised; returns at once when another process keeps it.
pub fn serve(root: &Path, source: Source<'_>, stop: &AtomicBool) -> io::Result<()> {
    let folder = folder(root);
    if !root.join(".git").exists() {
        return Ok(());
    }
    let Some(_owner) = owner(&folder)? else { return Ok(()) };
    while !stop.load(Ordering::Relaxed) && wanted(root) {
        step(root, &folder, source)?;
        for _ in 0..number("everyMilliseconds") / 1000 {
            if stop.load(Ordering::Relaxed) || !wanted(root) {
                break;
            }
            thread::sleep(Duration::from_secs(1));
        }
    }
    Ok(())
}

/// 🚀️ Starts the keeper of a checkout as its own process when none runs.
pub fn ensure(root: &Path, executable: &Path) -> io::Result<()> {
    if owner(&folder(root))?.is_none() {
        return Ok(());
    }
    let mut command = Command::new(executable);
    command.arg(POLICY["argument"].as_str().unwrap_or_default()).arg(root).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0000_0208);
    command.spawn().map(drop)
}

/// 🚪️ Serves the keeper argument.
pub fn try_run(arguments: &[OsString], source: Source<'_>, stop: &AtomicBool) -> Option<i32> {
    let [argument, root] = arguments else { return None };
    (argument.to_str() == POLICY["argument"].as_str()).then(|| serve(Path::new(root), source, stop).map_or(1, |()| 0))
}

fn touch(root: &Path) -> io::Result<PathBuf> {
    let folder = folder(root);
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("read"), [])?;
    Ok(folder)
}

/// 🧭️ The newest point of the log, after starting one when nobody keeps it; nothing without a source.
pub fn cursor(root: &Path, source: Source<'_>) -> Option<Cursor> {
    let folder = touch(root).ok()?;
    if let Some(_owner) = owner(&folder).ok()? {
        step(root, &folder, source).ok()?;
    }
    load(&folder).map(|held| Cursor { log: held.log, position: held.end })
}

/// 🎞️ Everything that moved after `since` and before this call: the log lines and what the source adds to them. Nothing when it cannot answer.
pub fn replay(root: &Path, since: &Cursor, source: Source<'_>) -> Option<Replay> {
    let folder = touch(root).ok()?;
    let held = load(&folder)?;
    let answer = source(root, &held.token)?;
    let cursor = Cursor { log: held.log.clone(), position: held.end };
    let known = since.log == held.log && since.position <= held.end;
    let mut found = BTreeMap::new();
    let mut everything = !known || answer.paths.is_none();
    for (_, line) in held.lines.iter().filter(|(at, _)| known && *at > since.position && *at <= held.end) {
        everything |= line["everything"] == true;
        if let Some(path) = line["path"].as_str() {
            *found.entry(path.to_string()).or_insert(false) |= line["rescan"] == true;
        }
    }
    for change in rows(answer.paths.as_deref().unwrap_or_default()) {
        *found.entry(change.path).or_insert(false) |= change.rescan;
    }
    Some(Replay { changes: found.into_iter().map(|(path, rescan)| Change { path, rescan }).collect(), everything, cursor })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
