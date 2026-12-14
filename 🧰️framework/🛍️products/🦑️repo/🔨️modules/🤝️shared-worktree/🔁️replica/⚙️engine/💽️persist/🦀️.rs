//! 💽️ Loads and saves the local state of a replica in the binary `state.ckp` and `state.wal` of the TypeScript daemon: the files table becomes the known files, the queue rows and the mirror of the files become the manifest, the memos `clock` and `cursors` become the clock and the read cursors; the save writes a whole checkpoint and empties the log.
//! @see ../../📇️book/📥️load/🦀️.rs

use super::{Error, Known, Replica};
use semio_framework_replica_book::load::{checkpoint_of, load_checkpoint, replay_log, replay_previous, store_entry, Memo, Tables};
use semio_framework_replica_journal::{event::{Cursor, Entry, Operation}, hlc::Clock};
use semio_framework_replica_state::{checkpoint::write_checkpoint_kept, wal::{self, Entry as StateEntry, Family, Operation as StateOperation}};
use std::{collections::{BTreeMap, HashMap}, fs, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, Ordering}, Arc}};

/// 🧾️ What a saved state held; `recovered` names the older checkpoint it was read from when the newest one was unreadable (none while only the newest is ever tried).
pub struct Loaded { pub files: BTreeMap<String, Known>, pub manifest: HashMap<String, Entry>, pub cursors: BTreeMap<String, Cursor>, pub clock: Clock, pub memos: BTreeMap<String, Vec<u8>>, pub generation: u32, pub recovered: Option<String> }

fn bytes_of(hex: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (index, slot) in out.iter_mut().enumerate() { *slot = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).unwrap_or(0); }
    out
}

fn to_state(known: &Known) -> StateEntry {
    let operation = match &known.entry.operation {
        Operation::Put { sha256, bytes, executable } => StateOperation::Put { sha256: bytes_of(sha256), bytes: *bytes as f64, executable: *executable },
        Operation::Delete => StateOperation::Delete,
        Operation::Link { target } => StateOperation::Link { target: target.clone() },
    };
    StateEntry { hlc: known.entry.hlc.clone(), operation, mtime_ms: Some(known.mtime_ms), seen_ms: known.seen_ms }
}

fn from_state(entry: &StateEntry) -> Entry {
    let operation = match &entry.operation {
        StateOperation::Put { sha256, bytes, executable } => Operation::Put { sha256: semio_framework_hash::hex_lower(sha256), bytes: *bytes as u64, executable: *executable },
        StateOperation::Delete => Operation::Delete,
        StateOperation::Link { target } => Operation::Link { target: target.clone() },
    };
    Entry { hlc: entry.hlc.clone(), operation }
}

/// 📂️ The state files below `.cache/f`: the newest checkpoint and its log, the previous good checkpoint with the log that extends it, and where a corrupt newest checkpoint is set aside.
#[derive(Clone)]
pub struct StatePaths { pub checkpoint: PathBuf, pub log: PathBuf, pub checkpoint_previous: PathBuf, pub log_previous: PathBuf, pub checkpoint_corrupt: PathBuf }

/// 📂️ The state files of a worktree (the twin of `localPathsV1`).
pub fn state_paths(worktree: &Path) -> StatePaths {
    let base = worktree.join(".cache").join("f");
    StatePaths { checkpoint: base.join("state.ckp"), log: base.join("state.wal"), checkpoint_previous: base.join("state.ckp.prev"), log_previous: base.join("state.wal.prev"), checkpoint_corrupt: base.join("state.ckp.corrupt") }
}

/// 📥️ Loads the state of a worktree: `Ok(None)` when it has none yet. When the newest checkpoint is corrupt or missing (a torn or failed write, a lost rename) the previous good checkpoint is read with the logs that extend it and `recovered` carries the reason; only when both fail is it an error text.
pub fn load_state(worktree: &Path) -> Result<Option<Loaded>, String> {
    let paths = state_paths(worktree);
    let newest = load_slot(&paths, false);
    let failure = match newest {
        Ok(None) if paths.checkpoint_previous.exists() => "checkpoint missing".to_owned(),
        Ok(found) => return Ok(found),
        Err(text) if paths.checkpoint_previous.exists() => text,
        Err(text) => return Err(text),
    };
    match load_slot(&paths, true) {
        Ok(Some(mut loaded)) => { loaded.recovered = Some(failure); Ok(Some(loaded)) }
        _ => Err(failure),
    }
}

