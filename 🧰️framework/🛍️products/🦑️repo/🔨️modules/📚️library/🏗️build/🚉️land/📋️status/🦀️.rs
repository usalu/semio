//! 🚉️ Read-only repository landing status against the authored policy and local custody.

use semio_framework_repo_graph_custody as door_board;
use serde::Serialize;
use serde_json::Value;
use std::io::{self, Read};
use std::path::Path;
use std::sync::LazyLock;

#[path = "🕒️clock/🦀️.rs"]
mod local;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🔣️.json")).expect("landing policy"));
static TEXTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("📖️texts/🔣️.json")).expect("landing messages"));

#[derive(Debug, Serialize)]
struct Fixed { open: bool, next: String }

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ReadStatus { id: String, command: String, eta_ms: Option<u64> }

#[derive(Debug, Serialize)]
struct Lock { area: String, owner: String }

/// 📋️ The closed status document, with `null` reads when custody is unreadable.
#[derive(Debug, Serialize)]
pub struct Status { version: u8, fixed: Fixed, reads: Option<Vec<ReadStatus>>, locks: Vec<Lock> }

fn path<'a>(location: &'a Value, key: &str) -> &'a str { location[key].as_str().expect("landing policy path") }

fn fixed(now: i64, clock: impl Fn(i64) -> Option<(u8, u8)>) -> io::Result<Fixed> {
    let rule = &POLICY["cadence"]["fixed"];
    let every = rule["everyMinutes"].as_u64().expect("fixed cadence period") as u8;
    let width = rule["windowMinutes"].as_u64().expect("fixed cadence opening") as u8;
    let unavailable = || io::Error::other("local wall clock unavailable");
    let (_, minute) = clock(now).ok_or_else(unavailable)?;
    let phase = minute % every;
    let open = phase < width;
    let next = if open { now } else { (now.div_euclid(60_000) + i64::from(every - phase)) * 60_000 };
    let (hour, minute) = clock(next).ok_or_else(unavailable)?;
    Ok(Fixed { open, next: format!("{hour:02}:{minute:02}") })
}

fn eta(now: u64, started: u64, progress: Option<(u64, u64)>) -> Option<u64> {
    let (done, total) = progress?;
    if done == 0 || total == 0 { return None; }
    if done >= total { return Some(now); }
    if now <= started { return None; }
    Some((now as f64 + (now - started) as f64 * (total - done) as f64 / done as f64).round() as u64)
}

fn lock_owner(path: &Path) -> Option<String> {
    const MAXIMUM_OWNER_BYTES: usize = 1 << 20;
    if !std::fs::symlink_metadata(path).ok()?.is_file() { return None; }
    let file = std::fs::File::open(path).ok()?;
    let mut text = String::new();
    file.take(MAXIMUM_OWNER_BYTES as u64 + 1).read_to_string(&mut text).ok()?;
    (text.len() <= MAXIMUM_OWNER_BYTES).then(|| text.trim_matches(|character: char| character.is_whitespace() || character == '\u{feff}').to_owned())
}

fn locks(root: &Path) -> io::Result<Vec<Lock>> {
    let rules = &POLICY["locks"];
    let directory = root.join(path(rules, "root"));
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut locks = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        let Some(area) = name.to_str().and_then(|name| name.strip_prefix(path(rules, "directoryPrefix"))) else { continue };
        let owner = entry.file_type().ok().filter(|kind| kind.is_dir())
            .and_then(|_| lock_owner(&entry.path().join(path(rules, "ownerFile"))))
            .unwrap_or_else(|| "?".into());
        locks.push(Lock { area: area.to_owned(), owner });
    }
    locks.sort_by(|left, right| left.area.cmp(&right.area));
    Ok(locks)
}

/// 🪧️ Reads the window, live graph holders and held area locks without acquiring them.
pub fn status(root: &Path, now: u64, alive: impl FnMut(u64, u64) -> bool) -> io::Result<Status> {
    let reads = door_board::read(&root.join(semio_framework_repo_library_build_graph::graph_file()), alive).ok().map(|rows| rows.into_iter().map(|row| ReadStatus {
        id: format!("pid {}", row.pid), command: row.command, eta_ms: eta(now, row.started_ms, row.progress),
    }).collect());
    Ok(Status { version: 1, fixed: fixed(now as i64, local::clock)?, reads, locks: locks(root)? })
}

/// 🗣️ The authored landing message for the selected language.
pub fn message(locale: &str, key: &str) -> &'static str { TEXTS["messages"][key][locale].as_str().expect("landing message") }

impl Status {
    /// 📄️ Renders the status lines with the caller's established message interpolator.
    pub fn lines(&self, locale: &str, expand: impl Fn(&str, &[(&str, &str)]) -> String) -> Vec<String> {
        let text = |key, arguments: &[(&str, &str)]| expand(message(locale, key), arguments);
        let state = message(locale, if self.fixed.open { "state.open" } else { "state.closed" });
        let next = if self.fixed.open { "now" } else { &self.fixed.next };
        let mut lines = vec![text("status.fixed", &[("state", state), ("next", next)])];
        lines.push(match &self.reads {
            None => text("status.unknown-reads", &[]),
            Some(reads) if reads.is_empty() => text("status.no-reads", &[]),
            Some(reads) => text("status.reads", &[("reads", &reads.iter().map(|row| format!("{} ({})", row.id, row.command)).collect::<Vec<_>>().join("; "))]),
        });
        if self.locks.is_empty() { lines.push(text("status.free", &[])); }
        else { lines.extend(self.locks.iter().map(|row| text("status.held", &[("area", &row.area), ("owner", &row.owner)]))); }
        lines
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
