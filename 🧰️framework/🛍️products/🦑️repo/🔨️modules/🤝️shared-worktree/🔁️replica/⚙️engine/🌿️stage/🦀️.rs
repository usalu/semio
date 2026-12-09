//! 🌿️ The seam between the replica tables and the git stage of the shared index: the replica as the stage's `Host`, and the sweep that queues the shared `.git` paths the disk lost or holds differently from the fleet.
//! @see ../../../🌿️git/📮️stage/🦀️.rs
//! @see ../../🟦️.ts `indexHost` and `healGitV1`

use super::{absolute, never, Known, Replica};
use semio_framework_replica_boundary::{hash::hash_file, policy::shared};
use semio_framework_replica_git::{plumbing::{Operation as Op, Register}, stage::{Event as Emit, Host, Say}, INDEX_BASE, INDEX_PREFIX};
use semio_framework_replica_journal::{append::append_events, event::{Entry, Event, Operation}};
use std::{cell::RefCell, collections::BTreeMap, fs, path::{Path, PathBuf}};

const SMALL_SHARED_BYTES: u64 = 1_048_576;

/// 🗂️ The stage register of a journal entry.
pub fn register_of(entry: &Entry) -> Register {
    Register { hlc: entry.hlc.clone(), operation: match &entry.operation { Operation::Delete => Op::Delete, Operation::Link { target } => Op::Link(target.clone()), Operation::Put { .. } => Op::Put } }
}

fn realm(path: &str) -> bool { path == INDEX_BASE || path.starts_with(INDEX_PREFIX) }

fn object_path(oid: &str) -> String { format!(".git/objects/{}/{}", &oid[..2], &oid[2..]) }

/// 🔌️ A replica as the host of the git stage; what the stage says of itself is collected in `said`.
pub struct Hosted<'a> { replica: RefCell<&'a mut Replica>, worktree: PathBuf, server: bool, archivist: String, pub said: RefCell<Vec<Say>> }

impl<'a> Hosted<'a> {
    /// 🔌️ Hosts `replica`; the archivist is `<group>-server` and this machine is the server when it is that origin.
    pub fn new(replica: &'a mut Replica) -> Self {
        let archivist = format!("{}-server", replica.settings.group);
        Self { worktree: replica.settings.worktree.clone(), server: replica.settings.origin == archivist, archivist, said: RefCell::default(), replica: RefCell::new(replica) }
    }

    fn published(replica: &Replica, path: &str) -> bool { matches!(replica.manifest.get(path).map(|entry| &entry.operation), Some(Operation::Put { .. })) }
}

impl Host for Hosted<'_> {
    fn worktree(&self) -> &Path { &self.worktree }
    fn server(&self) -> bool { self.server }
    fn archivist(&self) -> String { self.archivist.clone() }
    fn now(&self) -> u64 { super::wall(&self.replica.borrow().settings) }
    fn base(&self) -> Option<Register> { self.replica.borrow().manifest.get(INDEX_BASE).map(register_of) }
    fn each(&self) -> Vec<(String, Register)> { self.replica.borrow().manifest.iter().filter(|(path, _)| path.as_str() != INDEX_BASE && path.starts_with(INDEX_PREFIX)).map(|(path, entry)| (path.clone(), register_of(entry))).collect() }
    fn held(&self) -> Vec<(String, Register)> { self.replica.borrow().files.iter().filter(|(path, _)| realm(path)).map(|(path, known)| (path.clone(), register_of(&known.entry))).collect() }
    fn pending(&self) -> BTreeMap<String, Register> {
        let replica = self.replica.borrow();
        replica.queue.iter().filter(|path| realm(path)).filter_map(|path| Some((path.clone(), register_of(replica.manifest.get(path)?)))).collect()
    }
    fn prepare_stage_inputs(&self, oids: &[String], paths: &[String]) -> Option<bool> {
        let mut replica = self.replica.borrow_mut();
        let unknown: Vec<&String> = oids.iter().filter(|oid| oid.len() > 2 && !Self::published(&replica, &object_path(oid))).collect();
        let mut work: Vec<String> = unknown.iter().map(|oid| object_path(oid)).filter(|path| fs::symlink_metadata(absolute(&self.worktree, path)).is_ok_and(|meta| meta.is_file())).collect();
        work.extend(paths.iter().cloned());
        if !work.is_empty() { replica.publish_paths(&work).ok()?; }
        Some(unknown.iter().all(|oid| Self::published(&replica, &object_path(oid))))
    }
    fn emit(&self, events: &[Emit]) -> Option<Vec<String>> {
        let mut replica = self.replica.borrow_mut();
        replica.ensure_home().ok()?;
        let mut stamped = Vec::new();
        for event in events {
            let operation = if event.link { Operation::Link { target: event.target.clone()? } } else { Operation::Delete };
            stamped.push(Event { hlc: replica.mint().ok()?, path: event.path.clone(), operation, base: None, kind: None });
        }
        let settings = replica.settings.clone();
        settings.mutate("append", || Ok(append_events(&settings.store, &settings.origin, &stamped, &mut |_| {}, &never).map(|_| ())?)).ok()?;
        for event in &stamped {
            let entry = event.entry();
            replica.manifest.insert(event.path.clone(), entry.clone());
            replica.files.insert(event.path.clone(), Known { entry, mtime_ms: 0.0, seen_ms: None });
        }
        Some(stamped.into_iter().map(|event| event.hlc).collect())
    }
    fn settle(&self, paths: &[String]) {
        let mut replica = self.replica.borrow_mut();
        for path in paths {
            let Some(entry) = replica.manifest.get(path).cloned() else { continue };
            replica.files.insert(path.clone(), Known { entry, mtime_ms: 0.0, seen_ms: None });
            replica.queue.remove(path);
        }
    }
    fn enqueue(&self, paths: &[String]) {
        let mut replica = self.replica.borrow_mut();
        for path in paths { replica.dropped.remove(path); replica.queue.insert(path.clone()); }
    }
    fn say(&self, event: Say) { self.said.borrow_mut().push(event); }
}

