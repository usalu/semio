//! 💽️ The saving and snapshotting of a replica over the state of `semio_framework_replica_engine_persist`.
//! @see ../../💽️engine-persist/🦀️.rs

use super::{Error, Replica};
use semio_framework_replica_engine_persist::{state_paths, to_state, Saving, Snapshot};
use semio_framework_replica_engine_base::Known;
use semio_framework_replica_journal::event::Operation;
use std::fs;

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
        let queue = held.into_iter().filter_map(|path| self.manifest.get(path).map(|entry| (path.clone(), to_state(&Known { entry: entry.clone(), mtime_ms: 0.0, seen_ms: None, unverified: false })))).collect();
        let uncounted: std::collections::HashSet<String> = { let rules = self.rules(); self.files.iter().filter(|(_, known)| !matches!(known.entry.operation, Operation::Delete)).map(|(path, _)| path).chain(self.queue.iter().filter(|path| self.manifest.get(*path).is_some_and(|entry| !matches!(entry.operation, Operation::Delete)))).filter(|path| !semio_framework_replica_boundary::policy::shared(path, false, &rules)).cloned().collect() };
        self.generation += 1;
        Ok(Snapshot { paths, good: self.checkpoint_good.clone(), refresh, files, queue, clock: self.clock, cursors: self.cursors.clone(), memos: { let mut memos = self.memos.clone(); memos.insert(crate::KEPT_MEMO.to_owned(), self.kept_marks_memo()); memos.insert(crate::ALIVE_MEMO.to_owned(), semio_framework_replica_engine_base::wall(&self.settings).to_string().into_bytes()); memos }, generation: self.generation, basis: self.manifest_basis(), uncounted })
    }

    /// 💾️ Saves the state on a thread of its own; the replica goes on while the checkpoint is built and written.
    pub fn save_state_in_background(&mut self) -> Result<Saving, Error> { let snapshot = self.snapshot()?; Ok(Saving { handle: std::thread::spawn(move || snapshot.write(&|| false)) }) }

    /// 💾️ Writes a whole checkpoint of the known files, the manifest still waiting to be applied, the clock and the cursors, then empties the log; the durability barrier of the applies goes first, so no row names a file whose bytes or rename are not durable, and a write killed halfway leaves the old checkpoint.
    pub fn save_state(&mut self, cancelled: &dyn Fn() -> bool) -> Result<u32, Error> { self.snapshot()?.write(cancelled).map_err(|text| Error::Io(std::io::Error::other(text))) }
}