fn load_slot(paths: &StatePaths, previous: bool) -> Result<Option<Loaded>, String> {
    let (mut tables, mut memo) = (Tables::default(), Memo::new());
    let file = if previous { &paths.checkpoint_previous } else { &paths.checkpoint };
    let Some(loaded) = load_checkpoint(file, &mut tables, &mut memo).map_err(|error| format!("{error:?}"))? else { return Ok(None) };
    if previous { replay_previous(&paths.log_previous, &paths.log, loaded.generation, &mut tables, &mut memo) } else { replay_log(&paths.log, loaded.generation, &mut tables, &mut memo).map(|_| ()) }.map_err(|error| format!("{error:?}"))?;
    let held: std::collections::HashSet<u32> = tables.queue.held_snapshot().into_iter().map(|id| id as u32).collect();
    tables.manifest.mirror(&tables.files, &|id| held.contains(&id));
    let rows: Vec<(String, Known)> = tables.files.ids().into_iter().map(|id| {
        let entry = tables.files.entry_at(&tables.book, id);
        (tables.book.name(id), Known { entry: from_state(&entry), mtime_ms: entry.mtime_ms.unwrap_or(0.0), seen_ms: entry.seen_ms })
    }).collect();
    let files: BTreeMap<String, Known> = rows.into_iter().collect();
    let mut manifest = HashMap::with_capacity(files.len());
    for id in tables.manifest.ids() { manifest.insert(tables.book.name(id), from_state(&tables.manifest.entry_at(&tables.book, id))); }
    let json = |name: &str| memo.get(name).and_then(|bytes| serde_json::from_slice::<serde_json::Value>(bytes).ok());
    let cursors = json("cursors").and_then(|value| value.as_object().cloned()).map(|map| map.iter().filter_map(|(origin, cursor)| Some((origin.clone(), Cursor { segment: cursor["segment"].as_u64()?, bytes: cursor["bytes"].as_u64()? }))).collect()).unwrap_or_default();
    let clock = json("clock").map_or(Clock { ms: 0, counter: 0 }, |value| Clock { ms: value["ms"].as_u64().unwrap_or(0), counter: value["counter"].as_u64().unwrap_or(0) });
    let memos = memo.iter().filter(|(name, _)| !matches!(name.as_str(), "clock" | "cursors")).map(|(name, bytes)| (name.clone(), bytes.clone())).collect();
    Ok(Some(Loaded { files, manifest, cursors, clock, memos, generation: loaded.generation, recovered: None }))
}

/// 📸️ A copy of the state to save, owned so that the heavy part of the save (the tables and the write of the checkpoint) runs on another thread while the replica keeps serving.
pub struct Snapshot { paths: StatePaths, good: Arc<AtomicBool>, refresh: bool, files: Vec<(String, StateEntry)>, queue: Vec<(String, StateEntry)>, clock: Clock, cursors: BTreeMap<String, Cursor>, memos: BTreeMap<String, Vec<u8>>, generation: u32, basis: &'static str, uncounted: std::collections::HashSet<String> }

/// 💾️ A save running on its own thread.
pub struct Saving { handle: std::thread::JoinHandle<Result<u32, String>> }

impl Saving {
    /// 🏁️ Whether the save ended.
    pub fn done(&self) -> bool { self.handle.is_finished() }
    /// 🤝️ Waits for the save and returns its generation.
    pub fn finish(self) -> Result<u32, Error> { self.handle.join().map_err(|_| Error::Io(std::io::Error::other("the save panicked")))?.map_err(|text| Error::Io(std::io::Error::other(text))) }
}

impl Snapshot {
    /// 💾️ Writes the snapshot as a whole checkpoint, then empties the log.
    pub fn write(self, cancelled: &dyn Fn() -> bool) -> Result<u32, String> {
        let mut tables = Tables::default();
        let fail = |what: String| what;
        for (path, entry) in &self.files { store_entry(&mut tables, Family::Files, path, Some(entry)).map_err(|error| fail(format!("{error:?}")))?; }
        for (path, entry) in &self.queue { store_entry(&mut tables, Family::Queue, path, Some(entry)).map_err(|error| fail(format!("{error:?}")))?; }
        let mut memo = Memo::new();
        memo.insert("clock".into(), serde_json::json!({"ms": self.clock.ms, "counter": self.clock.counter}).to_string().into_bytes());
        let cursors: serde_json::Map<String, serde_json::Value> = self.cursors.iter().map(|(origin, cursor)| (origin.clone(), serde_json::json!({"segment": cursor.segment, "bytes": cursor.bytes}))).collect();
        memo.insert("cursors".into(), serde_json::Value::Object(cursors).to_string().into_bytes());
        for (name, bytes) in &self.memos { memo.insert(name.clone(), bytes.clone()); }
        let queued: std::collections::HashSet<&str> = self.queue.iter().map(|(path, _)| path.as_str()).collect();
        let live = |entry: &StateEntry| !matches!(entry.operation, StateOperation::Delete);
        let live_paths = self.files.iter().filter(|(path, entry)| live(entry) && !queued.contains(path.as_str())).chain(self.queue.iter().filter(|(_, entry)| live(entry))).map(|(path, _)| path.as_str()).filter(|path| super::proof_row(path) && !self.uncounted.contains(*path));
        let (rows, digest) = super::rows_proof(live_paths);
        memo.insert(super::PROOF_MEMO.into(), serde_json::json!({"rows": rows, "digest": digest, "basis": self.basis}).to_string().into_bytes());
        let (paths, keep) = (&self.paths, self.good.load(Ordering::SeqCst));
        let directory = paths.checkpoint.parent().map(Path::to_owned).unwrap_or_default();
        let temporary = directory.join("tmp").join(format!("state-{}-{}", std::process::id(), self.generation));
        fs::create_dir_all(temporary.parent().unwrap_or(&directory)).map_err(|error| error.to_string())?;
        if let Err(error) = write_checkpoint_kept(&paths.checkpoint, &temporary, &checkpoint_of(&tables, &memo, self.generation), None, cancelled, keep.then_some(paths.checkpoint_previous.as_path())) {
            if !paths.checkpoint.exists() { self.good.store(false, Ordering::SeqCst); }
            return Err(fail(format!("{error:?}")));
        }
        self.good.store(true, Ordering::SeqCst);
        if keep { match fs::rename(&paths.log, &paths.log_previous) { Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.to_string()), _ => {} } }
        if self.refresh {
            let copy = directory.join("tmp").join(format!("state-copy-{}-{}", std::process::id(), self.generation));
            fs::copy(&paths.checkpoint, &copy).and_then(|_| fs::File::open(&copy)?.sync_all()).and_then(|_| fs::rename(&copy, &paths.checkpoint_previous)).map_err(|error| error.to_string())?;
            let _ = fs::remove_file(&paths.log_previous);
        }
        fs::write(&paths.log, []).map_err(|error| error.to_string())?;
        let _ = wal::header;
        Ok(self.generation)
    }
}

