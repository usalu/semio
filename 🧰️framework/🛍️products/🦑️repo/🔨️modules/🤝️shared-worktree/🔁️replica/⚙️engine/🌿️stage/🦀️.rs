//! 🌿️ The seam between the replica tables and the git stage of the shared index: the replica as the stage's `Host`, and the sweep that queues the shared `.git` paths the disk lost or holds differently from the fleet.
//! @see ../../../🌿️git/📮️stage/🦀️.rs
//! @see ../../🟦️.ts `indexHost` and `healGitV1`

use super::{absolute, never, wall, Known, Replica};
use semio_framework_replica_boundary::{hash::hash_file, policy::shared};
use semio_framework_replica_git::{plumbing::{Operation as Op, Register}, stage::{Event as Emit, Host, Say}, INDEX_BASE, INDEX_PREFIX};
use semio_framework_replica_journal::{append::append_events, event::{Entry, Event, Operation}, hlc::parse_hlc};
use semio_framework_replica_packgate::{loose::{drain_loose_objects, loose_drain_policy, loose_object_id, loose_publish_verdict, local_witness, loose_witness, take_loose_drain, LocalWitnessFacts, LooseDrain, LooseDrainBudget, LooseWitness, LooseWitnessFacts, LoosePublish}, pack_parts, read_authorisation, PACK_DIRECTORY};
use std::{cell::RefCell, collections::BTreeMap, fs, path::{Path, PathBuf}};

const SMALL_SHARED_BYTES: u64 = 1_048_576;

/// 🗂️ The stage register of a journal entry.
pub fn register_of(entry: &Entry) -> Register {
    Register { hlc: entry.hlc.clone(), operation: match &entry.operation { Operation::Delete => Op::Delete, Operation::Link { target } => Op::Link(target.clone()), Operation::Put { .. } => Op::Put } }
}

