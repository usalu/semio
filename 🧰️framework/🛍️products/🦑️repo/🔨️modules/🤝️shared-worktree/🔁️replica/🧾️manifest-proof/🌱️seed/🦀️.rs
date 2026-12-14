//! 🌱️ The seed of a manifest from the newest snapshot of the store: a thread reads the snapshot entry by entry and hands the rows over in small batches through a bounded channel, so the replica folds them into its own manifest (or into the table of a proof) turn by turn and never holds a second copy of the snapshot; the tail behind the cursors of the snapshot is then read by the ordinary rounds.
//! @see ../../../📒️journal/📸️snapshot/🦀️.rs

use semio_framework_replica_journal::{event::{Cursor, Entry}, snapshot::{read_newest_snapshot, Manifest}};
use std::{collections::BTreeMap, path::PathBuf, sync::{atomic::{AtomicBool, Ordering}, mpsc::{sync_channel, Receiver, SyncSender, TryRecvError}, Arc}, time::{Duration, Instant}};

const BATCH_ROWS: usize = 4096;
const QUEUED_BATCHES: usize = 8;

/// 📦️ What the reader thread hands over.
pub enum Piece { Rows(Vec<(String, Entry)>), Done { hlc: String, cursors: BTreeMap<String, Cursor> }, Absent, Failed(String) }

struct Channel { tx: SyncSender<Piece>, batch: Vec<(String, Entry)> }

impl Channel {
    fn flush(&mut self) { if !self.batch.is_empty() { let _ = self.tx.send(Piece::Rows(std::mem::take(&mut self.batch))); } }
}

impl Manifest for Channel {
    fn keys(&self) -> Vec<String> { Vec::new() }
    fn get(&self, _path: &str) -> Option<Entry> { None }
    fn set(&mut self, path: &str, entry: Entry) { self.batch.push((path.to_owned(), entry)); if self.batch.len() >= BATCH_ROWS { self.flush(); } }
}

/// 🌱️ A seed in progress: the receiving end of the reader thread, the rows seen so far and the cursors the snapshot covers once it ended.
pub struct Seed {
    rx: Receiver<Piece>,
    cancel: Arc<AtomicBool>,
    pub why: &'static str,
    pub rows: u64,
    pub ended: bool,
    pub absent: bool,
    pub failure: Option<String>,
    pub hlc: String,
    pub cursors: BTreeMap<String, Cursor>,
}

impl Drop for Seed { fn drop(&mut self) { self.cancel.store(true, Ordering::SeqCst); } }

/// 🌱️ Starts the reader thread over the store: at most `QUEUED_BATCHES` batches of `BATCH_ROWS` rows are in flight, so the memory above the manifest of the replica is a few MiB.
pub fn start(store: PathBuf, why: &'static str) -> Seed {
    let (tx, rx) = sync_channel(QUEUED_BATCHES);
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    std::thread::spawn(move || {
        let stopped = || flag.load(Ordering::SeqCst);
        let make = || Channel { tx: tx.clone(), batch: Vec::new() };
        match read_newest_snapshot(&store, None, &make, &stopped) {
            Ok(Some(mut newest)) => { newest.manifest.flush(); let _ = tx.send(Piece::Done { hlc: newest.hlc, cursors: newest.cursors }); }
            Ok(None) => { let _ = tx.send(Piece::Absent); }
            Err(error) => { let _ = tx.send(Piece::Failed(format!("{error:?}"))); }
        }
    });
    Seed { rx, cancel, why, rows: 0, ended: false, absent: false, failure: None, hlc: String::new(), cursors: BTreeMap::new() }
}

impl Seed {
    /// 🌊️ Takes the rows that arrived (for at most `slice`) and gives each to `take`; true once the thread ended, whatever it ended with.
    pub fn drain(&mut self, slice: Duration, take: &mut dyn FnMut(String, Entry)) -> bool {
        let started = Instant::now();
        while !self.ended {
            match self.rx.try_recv() {
                Ok(Piece::Rows(rows)) => { self.rows += rows.len() as u64; for (path, entry) in rows { take(path, entry); } }
                Ok(Piece::Done { hlc, cursors }) => { self.hlc = hlc; self.cursors = cursors; self.ended = true; }
                Ok(Piece::Absent) => { self.absent = true; self.ended = true; }
                Ok(Piece::Failed(text)) => { self.failure = Some(text); self.ended = true; }
                Err(TryRecvError::Empty) => { if started.elapsed() >= slice { break; } std::thread::sleep(Duration::from_millis(2)); continue; }
                Err(TryRecvError::Disconnected) => { self.failure = Some("the snapshot reader ended without a result".to_owned()); self.ended = true; }
            }
            if started.elapsed() >= slice { break; }
        }
        self.ended
    }
}