impl Replica {
    /// 📸️ Copies the state and passes the durability barrier of the applies, so no row of the copy names a file whose bytes or rename are not durable.
    pub fn snapshot(&mut self) -> Result<Snapshot, Error> {
        self.durability.settle()?;
        let paths = state_paths(&self.settings.worktree);
        let refresh = std::mem::take(&mut self.refresh_previous);
        if refresh {
            match fs::rename(&paths.checkpoint, &paths.checkpoint_corrupt) { Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.into()), _ => {} }
            let _ = fs::remove_file(&paths.log);
        }
        self.heal_orphans();
        let files = self.files.iter().map(|(path, known)| (path.clone(), to_state(known))).collect();
        let held: Vec<&String> = self.queue.iter().chain(self.dropped.iter().filter(|(path, hlc)| !self.queue.contains(*path) && self.manifest.get(*path).is_some_and(|entry| entry.hlc == **hlc)).map(|(path, _)| path)).collect();
        let queue = held.into_iter().filter_map(|path| self.manifest.get(path).map(|entry| (path.clone(), to_state(&Known { entry: entry.clone(), mtime_ms: 0.0, seen_ms: None })))).collect();
        let uncounted: std::collections::HashSet<String> = { let rules = self.rules(); self.files.iter().filter(|(_, known)| !matches!(known.entry.operation, Operation::Delete)).map(|(path, _)| path).chain(self.queue.iter().filter(|path| self.manifest.get(*path).is_some_and(|entry| !matches!(entry.operation, Operation::Delete)))).filter(|path| !semio_framework_replica_boundary::policy::shared(path, false, &rules)).cloned().collect() };
        self.generation += 1;
        Ok(Snapshot { paths, good: self.checkpoint_good.clone(), refresh, files, queue, clock: self.clock, cursors: self.cursors.clone(), memos: self.memos.clone(), generation: self.generation, basis: self.manifest_basis(), uncounted })
    }

    /// 💾️ Saves the state on a thread of its own; the replica goes on while the checkpoint is built and written.
    pub fn save_state_in_background(&mut self) -> Result<Saving, Error> { let snapshot = self.snapshot()?; Ok(Saving { handle: std::thread::spawn(move || snapshot.write(&|| false)) }) }

    /// 💾️ Writes a whole checkpoint of the known files, the manifest still waiting to be applied, the clock and the cursors, then empties the log; the durability barrier of the applies goes first, so no row names a file whose bytes or rename are not durable, and a write killed halfway leaves the old checkpoint.
    pub fn save_state(&mut self, cancelled: &dyn Fn() -> bool) -> Result<u32, Error> { self.snapshot()?.write(cancelled).map_err(|text| Error::Io(std::io::Error::other(text))) }
}