/// 🗜️ Whether the file starts with a valid zlib header (method 8, check bits), the first two bytes of every loose object: a file with the right length and zeroed content after a power loss fails it.
fn zlib_header(path: &Path) -> bool {
    let mut head = [0u8; 2];
    fs::File::open(path).and_then(|mut file| std::io::Read::read_exact(&mut file, &mut head)).is_ok() && head[0] & 0x0f == 8 && (u16::from(head[0]) << 8 | u16::from(head[1])) % 31 == 0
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
pub struct LooseDrainState { pub witness: LooseWitness, local: LooseWitness, witness_at: Option<u64>, local_at: Option<u64>, budget: Option<LooseDrainBudget>, cursor: u8, step_at: u64, pub drained: u64, pub absorbed: u64, absorb_cursor: Option<String>, absorb_sealed: Option<((usize, usize), u64)>, left: std::collections::HashMap<String, String> }

/// 🧺️ At least this many queued loose objects are decided per call, whatever the budget, so a slow disk never starves the pass; the pass resumes behind the last one decided instead of starting again from the first.
const ABSORB_MINIMUM: usize = 64;

/// 🧺️ How long a finished absorb pass waits before it looks at the arrivals of the queue.
const ABSORB_RESWEEP_MILLISECONDS: u64 = 5_000;

/// 🧺️ A finished absorb pass whose inputs did not change (no event folded, no loose object more or less) is started again after this long only, as a safety net.
const ABSORB_UNCHANGED_RESWEEP_MILLISECONDS: u64 = 300_000;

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

    /// 🧾️ The stems of kept packs that only this machine holds (`local_witness`): they absorb queued loose objects, never drain them.
    fn local_witness_stems(&self) -> Vec<String> {
        let retire = read_authorisation(&self.settings.worktree).retire;
        let directory = absolute(&self.settings.worktree, PACK_DIRECTORY);
        let held = |path: &str| self.manifest.get(path).is_some_and(|entry| matches!(entry.operation, Operation::Put { .. }));
        let on_disk = |path: String| fs::symlink_metadata(absolute(&self.settings.worktree, &path)).is_ok_and(|meta| meta.is_file());
        let mut stems: Vec<String> = fs::read_dir(directory).into_iter().flatten().filter_map(|entry| pack_parts(&format!("{PACK_DIRECTORY}{}", entry.ok()?.file_name().into_string().ok()?))).filter(|(stem, extension)| extension == "idx" && stem != "multi-pack-index").map(|(stem, _)| stem).collect();
        stems.sort();
        stems.dedup();
        stems.retain(|stem| {
            let path = |extension: &str| format!("{PACK_DIRECTORY}{stem}.{extension}");
            local_witness(&LocalWitnessFacts { pack_on_disk: on_disk(path("pack")), idx_on_disk: on_disk(path("idx")), keep_on_disk: on_disk(path("keep")), fleet_holds: held(&path("pack")) || held(&path("idx")), retire_authorised: retire.contains(stem) })
        });
        stems
    }

    fn loose_witness_at(&mut self, now: u64) {
        if self.loose.witness_at.is_some_and(|at| now.saturating_sub(at) < loose_drain_policy().witness_milliseconds) { return; }
        let (stems, worktree) = (self.loose_witness_stems(), self.settings.worktree.clone());
        self.loose.witness.load(&worktree, &stems);
        self.loose.witness_at = Some(now);
    }

    fn loose_local_at(&mut self, now: u64) {
        if self.loose.local_at.is_some_and(|at| now.saturating_sub(at) < loose_drain_policy().witness_milliseconds) { return; }
        let (local, worktree) = (self.local_witness_stems(), self.settings.worktree.clone());
        self.loose.local.load(&worktree, &local);
        self.loose.local_at = Some(now);
    }

    /// 🛡️ Whether a kept pack of this machine (a fleet pack applied here or a pack only this machine holds) contains the loose object `path`: the publish walk never puts such an object (`loose_publish_verdict`), whatever its register row says, because a restart gives an absorbed row no live head and the file that is still or again on disk would go out as new on every machine again.
    pub fn loose_held(&mut self, path: &str) -> bool {
        let Some(oid) = loose_object_id(path) else { return false };
        let now = wall(&self.settings);
        self.loose_witness_at(now);
        self.loose_local_at(now);
        loose_publish_verdict(path, self.loose.witness.holds(&oid) || self.loose.local.holds(&oid)) == LoosePublish::Held
    }

    fn absorb_row(&mut self, path: &str) -> bool {
        let Some(entry) = self.manifest.get(path).filter(|entry| matches!(entry.operation, Operation::Put { .. })) else { return false };
        if self.files.get(path).is_some_and(|known| matches!(known.entry.operation, Operation::Delete) && known.entry.hlc == entry.hlc) { return false; }
        let row = Known { entry: Entry { hlc: entry.hlc.clone(), operation: Operation::Delete }, mtime_ms: 0.0, seen_ms: None, unverified: true };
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

    /// 🧺️ Decides the queued loose objects within `budget` (at least 64 per call), each one by one probe and without hashing, in path order behind a cursor: an object that a witness pack holds and that is missing here is absorbed (never written); one that exists here is settled as applied at the head (the register takes the head row with the stamp of the file) when a witness pack holds it (its name is its content, the pack has it whatever the file looks like) or, in no pack, when its size is the head's and it starts with a zlib header (the pack-held case needs no read: the drain unlinks a witnessed loose object whatever its content); every other one stays queued for the apply and is remembered in `left` at its hlc, so no later pass probes it again. A pass that ended starts again not sooner than `ABSORB_RESWEEP_MILLISECONDS`; it then skips what `left` remembers (a set lookup, no probe), so arrivals behind the cursor are decided without probing the whole queue twice. The count of the objects taken out of the queue (the TypeScript `absorbQueuedLooseV1`).
    pub fn absorb_queued_loose(&mut self, budget: std::time::Duration) -> usize {
        if self.queue.is_empty() { return 0; }
        let now = wall(&self.settings);
        if self.loose.absorb_cursor.is_none() {
            if let Some(((generation, _), at)) = self.loose.absorb_sealed {
                let waited = now.saturating_sub(at);
                let unchanged = generation == self.stats.folded_events as usize;
                if waited < ABSORB_RESWEEP_MILLISECONDS || (unchanged && waited < ABSORB_UNCHANGED_RESWEEP_MILLISECONDS) { return 0; }
            }
        }
        self.loose_witness_at(now);
        let (local, worktree) = (self.local_witness_stems(), self.settings.worktree.clone());
        self.loose.local.load(&worktree, &local);
        let started = std::time::Instant::now();
        let mut taken = 0;
        let mut examined = 0usize;
        let mut visited = 0usize;
        let mut finished = false;
        'pass: loop {
            let from = self.loose.absorb_cursor.clone();
            let lower = from.as_ref().map_or(std::ops::Bound::Unbounded, std::ops::Bound::Excluded);
            let chunk: Vec<String> = self.queue.range::<String, _>((lower, std::ops::Bound::Unbounded)).take(4096).cloned().collect();
            if chunk.is_empty() { finished = true; break; }
            for path in chunk {
                visited += 1;
                if (examined >= ABSORB_MINIMUM && taken == 0) || ((examined >= ABSORB_MINIMUM || visited >= 8 * ABSORB_MINIMUM) && started.elapsed() >= budget) { break 'pass; }
                self.loose.absorb_cursor = Some(path.clone());
                let Some(oid) = loose_object_id(&path) else { continue };
                let Some(entry) = self.manifest.get(&path).filter(|entry| matches!(entry.operation, Operation::Put { .. })).cloned() else { continue };
                if self.loose.left.get(&path) == Some(&entry.hlc) { continue; }
                examined += 1;
                self.stats.absorb_examined += 1;
                self.stats.absorb_probes += 1;
                let witnessed = self.loose.witness.holds(&oid) || self.loose.local.holds(&oid);
                let Operation::Put { bytes, .. } = &entry.operation else { continue };
                match fs::symlink_metadata(absolute(&self.settings.worktree, &path)) {
                    Err(_) if witnessed => { if self.absorb_row(&path) { self.loose.absorbed += 1; } self.queue.remove(&path); self.loose.left.remove(&path); taken += 1; self.stats.absorb_settled += 1; }
                    Ok(meta) if witnessed || (meta.is_file() && meta.len() == *bytes && zlib_header(&absolute(&self.settings.worktree, &path))) => {
                        self.files.insert(path.clone(), Known { entry, mtime_ms: super::mtime_of(&meta), seen_ms: Some(now as f64), unverified: false });
                        self.queue.remove(&path);
                        self.stuck.remove(&path);
                        self.loose.left.remove(&path);
                        taken += 1;
                        self.stats.absorb_settled += 1;
                    }
                    _ => { self.loose.left.insert(path, entry.hlc); }
                }
            }
        }
        if finished {
            let queue = &self.queue;
            self.loose.left.retain(|path, _| queue.contains(path));
            self.loose.absorb_cursor = None;
            self.loose.absorb_sealed = Some(((self.stats.folded_events as usize, self.loose.witness.objects() + self.loose.local.objects()), now));
        }
        taken
    }

    /// 📊️ What the absorb pass did since the replica opened: the objects it examined, the ones it settled (absorbed or taken as applied) and the ones it left queued for the apply, so the rate shows from outside.
    pub fn absorb_counters(&self) -> (u64, u64, u64) { (self.stats.absorb_examined, self.stats.absorb_settled, self.loose.left.len() as u64) }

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
