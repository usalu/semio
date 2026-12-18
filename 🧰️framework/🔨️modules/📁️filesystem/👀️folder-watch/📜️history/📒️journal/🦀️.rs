//! 📒️ The file journal: where no operating system journal can be read, a recorder (any long lived process that watches the checkout) appends one line per change to `history.journal` in the cache folder and renews `history.lease` every few seconds. A reader replays the journal from its cursor only while the lease is fresh and names the journal it holds, otherwise it answers `None` and the caller compares modification times. The journal is replaced (new id) whenever a recorder starts, so a cursor from before a gap can never be replayed.
//!
//! Line format, UTF-8, `\t` separated, newline terminated: `kind`, `d` or `f`, repository relative path with `\\`, `\n` and `\t` escaped. Kinds: `a` appeared (created or moved in), `m` modified, `r` removed, `s` rescan this subtree, `!` everything was lost. Cursor: the id of the journal and the byte offset after the last whole line.
//!
//! @see ../../🧬️schema/🔣️.json (`HistoryJournal`, `HistoryLease`)

use super::{Change, Cursor, Replay};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const JOURNAL: &str = "history.journal";
pub const LEASE: &str = "history.lease";
pub const READ: &str = "history.read";
pub const FRESH: Duration = Duration::from_secs(10);
/// 📏️ The most bytes one journal holds: past it the recorder starts a new journal (new id), so a cursor of the old one is answered with `None` and the caller compares modification times.
pub const LIMIT: u64 = 4 << 20;

fn now_millis() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |span| span.as_millis() as u64)
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t")
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(letter) = chars.next() {
        if letter != '\\' { out.push(letter); continue; }
        match chars.next() { Some('n') => out.push('\n'), Some('t') => out.push('\t'), Some(other) => out.push(other), None => {} }
    }
    out
}

fn lease(folder: &Path) -> Option<(String, bool)> {
    let value: Value = serde_json::from_slice(&std::fs::read(folder.join(LEASE)).ok()?).ok()?;
    let fresh = now_millis().saturating_sub(value["beatMs"].as_u64()?) <= FRESH.as_millis() as u64;
    (fresh && value["version"] == 1 && value["complete"] == true).then(|| (value["journal"].as_str().unwrap_or_default().to_string(), true))
}

fn whole(bytes: &[u8]) -> usize {
    bytes.iter().rposition(|byte| *byte == b'\n').map_or(0, |at| at + 1)
}

/// 🧭️ The end of the journal while its recorder lives, `None` without a fresh lease.
pub fn cursor(folder: &Path) -> Option<Cursor> {
    let (journal, _) = lease(folder)?;
    let bytes = std::fs::read(folder.join(JOURNAL)).ok()?;
    Some(Cursor { volume: journal, id: whole(&bytes) as u64 })
}

/// 🎞️ Everything the journal holds after `since`, `None` without a fresh lease, for another journal or past its end.
pub fn replay(root: &Path, folder: &Path, since: &Cursor) -> Option<Replay> {
    let (journal, _) = lease(folder)?;
    if journal != since.volume { return None; }
    let bytes = std::fs::read(folder.join(JOURNAL)).ok()?;
    let start = usize::try_from(since.id).ok().filter(|start| *start <= bytes.len())?;
    let end = whole(&bytes);
    let _ = std::fs::write(folder.join(READ), now_millis().to_string());
    let root = std::fs::canonicalize(root).ok()?;
    let mut found = Replay::default();
    for line in String::from_utf8_lossy(&bytes[start.min(end)..end]).lines() {
        let mut parts = line.splitn(3, '\t');
        let (Some(kind), Some(shape), Some(path)) = (parts.next(), parts.next(), parts.next()) else {
            if line.starts_with('!') { found.everything = true; }
            continue;
        };
        let mut full: PathBuf = root.clone();
        for segment in unescape(path).split('/').filter(|segment| !segment.is_empty()) { full.push(segment); }
        found.changes.push(Change { path: full, folder: shape == "d", appeared: kind == "a", rescan: kind == "s" });
    }
    Some(found)
}

/// ✍️ The recorder's end: appends lines and renews the lease.
pub struct Writer {
    folder: PathBuf,
    journal: String,
    file: std::fs::File,
    written: u64,
    limit: u64,
}

impl Writer {
    /// 🌱️ Starts a new journal in `folder`, replacing the old one.
    pub fn start(folder: &Path) -> std::io::Result<Self> {
        std::fs::create_dir_all(folder)?;
        let journal = format!("{:x}-{:x}", now_millis(), std::process::id());
        let file = std::fs::OpenOptions::new().create(true).append(true).open(folder.join(JOURNAL))?;
        file.set_len(0)?;
        let writer = Self { folder: folder.to_path_buf(), journal, file, written: 0, limit: LIMIT };
        writer.beat(false)?;
        Ok(writer)
    }

