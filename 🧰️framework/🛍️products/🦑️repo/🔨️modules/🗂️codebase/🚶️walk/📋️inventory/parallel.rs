//! 🌲 Bounded physical directory acquisition for complete tree projections.

use super::{Entry, Walk};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

const WORKERS: usize = 4;
const FRONTIER_DEPTH: usize = 4;
const FRONTIER_LIMIT: usize = 512;
const BATCH_SIZE: usize = 128;

impl Walk<'_> {
    pub(in super::super) fn whole_tree(&self, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str, bool) -> bool) -> bool {
        let workers = thread::available_parallelism().map_or(1, usize::from).min(WORKERS);
        if workers == 1 { return self.directory("", check, visit); }
        let Some(frontier) = self.frontier(check, visit) else { return false; };
        if frontier.len() < 2 { return frontier.iter().all(|directory| self.directory(directory, check, visit)); }

        let stopped = AtomicBool::new(false);
        let cursor = AtomicUsize::new(0);
        thread::scope(|scope| {
            let (send, receive) = mpsc::sync_channel::<Vec<Entry>>(WORKERS * 2);
            let mut active = 0;
            for _ in 0..workers.min(frontier.len()) {
                let (send, frontier, cursor, stopped) = (send.clone(), &frontier, &cursor, &stopped);
                let worker = thread::Builder::new().spawn_scoped(scope, move || {
                    let mut batch = Vec::with_capacity(BATCH_SIZE);
                    let mut keep_going = || !stopped.load(Ordering::Relaxed);
                    while keep_going() {
                        let Some(directory) = frontier.get(cursor.fetch_add(1, Ordering::Relaxed)) else { break; };
                        if !self.directory(directory, &mut keep_going, &mut |path, directory| {
                            batch.push(Entry {path: path.to_owned(), directory});
                            batch.len() < BATCH_SIZE || send.send(std::mem::replace(&mut batch, Vec::with_capacity(BATCH_SIZE))).is_ok()
                        }) { return; }
                    }
                    if !batch.is_empty() && keep_going() { let _ = send.send(batch); }
                });
                active += usize::from(worker.is_ok());
            }
            drop(send);
            if active == 0 { return frontier.iter().all(|directory| self.directory(directory, check, visit)); }
            let complete = loop {
                if !check() { break false; }
                match receive.recv_timeout(Duration::from_millis(10)) {
                    Ok(batch) if batch.iter().all(|entry| check() && visit(&entry.path, entry.directory)) => {}
                    Ok(_) => break false,
                    Err(RecvTimeoutError::Disconnected) => break true,
                    Err(RecvTimeoutError::Timeout) => {}
                }
            };
            stopped.store(true, Ordering::Relaxed);
            drop(receive);
            complete
        })
    }

    fn frontier(&self, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str, bool) -> bool) -> Option<Vec<String>> {
        let mut level = vec![String::new()];
        for _ in 0..FRONTIER_DEPTH {
            let mut next = Vec::new();
            let mut paths = level.into_iter();
            while let Some(directory) = paths.next() {
                let (children, contains_file) = self.read_directory(&directory, check)?;
                if contains_file && !directory.is_empty() && !visit(&directory, true) { return None; }
                for entry in children {
                    if !check() { return None; }
                    if entry.directory { next.push(entry.path); }
                    else if !visit(&entry.path, false) { return None; }
                }
                if next.len() >= FRONTIER_LIMIT {
                    next.extend(paths);
                    return Some(next);
                }
            }
            level = next;
            if level.is_empty() { break; }
        }
        Some(level)
    }
}
