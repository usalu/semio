//! 🔏️ The fallback where the operating system cannot tell: a cheap hash of names, sizes and times compared at a slow interval.

use super::{limit, Signal, Sink, Subject};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

/// 🔏️ An order-independent hash of every folder below `root` and of the files `accept` likes, down to `depth` levels.
pub(crate) fn scan(root: &Path, depth: usize, accept: &dyn Fn(&Path) -> bool) -> u64 {
    let mut total = u64::from(root.is_dir());
    let mut budget = limit("maximumFingerprintEntries");
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((folder, level)) = stack.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().filter_map(Result::ok) {
            if budget == 0 { return total; }
            budget -= 1;
            let path = entry.path();
            let folder_entry = entry.file_type().is_ok_and(|kind| kind.is_dir());
            if !folder_entry && !accept(&path) { continue; }
            let mut hasher = DefaultHasher::new();
            (&path, folder_entry).hash(&mut hasher);
            if folder_entry {
                if level < depth { stack.push((path, level + 1)); }
            } else if let Ok(metadata) = entry.metadata() {
                metadata.len().hash(&mut hasher);
                metadata.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map(|elapsed| elapsed.as_nanos()).hash(&mut hasher);
            }
            total = total.wrapping_add(hasher.finish());
        }
    }
    total
}

pub(crate) struct Poll { stop: Arc<Signal>, thread: Option<JoinHandle<()>> }

pub(crate) fn start(subject: Subject, sink: Sink, interval: Duration) -> Poll {
    let stop = Signal::new();
    let halt = Arc::clone(&stop);
    let thread = std::thread::Builder::new().name("folder watch fingerprint".into()).spawn(move || {
        let accept = |path: &Path| sink.accepts(path);
        let mut known = scan(&subject.path, subject.depth, &accept);
        while !halt.sleep(interval) {
            let now = scan(&subject.path, subject.depth, &accept);
            if now != known { known = now; sink.everything(); }
        }
    }).ok();
    Poll { stop, thread }
}

impl Drop for Poll {
    fn drop(&mut self) {
        self.stop.stop();
        if let Some(thread) = self.thread.take() { let _ = thread.join(); }
    }
}
