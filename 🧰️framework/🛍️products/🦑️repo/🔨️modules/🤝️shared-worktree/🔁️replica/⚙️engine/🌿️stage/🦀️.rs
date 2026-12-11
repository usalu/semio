//! 🌿️ The seam between the replica tables and the git stage of the shared index: the replica as the stage's `Host`, and the sweep that queues the shared `.git` paths the disk lost or holds differently from the fleet.
//! @see ../../../🌿️git/📮️stage/🦀️.rs
//! @see ../../🟦️.ts `indexHost` and `healGitV1`

use super::{absolute, never, wall, Known, Replica};
use semio_framework_replica_boundary::{hash::hash_file, policy::shared};
use semio_framework_replica_git::{plumbing::{Operation as Op, Register}, stage::{Event as Emit, Host, Say}, INDEX_BASE, INDEX_PREFIX};
use semio_framework_replica_journal::{append::append_events, event::{Entry, Event, Operation}, hlc::parse_hlc};
use semio_framework_replica_packgate::{loose::{drain_loose_objects, loose_drain_policy, loose_object_id, loose_witness, take_loose_drain, LooseDrain, LooseDrainBudget, LooseWitness, LooseWitnessFacts}, pack_parts, read_authorisation, PACK_DIRECTORY};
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
            Err(_) => !self.absorb_loose(path),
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

/// 🪨️ The drain of loose objects of one replica: the witness, when it was read, the token bucket, the fan-out cursor, when the next step is due, and how many loose objects were drained (unlinked) or absorbed (never written, or found missing and held by a witness).
/// @see ../../🪨️loose-drain/🟦️.ts
#[derive(Debug, Default)]
pub struct LooseDrainState { pub witness: LooseWitness, witness_at: Option<u64>, budget: Option<LooseDrainBudget>, cursor: u8, step_at: u64, pub drained: u64, pub absorbed: u64 }

impl Replica {
    /// 🧾️ The stems of `.git/objects/pack` that may witness loose objects here: `.pack`, `.idx` and `.keep` held as puts, `.pack` and `.idx` applied at the register's version or published by this origin, the `.pack` of the register's size on disk, not authorised to retire.
    pub fn loose_witness_stems(&self) -> Vec<String> {
        let retire = read_authorisation(&self.settings.worktree).retire;
        let put = |path: &str| self.manifest.get(path).and_then(|entry| match &entry.operation { Operation::Put { bytes, .. } => Some(*bytes), _ => None });
        let live = |path: &str| self.manifest.get(path).is_some_and(|entry| matches!(entry.operation, Operation::Put { .. }) && (self.files.get(path).is_some_and(|known| matches!(known.entry.operation, Operation::Put { .. }) && known.entry.hlc == entry.hlc) || parse_hlc(&entry.hlc).is_ok_and(|parsed| parsed.origin == self.settings.origin)));
        let mut stems: Vec<String> = self.manifest.keys().filter_map(|path| pack_parts(path).filter(|(stem, extension)| extension == "idx" && stem != "multi-pack-index").map(|(stem, _)| stem)).collect();
        stems.sort();
        stems.dedup();
        stems.retain(|stem| {
            let (pack, idx, keep) = (format!("{PACK_DIRECTORY}{stem}.pack"), format!("{PACK_DIRECTORY}{stem}.idx"), format!("{PACK_DIRECTORY}{stem}.keep"));
            let size = fs::symlink_metadata(absolute(&self.settings.worktree, &pack)).ok().filter(fs::Metadata::is_file).map(|meta| meta.len());
            loose_witness(&LooseWitnessFacts { pack_put: put(&pack).is_some(), idx_put: put(&idx).is_some(), keep_put: put(&keep).is_some(), pack_live: live(&pack), idx_live: live(&idx), pack_complete: put(&pack).is_some() && size == put(&pack), retire_authorised: retire.contains(stem) })
        });
        stems
    }

    fn loose_witness_at(&mut self, now: u64) {
        if self.loose.witness_at.is_some_and(|at| now.saturating_sub(at) < loose_drain_policy().witness_milliseconds) { return; }
        let (stems, worktree) = (self.loose_witness_stems(), self.settings.worktree.clone());
        self.loose.witness.load(&worktree, &stems);
        self.loose.witness_at = Some(now);
    }

    fn absorb_row(&mut self, path: &str) -> bool {
        let Some(entry) = self.manifest.get(path).filter(|entry| matches!(entry.operation, Operation::Put { .. })) else { return false };
        if self.files.get(path).is_some_and(|known| matches!(known.entry.operation, Operation::Delete) && known.entry.hlc == entry.hlc) { return false; }
        let row = Known { entry: Entry { hlc: entry.hlc.clone(), operation: Operation::Delete }, mtime_ms: 0.0, seen_ms: None };
        self.files.insert(path.to_owned(), row);
        true
    }

    /// 🪨️ Whether the loose object `path` need not exist here because a witness pack holds its id; when it does, its applied row becomes a deletion at the register's version (absorbed). Used by the follow (a replicated loose object is never written) and by the heal sweep (a missing one is not queued again).
    pub fn absorb_loose(&mut self, path: &str) -> bool {
        let Some(oid) = loose_object_id(path) else { return false };
        self.loose_witness_at(wall(&self.settings));
        if !self.loose.witness.holds(&oid) { return false; }
        if self.absorb_row(path) { self.loose.absorbed += 1; }
        true
    }

    /// 🪨️ One paced drain step, due every `stepMilliseconds`: refills the bucket, unlinks at most the granted number of witnessed, idle, old loose objects, spends only what it unlinked and absorbs every drained row; `None` when the step is not due or no witness pack exists.
    pub fn drain_loose_step(&mut self, now: u64) -> Option<LooseDrain> {
        let policy = loose_drain_policy();
        if now < self.loose.step_at { return None; }
        self.loose.step_at = now + policy.step_milliseconds;
        self.loose_witness_at(now);
        if self.loose.witness.stems.is_empty() { return None; }
        let (_, refilled) = take_loose_drain(self.loose.budget.unwrap_or(LooseDrainBudget::new(now)), now, 0, &policy);
        let granted = refilled.credit / policy.window_milliseconds;
        self.loose.budget = Some(refilled);
        if granted == 0 { return Some(LooseDrain { cursor: self.loose.cursor, ..LooseDrain::default() }); }
        let mut drained = Vec::new();
        let step = drain_loose_objects(&self.settings.worktree, &self.loose.witness, granted, self.loose.cursor, now, &|path| self.queue.contains(path), &mut |path| drained.push(path.to_owned()), &policy);
        for path in &drained { self.absorb_row(path); }
        self.loose.budget = Some(take_loose_drain(refilled, now, step.drained, &policy).1);
        self.loose.cursor = step.cursor;
        self.loose.drained += step.drained;
        Some(step)
    }
}
