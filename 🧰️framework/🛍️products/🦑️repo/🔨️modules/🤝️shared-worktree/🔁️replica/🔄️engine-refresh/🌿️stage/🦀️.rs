//! 🔌️ The replica as the host of the git stage: the stage reads the register rows of the replica, queues what it settled and publishes the objects it needs through the publish turn.
//! @see ../../🌿️git/📮️stage/🦀️.rs

use semio_framework_replica_engine::{Replica, never};
use semio_framework_replica_engine_base::{Known, absolute, wall};
use semio_framework_replica_git::{INDEX_BASE, INDEX_PREFIX, plumbing::{Operation as Op, Register}, stage::{Event as Emit, Host, Say}};
use semio_framework_replica_journal::{append::append_events, event::{Entry, Event, Operation}};
use std::{fs, cell::RefCell, collections::BTreeMap, path::{Path, PathBuf}};
use crate::publish::Publish;
use crate::publish::PublishSteps;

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
    fn now(&self) -> u64 { wall(&self.replica.borrow().settings) }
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
            replica.files.insert(event.path.clone(), Known { entry, mtime_ms: 0.0, seen_ms: None, unverified: true });
        }
        Some(stamped.into_iter().map(|event| event.hlc).collect())
    }
    fn settle(&self, paths: &[String]) {
        let mut replica = self.replica.borrow_mut();
        for path in paths {
            let Some(entry) = replica.manifest.get(path).cloned() else { continue };
            replica.files.insert(path.clone(), Known { entry, mtime_ms: 0.0, seen_ms: None, unverified: true });
            replica.queue.remove(path);
        }
    }
    fn enqueue(&self, paths: &[String]) {
        let mut replica = self.replica.borrow_mut();
        for path in paths { replica.dropped.remove(path); replica.queue.insert(path.clone()); }
    }
    fn say(&self, event: Say) { self.said.borrow_mut().push(event); }
}