    /// 📏️ Holds at most `limit` bytes per journal instead of [`LIMIT`].
    pub fn limited(mut self, limit: u64) -> Self {
        self.limit = limit;
        self
    }

    /// 💓️ Renews the lease; `complete` says every folder of the checkout is watched.
    pub fn beat(&self, complete: bool) -> std::io::Result<()> {
        let staged = self.folder.join(format!("{LEASE}.{}.tmp", std::process::id()));
        std::fs::write(&staged, json!({"version": 1, "journal": self.journal, "pid": std::process::id(), "beatMs": now_millis(), "complete": complete}).to_string())?;
        std::fs::rename(&staged, self.folder.join(LEASE))
    }

    /// ➕️ Appends rows `(kind, is folder, relative path)` as whole lines.
    pub fn append(&mut self, rows: &[(char, bool, &str)]) -> std::io::Result<()> {
        let mut text = String::new();
        for (kind, folder, path) in rows { text.push_str(&format!("{kind}\t{}\t{}\n", if *folder { 'd' } else { 'f' }, escape(path))); }
        if self.written.saturating_add(text.len() as u64) > self.limit { self.rotate()?; }
        self.written += text.len() as u64;
        self.file.write_all(text.as_bytes())
    }

    /// 🔄️ Replaces the full journal by an empty one with a new id.
    fn rotate(&mut self) -> std::io::Result<()> {
        self.journal = format!("{:x}-{:x}", now_millis(), std::process::id());
        self.file.set_len(0)?;
        self.written = 0;
        self.beat(true)
    }

    /// 👀️ Whether a reader asked for the journal within `idle`.
    pub fn wanted(&self, idle: Duration) -> bool {
        let at = std::fs::read_to_string(self.folder.join(READ)).ok().and_then(|text| text.trim().parse::<u64>().ok());
        let started = self.journal.split('-').next().and_then(|hex| u64::from_str_radix(hex, 16).ok()).unwrap_or(0);
        now_millis().saturating_sub(at.unwrap_or(started)) <= idle.as_millis() as u64
    }

    /// 🛑️ Ends the lease at once.
    pub fn retire(&self) {
        let _ = std::fs::remove_file(self.folder.join(LEASE));
    }
}

/// 🎙️ Records the changes of `root` into the journal of `folder` until nobody asked for it within `idle` or `stop` is raised. Linux only: one inotify watch per folder below the checkout (`skip` names the folders that are not watched), so an error means the watch limit was too small and no lease is ever written.
#[cfg(target_os = "linux")]
pub fn record(root: &Path, folder: &Path, skip: std::sync::Arc<dyn Fn(&Path) -> bool + Send + Sync>, idle: Duration, stop: &std::sync::atomic::AtomicBool) -> std::io::Result<()> {
    use std::sync::{Arc, Mutex};
    let root = std::fs::canonicalize(root)?;
    let writer = Arc::new(Mutex::new(Writer::start(folder)?));
    let own = std::fs::canonicalize(folder)?;
    let tap = {
        let (writer, root) = (Arc::clone(&writer), root.clone());
        Arc::new(move |path: &Path, is_folder: bool, appeared: bool, removed: bool| {
            if path.parent() == Some(own.as_path()) && path.file_name().and_then(|name| name.to_str()).is_some_and(|name| name == JOURNAL || name.starts_with(LEASE)) { return; }
            let Ok(relative) = path.strip_prefix(&root) else { return };
            let text = relative.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/");
            let kind = if removed { 'r' } else if appeared { 'a' } else { 'm' };
            if let Ok(mut writer) = writer.lock() { let _ = writer.append(&[(kind, is_folder, &text)]); }
        })
    };
    let sink = super::super::Sink::recording(tap, skip);
    let subject = super::super::Subject { path: root, depth: usize::MAX / 2 };
    let Some(guard) = super::super::native::start(&subject, &sink) else {
        writer.lock().map_err(|_| std::io::ErrorKind::Other)?.retire();
        return Err(std::io::Error::other("the inotify watch limit is too small for the checkout"));
    };
    loop {
        let alive = { let writer = writer.lock().map_err(|_| std::io::ErrorKind::Other)?; writer.beat(true)?; writer.wanted(idle) };
        if !alive || stop.load(std::sync::atomic::Ordering::Relaxed) { break; }
        std::thread::sleep(Duration::from_secs(2));
    }
    drop(guard);
    writer.lock().map_err(|_| std::io::ErrorKind::Other)?.retire();
    Ok(())
}
