//! 🙋️ The queue of blobs a replica waits for and the bounded rounds in which it announces them.
//! @see ../../🩹️blobs/🧬️schema/🔣️.json

use crate::blobs::{wants_limit, wants_queue_limit, Want};

fn git_want(path: &str) -> bool { path.starts_with(".git/") }

/// 🧺️ The wanted hashes of one replica in insertion order, with the rotation of the announcements.
#[derive(Default)]
pub struct Queue { held: Vec<(String, String)>, source: usize, git: usize }

fn take_rotating<T: Clone>(items: &[T], cursor: usize, limit: usize) -> (Vec<T>, usize) {
    let count = items.len().min(limit);
    if count == 0 { return (Vec::new(), 0); }
    ((0..count).map(|offset| items[(cursor + offset) % items.len()].clone()).collect(), (cursor + count) % items.len())
}

impl Queue {
    /// 🆕️ An empty queue.
    pub fn new() -> Self { Self::default() }

    /// 🙋️ Notes that `path` waits for the blob `sha256`: at most the queue limit of hashes are held, a source want displaces the oldest Git want when the queue is full, and a Git want never replaces the path of a source want that waits for the same hash.
    pub fn want_blob(&mut self, path: &str, sha256: &str) {
        if let Some(entry) = self.held.iter_mut().find(|entry| entry.0 == sha256) {
            if !git_want(&entry.1) && git_want(path) { return; }
            entry.1 = path.to_owned();
            return;
        }
        if self.held.len() >= wants_queue_limit() {
            if git_want(path) { return; }
            let Some(victim) = self.held.iter().position(|entry| git_want(&entry.1)) else { return };
            self.held.remove(victim);
        }
        self.held.push((sha256.to_owned(), path.to_owned()));
    }

    /// ✅️ The blob arrived: the want is released; `true` when it was held.
    pub fn release_blob(&mut self, sha256: &str) -> bool { let before = self.held.len(); self.held.retain(|entry| entry.0 != sha256); self.held.len() != before }

    /// 🔢️ How many hashes are held.
    pub fn len(&self) -> usize { self.held.len() }

    /// 🔢️ Whether nothing is held.
    pub fn is_empty(&self) -> bool { self.held.is_empty() }

    /// 🔍️ The path held for a hash.
    pub fn path_of(&self, sha256: &str) -> Option<&str> { self.held.iter().find(|entry| entry.0 == sha256).map(|entry| entry.1.as_str()) }

    /// 🧹️ Forgets every held want; the rotation of the announcements goes on.
    pub fn clear(&mut self) { self.held.clear(); }

    /// 🎡️ The wants of this round, at most the record limit: the source wants first, rotating through them over the rounds, the rest of the record rotating through the Git wants, so every want is announced within bounded rounds.
    pub fn announcement(&mut self) -> Vec<Want> {
        let mut all: Vec<Want> = self.held.iter().map(|(sha256, path)| Want { sha256: sha256.clone(), path: path.clone() }).collect();
        all.sort_by(|left, right| left.sha256.cmp(&right.sha256));
        if all.len() <= wants_limit() { return all; }
        let (sources, gits): (Vec<Want>, Vec<Want>) = all.into_iter().partition(|want| !git_want(&want.path));
        let (first, source) = take_rotating(&sources, self.source, wants_limit());
        let (second, git) = take_rotating(&gits, self.git, wants_limit() - first.len());
        self.source = source;
        self.git = git;
        first.into_iter().chain(second).collect()
    }
}