/// 🧹️ A sweep over the manifest that queues the shared git paths the disk lost or holds differently; it runs in slices so a turn stays short.
#[derive(Debug, Default)]
pub struct HealSweep { paths: Vec<String>, next: usize, pub queued: usize }

impl HealSweep {
    /// 🏁️ Whether every path was looked at.
    pub fn done(&self) -> bool { self.next >= self.paths.len() }
}

fn heal_path(path: &str) -> bool { path == ".git/HEAD" || path == ".git/packed-refs" || path.starts_with(".git/refs/") || path.starts_with(".git/objects/") }

impl Replica {
    /// 🧹️ Starts a heal sweep over the paths of the manifest, in path order.
    pub fn heal_begin(&self) -> HealSweep {
        let mut paths: Vec<String> = self.manifest.iter().filter(|(path, entry)| matches!(entry.operation, Operation::Put { .. }) && heal_path(path)).map(|(path, _)| path.clone()).collect();
        paths.sort();
        HealSweep { paths, next: 0, queued: 0 }
    }

    fn heal_one(&mut self, path: &str) -> bool {
        if self.queue.contains(path) || !shared(path, false, &self.rules()) { return false; }
        let Some(Operation::Put { sha256, bytes, .. }) = self.manifest.get(path).map(|entry| entry.operation.clone()) else { return false };
        let target = absolute(&self.settings.worktree, path);
        let bad = match fs::symlink_metadata(&target) {
            Err(_) => true,
            Ok(meta) if meta.is_file() => {
                if path.starts_with(".git/objects/pack/") { meta.len() != bytes }
                else if !path.starts_with(".git/objects/") && meta.len() <= SMALL_SHARED_BYTES {
                    let held = self.files.get(path).and_then(|known| match &known.entry.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None });
                    match (hash_file(&target), held) { (Ok(hashed), Some(held)) => hashed.sha256 != sha256 && hashed.sha256 == held, _ => false }
                } else { false }
            }
            Ok(_) => false,
        };
        if bad { self.files.remove(path); self.dropped.remove(path); self.queue.insert(path.to_owned()); }
        bad
    }

    /// 🧹️ Looks at up to `rows` more paths of the sweep; `true` once the sweep is done.
    pub fn heal_slice(&mut self, sweep: &mut HealSweep, rows: usize, cancelled: &dyn Fn() -> bool) -> bool {
        let end = (sweep.next + rows).min(sweep.paths.len());
        while sweep.next < end && !cancelled() {
            let path = sweep.paths[sweep.next].clone();
            if self.heal_one(&path) { sweep.queued += 1; }
            sweep.next += 1;
        }
        sweep.done()
    }

    /// 🩹️ Heals every shared git path at once and returns how many were queued.
    pub fn heal_git(&mut self, cancelled: &dyn Fn() -> bool) -> usize {
        let mut sweep = self.heal_begin();
        while !self.heal_slice(&mut sweep, 2048, cancelled) && !cancelled() {}
        sweep.queued
    }
}
