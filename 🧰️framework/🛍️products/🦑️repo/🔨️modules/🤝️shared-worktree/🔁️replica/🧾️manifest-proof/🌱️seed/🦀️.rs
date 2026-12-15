//! 🌱️ The seed of a manifest from the newest snapshot of the store: a thread reads the snapshot entry by entry and hands the rows over in small batches through a bounded channel, so the replica folds them into its own manifest (or into the table of a proof) turn by turn and never holds a second copy of the snapshot; the tail behind the cursors of the snapshot is then read by the ordinary rounds.
//! @see ../../../📒️journal/📸️snapshot/🦀️.rs

use semio_framework_replica_journal::{event::{Cursor, Entry}, snapshot::{read_newest_snapshot, Manifest, Newest}};
use std::{collections::BTreeMap, path::PathBuf, sync::{atomic::{AtomicBool, AtomicU64, Ordering}, mpsc::{sync_channel, Receiver, SyncSender, TryRecvError}, Arc}, time::{Duration, Instant}};

const BATCH_ROWS: usize = 4096;
const QUEUED_BATCHES: usize = 8;

/// ⏳️ How long the reader may show no sign of life (no chunk read, no row taken over) before the seed ends as failed: a read that hangs on a share must not keep a replica in its seed for hours.
pub const STALL: Duration = Duration::from_secs(120);

/// 📦️ What the reader thread hands over.
pub enum Piece { Rows(Vec<(String, Entry)>), Done { hlc: String, cursors: BTreeMap<String, Cursor> }, Absent, Failed(String) }

/// 💓️ What the reader thread counts while it works: every row it parsed and every chunk it asked to read, so the replica sees progress long before the first batch is full and notices a thread that stopped.
#[derive(Default)]
struct Meter { rows: AtomicU64, beats: AtomicU64 }

/// 📦️ The manifest the reader fills: rows go to the replica in batches.
pub struct Channel { tx: SyncSender<Piece>, batch: Vec<(String, Entry)>, meter: Arc<Meter> }

impl Channel {
    fn flush(&mut self) { if !self.batch.is_empty() { let _ = self.tx.send(Piece::Rows(std::mem::take(&mut self.batch))); } }
}

impl Manifest for Channel {
    fn keys(&self) -> Vec<String> { Vec::new() }
    fn get(&self, _path: &str) -> Option<Entry> { None }
    fn set(&mut self, path: &str, entry: Entry) { self.meter.rows.fetch_add(1, Ordering::Relaxed); self.batch.push((path.to_owned(), entry)); if self.batch.len() >= BATCH_ROWS { self.flush(); } }
}

/// 📖️ What a reader gets: a fresh manifest to fill and the cancellation to poll (every poll counts as a sign of life).
pub struct Reading { tx: SyncSender<Piece>, cancel: Arc<AtomicBool>, meter: Arc<Meter> }

impl Reading {
    /// 📦️ A manifest whose rows reach the replica.
    pub fn channel(&self) -> Channel { Channel { tx: self.tx.clone(), batch: Vec::new(), meter: self.meter.clone() } }
    /// 🛑️ Whether the replica gave up on this seed; also tells it the reader is alive.
    pub fn stopped(&self) -> bool { self.meter.beats.fetch_add(1, Ordering::Relaxed); self.cancel.load(Ordering::SeqCst) }
}

/// 🌱️ A seed in progress: the receiving end of the reader thread, the rows seen so far and the cursors the snapshot covers once it ended.
pub struct Seed {
    rx: Receiver<Piece>,
    cancel: Arc<AtomicBool>,
    meter: Arc<Meter>,
    stall: Duration,
    seen: u64,
    moved: Instant,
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
    start_with(why, STALL, move |reading| read_newest_snapshot(&store, None, &|| reading.channel(), &|| reading.stopped()).map_err(|error| format!("{error:?}")))
}

/// 🌱️ Starts a seed over any reader: `read` fills `reading.channel()` and answers the newest snapshot, none or a failure; a reader that shows no sign of life for `stall` ends the seed as failed.
pub fn start_with(why: &'static str, stall: Duration, read: impl FnOnce(&Reading) -> Result<Option<Newest<Channel>>, String> + Send + 'static) -> Seed {
    let (tx, rx) = sync_channel(QUEUED_BATCHES);
    let cancel = Arc::new(AtomicBool::new(false));
    let meter = Arc::new(Meter::default());
    let reading = Reading { tx: tx.clone(), cancel: cancel.clone(), meter: meter.clone() };
    std::thread::spawn(move || {
        match read(&reading) {
            Ok(Some(mut newest)) => { newest.manifest.flush(); let _ = tx.send(Piece::Done { hlc: newest.hlc, cursors: newest.cursors }); }
            Ok(None) => { let _ = tx.send(Piece::Absent); }
            Err(text) => { let _ = tx.send(Piece::Failed(text)); }
        }
    });
    Seed { rx, cancel, meter, stall, seen: 0, moved: Instant::now(), why, rows: 0, ended: false, absent: false, failure: None, hlc: String::new(), cursors: BTreeMap::new() }
}

impl Seed {
    /// 🌊️ Takes the rows that arrived (for at most `slice`) and gives each to `take`; true once the thread ended, whatever it ended with.
    pub fn drain(&mut self, slice: Duration, take: &mut dyn FnMut(String, Entry)) -> bool {
        let (started, before) = (Instant::now(), self.rows);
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
        self.watch(self.rows > before);
        self.ended
    }

    /// 🔬️ How many rows the reader parsed so far, also those still in flight (`rows` counts what the replica took over).
    pub fn progress(&self) -> u64 { self.meter.rows.load(Ordering::Relaxed).max(self.rows) }

    fn watch(&mut self, took: bool) {
        let beats = self.meter.beats.load(Ordering::Relaxed);
        if took || beats != self.seen { self.seen = beats; self.moved = Instant::now(); return; }
        if self.ended || self.moved.elapsed() < self.stall { return; }
        self.cancel.store(true, Ordering::SeqCst);
        self.failure = Some(format!("the snapshot reader showed no sign of life for {} s", self.stall.as_secs()));
        self.ended = true;
    }
}
