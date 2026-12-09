//! 🔄️ The polling fallback: compares two walks of the watched trees and reports what differs, at a pace that keeps its duty cycle at five percent of one core.
//! @see ../🦀️.rs

use super::{Backend, Kind, Message};
use semio_framework_watch_policy::roots::Layout;
use std::{collections::HashMap, fs, path::{Path, PathBuf}, time::{Duration, Instant}};

const LIMIT: usize = 500_000;

type Snapshot = HashMap<String, (u128, u64, u8)>;

/// 🔄️ The polling backend.
pub struct Poll { root: PathBuf, layout: Layout, floor: Duration, next: Instant, known: Snapshot }

fn signature(meta: &fs::Metadata) -> (u128, u64, u8) {
    let time = meta.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |span| span.as_nanos());
    (time, meta.len(), if meta.file_type().is_symlink() { 2 } else if meta.is_dir() { 1 } else { 0 })
}

fn walk(root: &Path, layout: &Layout, directory: &Path, prefix: &str, out: &mut Snapshot) {
    let Ok(entries) = fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        if out.len() >= LIMIT { return; }
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
        if !layout.accepts(&path) { continue; }
        let Ok(meta) = fs::symlink_metadata(entry.path()) else { continue };
        out.insert(path.clone(), signature(&meta));
        if meta.is_dir() && layout.accepts(&format!("{path}/x")) { walk(root, layout, &entry.path(), &path, out); }
    }
}

impl Poll {
    /// 🆕️ A poller whose first scan is the baseline.
    pub fn new(root: &Path, layout: &Layout, milliseconds: u64) -> Self {
        let mut known = Snapshot::new();
        walk(root, layout, root, "", &mut known);
        Self { root: root.to_owned(), layout: layout.clone(), floor: Duration::from_millis(milliseconds), next: Instant::now() + Duration::from_millis(milliseconds), known }
    }
}

impl Backend for Poll {
    fn name(&self) -> &'static str { "poll" }
    fn drain(&mut self) -> Vec<Message> {
        if Instant::now() < self.next { return Vec::new(); }
        let started = Instant::now();
        let mut now = Snapshot::new();
        walk(&self.root, &self.layout, &self.root, "", &mut now);
        let mut out = Vec::new();
        for (path, row) in &now {
            match self.known.get(path) { None => out.push(Message::Event { kind: Kind::Rename, path: path.clone() }), Some(old) if old != row => out.push(Message::Event { kind: Kind::Change, path: path.clone() }), Some(_) => {} }
        }
        for path in self.known.keys() { if !now.contains_key(path) { out.push(Message::Event { kind: Kind::Rename, path: path.clone() }); } }
        out.sort_by(|left, right| match (left, right) { (Message::Event { path: one, .. }, Message::Event { path: two, .. }) => one.cmp(two), _ => std::cmp::Ordering::Equal });
        self.known = now;
        self.next = Instant::now() + self.floor.max(started.elapsed() * 19);
        if self.known.len() >= LIMIT { out.push(Message::Overflow); }
        out
    }
}
