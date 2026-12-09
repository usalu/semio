//! 📜️ An append-only event log of checksummed frames with a rebuildable index, crash-safe and shared by many processes. See the schema in [`🧬️schema`](../🧬️schema/🔣️.json).

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

#[path = "📼️backing/🦀️.rs"]
mod backing;
#[path = "🧾️frame/🦀️.rs"]
mod frame;
#[path = "🗂️index/🦀️.rs"]
mod index;

use backing::Backing;
use frame::{decode, encode, header, parse_header, LAYOUT};
pub use frame::{crc32, Event, Op};
pub use index::Entry;
use index::Index;

/// 🗣️ The two interface languages; none is the default.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Language {
    En,
    De,
}

/// 🚨️ Why a log operation failed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LogError {
    Io(String),
    Corrupt(String),
    Foreign,
    Cancelled,
    Limit(&'static str),
    Range,
}

impl LogError {
    /// 💬️ The message in the requested language.
    pub fn message(&self, language: Language) -> String {
        let (en, de) = match self {
            Self::Io(detail) => (format!("event log I/O failed: {detail}"), format!("Ein-/Ausgabe des Ereignisprotokolls fehlgeschlagen: {detail}")),
            Self::Corrupt(detail) => (format!("event log is corrupt: {detail}"), format!("Das Ereignisprotokoll ist beschädigt: {detail}")),
            Self::Foreign => ("the file is not an event log".to_string(), "Die Datei ist kein Ereignisprotokoll".to_string()),
            Self::Cancelled => ("the operation was cancelled".to_string(), "Der Vorgang wurde abgebrochen".to_string()),
            Self::Limit(what) => (format!("event log limit exceeded: {what}"), format!("Grenze des Ereignisprotokolls überschritten: {what}")),
            Self::Range => ("the byte range lies outside the record".to_string(), "Der Bytebereich liegt außerhalb des Eintrags".to_string()),
        };
        match language {
            Language::En => en,
            Language::De => de,
        }
    }
}

impl std::fmt::Display for LogError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} / {}", self.message(Language::En), self.message(Language::De))
    }
}

impl std::error::Error for LogError {}

impl From<std::io::Error> for LogError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

/// ⚖️ Why a command did not become durable: the command refused it or the log failed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Commit<E> {
    Rejected(E),
    Log(LogError),
}

impl<E> From<LogError> for Commit<E> {
    fn from(error: LogError) -> Self {
        Self::Log(error)
    }
}

/// 📊️ How far an expensive operation has come.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Progress {
    pub phase: Phase,
    pub done: u64,
    pub total: u64,
}

/// 🧭️ The expensive phases that report progress.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Replay,
    Compact,
    Lock,
}

/// 🎛️ Progress and cancellation of one operation.
pub struct Control<'a> {
    pub cancelled: &'a dyn Fn() -> bool,
    pub progress: &'a dyn Fn(Progress),
}

impl Control<'static> {
    /// 🕊️ Never cancelled and silent.
    pub const NONE: Control<'static> = Control { cancelled: &|| false, progress: &|_| {} };
}

impl Control<'_> {
    fn check(&self) -> Result<(), LogError> {
        if (self.cancelled)() { Err(LogError::Cancelled) } else { Ok(()) }
    }
}

/// ⚙️ How a store is opened.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub sync: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { sync: true }
    }
}

struct Inner {
    backing: Backing,
    index: Index,
    cursor: u64,
    generation: u64,
    path: Option<PathBuf>,
    sync: bool,
    sealed_at: Option<u64>,
}

/// 👁️ The state of the log as of the moment a command or query runs.
pub struct View<'a> {
    inner: &'a Inner,
}

impl View<'_> {
    /// 🔎️ The metadata of one record.
    pub fn entry(&self, table: u8, key: &[u8]) -> Option<Entry> {
        self.inner.index.get(table, key).map(index::Record::entry)
    }

    /// 📖️ Reads `length` bytes of a record from `offset`.
    pub fn read(&self, table: u8, key: &[u8], offset: u64, length: u64) -> Result<Vec<u8>, LogError> {
        let record = self.inner.index.get(table, key).ok_or(LogError::Range)?;
        let mut bytes = Vec::with_capacity(length as usize);
        for (at, len) in record.spans(offset, length)? {
            bytes.extend_from_slice(&self.inner.backing.read(at, len)?);
        }
        Ok(bytes)
    }

    /// 📚️ Reads a whole record.
    pub fn read_all(&self, table: u8, key: &[u8]) -> Result<Option<Vec<u8>>, LogError> {
        self.entry(table, key).map(|entry| self.read(table, key, 0, entry.len)).transpose()
    }

    /// 📇️ The records of `table` whose keys start with `prefix`, in key order.
    pub fn scan<'v>(&'v self, table: u8, prefix: &'v [u8]) -> impl Iterator<Item = (&'v [u8], Entry)> + 'v {
        self.inner.index.prefixed(table, prefix).map(|(key, record)| (key, record.entry()))
    }

    /// ⏭️ The first record of `table` whose key starts with `prefix` and follows `after`.
    pub fn after(&self, table: u8, prefix: &[u8], after: Option<&[u8]>) -> Option<(Vec<u8>, Entry)> {
        self.inner.index.after(table, prefix, after).map(|(key, record)| (key.to_vec(), record.entry()))
    }

    /// 🔝️ The last record of `table` whose key starts with `prefix`.
    pub fn latest(&self, table: u8, prefix: &[u8]) -> Option<(Vec<u8>, Entry)> {
        self.inner.index.latest(table, prefix).map(|(key, record)| (key.to_vec(), record.entry()))
    }

    /// 📏️ The live bytes and the bytes of the whole log.
    pub fn sizes(&self) -> (u64, u64) {
        (self.inner.index.live, self.inner.cursor)
    }
}

struct Exclusive<'a>(&'a File);

impl Drop for Exclusive<'_> {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

/// 🗃️ A log opened by this process: commands append atomic frames, queries read the folded index.
pub struct LogStore {
    inner: Mutex<Inner>,
    lock: Option<File>,
}

fn open_file(path: &Path, create: bool) -> Result<File, LogError> {
    OpenOptions::new().read(true).write(true).create(create).truncate(false).open(path).map_err(Into::into)
}

fn sidecar(path: &Path, extension: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(extension);
    PathBuf::from(name)
}

fn sync_directory(path: &Path) -> Result<(), LogError> {
    #[cfg(unix)]
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        File::open(parent)?.sync_all()?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

enum Scan {
    End,
    Torn(u64),
    Bad(u64),
}

impl Inner {
    fn lock_failed() -> LogError {
        LogError::Io("log lock failed".into())
    }

    fn scan(&mut self, control: &Control<'_>) -> Result<Scan, LogError> {
        let layout = &*LAYOUT;
        let total = self.backing.len()?;
        let mut pos = self.cursor;
        let mut window: Vec<u8> = Vec::new();
        let mut window_at = pos;
        control.check()?;
        (control.progress)(Progress { phase: Phase::Replay, done: pos, total });
        let mut reported = pos;
        while pos + layout.frame_head as u64 <= total {
            let have = |window: &Vec<u8>, window_at: u64, pos: u64, need: usize| pos >= window_at && (pos - window_at) as usize + need <= window.len();
            if !have(&window, window_at, pos, layout.frame_head) {
                window = self.backing.read_up_to(pos, layout.scan_chunk)?;
                window_at = pos;
            }
            let start = (pos - window_at) as usize;
            let len = u32::from_le_bytes(window[start..start + 4].try_into().expect("frame length")) as usize;
            let crc = u32::from_le_bytes(window[start + 4..start + 8].try_into().expect("frame checksum"));
            if len < 4 || len > layout.max_frame {
                return Ok(if pos + layout.frame_head as u64 + len.min(layout.max_frame) as u64 >= total { Scan::Torn(pos) } else { Scan::Bad(pos) });
            }
            let end = pos + (layout.frame_head + len) as u64;
            if end > total {
                return Ok(Scan::Torn(pos));
            }
            if !have(&window, window_at, pos, layout.frame_head + len) {
                window = self.backing.read_up_to(pos, layout.scan_chunk.max(layout.frame_head + len))?;
                window_at = pos;
            }
            let start = (pos - window_at) as usize;
            let body = &window[start + layout.frame_head..start + layout.frame_head + len];
            if crc32(body) != crc {
                return Ok(if end == total { Scan::Torn(pos) } else { Scan::Bad(pos) });
            }
            let events = decode(body)?;
            for event in &events {
                if event.op == Op::Seal {
                    self.sealed_at = Some(pos);
                    self.generation = self.generation.max(event.aux.saturating_sub(1));
                    return Ok(Scan::End);
                }
                self.index.apply(event.op, event.table, &event.key, event.flags, event.aux, event.placed, pos)?;
            }
            pos = end;
            self.cursor = pos;
            if pos - reported >= layout.scan_chunk as u64 {
                reported = pos;
                control.check()?;
                (control.progress)(Progress { phase: Phase::Replay, done: pos, total });
            }
        }
        Ok(Scan::End)
    }

    fn adopt(&mut self, path: &Path, control: &Control<'_>) -> Result<(), LogError> {
        let file = open_file(path, false)?;
        let backing = Backing::File(file);
        let generation = parse_header(&backing.read_up_to(0, LAYOUT.header_bytes)?)?;
        self.backing = backing;
        self.index.clear();
        self.cursor = LAYOUT.header_bytes as u64;
        self.generation = generation;
        self.sealed_at = None;
        self.replay(control, false)
    }

    fn replay(&mut self, control: &Control<'_>, repair: bool) -> Result<(), LogError> {
        match self.scan(control)? {
            Scan::End => Ok(()),
            Scan::Torn(at) if repair => {
                self.backing.truncate(at)?;
                Ok(())
            }
            Scan::Torn(_) => Ok(()),
            Scan::Bad(at) => Err(LogError::Corrupt(format!("checksum mismatch at byte {at}"))),
        }
    }

    fn refresh(&mut self, control: &Control<'_>, repair: bool) -> Result<(), LogError> {
        self.replay(control, repair)?;
        if self.sealed_at.is_some() {
            let Some(path) = self.path.clone() else { return Ok(()) };
            let current = parse_header(&open_file(&path, false).map(Backing::File)?.read_up_to(0, LAYOUT.header_bytes)?)?;
            if current > self.generation {
                self.adopt(&path, control)?;
                return self.refresh(control, repair);
            }
            if repair {
                let at = self.sealed_at.take().unwrap_or(self.cursor);
                self.backing.truncate(at)?;
                self.backing.sync()?;
            }
        }
        Ok(())
    }
}

impl LogStore {
    /// 📂️ Opens or creates the log at `path`, replaying it into the index.
    pub fn open(path: &Path, options: Options, control: &Control<'_>) -> Result<Self, LogError> {
        if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        let lock = open_file(&sidecar(path, ".lock"), true)?;
        let store = Self {
            inner: Mutex::new(Inner { backing: Backing::Memory(Vec::new()), index: Index::default(), cursor: 0, generation: 0, path: Some(path.to_owned()), sync: options.sync, sealed_at: None }),
            lock: Some(lock),
        };
        {
            let mut inner = store.guard();
            let _held = store.exclusive(control)?;
            let file = open_file(path, true)?;
            let fresh = file.metadata()?.len() == 0;
            inner.backing = Backing::File(file);
            if fresh {
                inner.backing.write(0, &header(1))?;
                inner.backing.sync()?;
                sync_directory(path)?;
            }
            inner.adopt(path, control)?;
            inner.refresh(control, true)?;
        }
        Ok(store)
    }

    /// 🫧️ Opens a log that lives in memory only.
    pub fn open_memory() -> Self {
        let mut backing = Backing::Memory(Vec::new());
        backing.write(0, &header(1)).expect("memory header");
        Self { inner: Mutex::new(Inner { backing, index: Index::default(), cursor: LAYOUT.header_bytes as u64, generation: 1, path: None, sync: false, sealed_at: None }), lock: None }
    }

    fn guard(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn exclusive(&self, control: &Control<'_>) -> Result<Option<Exclusive<'_>>, LogError> {
        let Some(file) = &self.lock else { return Ok(None) };
        let mut delay = Duration::from_micros(50);
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Some(Exclusive(file))),
                Err(TryLockError::WouldBlock) => {
                    control.check()?;
                    (control.progress)(Progress { phase: Phase::Lock, done: 0, total: 0 });
                    std::thread::sleep(delay);
                    delay = (delay * 2).min(Duration::from_millis(20));
                }
                Err(TryLockError::Error(_)) => return Err(Inner::lock_failed()),
            }
        }
    }

    /// 🔍️ Runs a query against the log as other processes have extended it.
    pub fn view<T>(&self, control: &Control<'_>, query: impl FnOnce(&View<'_>) -> Result<T, LogError>) -> Result<T, LogError> {
        let mut inner = self.guard();
        inner.refresh(control, false)?;
        query(&View { inner: &inner })
    }

    /// ✍️ Decides on the latest state under the exclusive log lock; the returned events become durable as one atomic frame.
    pub fn commit<T, E>(&self, control: &Control<'_>, decide: impl FnOnce(&View<'_>) -> Result<(Vec<Event>, T), E>) -> Result<T, Commit<E>> {
        let mut inner = self.guard();
        let _held = self.exclusive(control)?;
        inner.refresh(control, true)?;
        let (events, outcome) = decide(&View { inner: &inner }).map_err(Commit::Rejected)?;
        if events.is_empty() {
            return Ok(outcome);
        }
        let (frame, placed) = encode(&events)?;
        let at = inner.cursor;
        inner.backing.write(at, &frame)?;
        if inner.sync {
            inner.backing.sync()?;
        }
        for (event, value) in events.iter().zip(&placed) {
            inner.index.apply(event.op, event.table, &event.key, event.flags, event.aux, *value, at)?;
        }
        inner.cursor = at + frame.len() as u64;
        Ok(outcome)
    }

    /// 🧮️ Whether the dead bytes of the log outweigh the live ones.
    pub fn needs_compaction(&self) -> bool {
        let inner = self.guard();
        inner.path.is_some() && inner.cursor.saturating_sub(inner.index.live) > inner.index.live.max(LAYOUT.garbage_floor)
    }

    /// 🗜️ Rewrites the live records into a fresh generation and swaps it in atomically.
    pub fn compact(&self, control: &Control<'_>) -> Result<(), LogError> {
        let mut inner = self.guard();
        let Some(path) = inner.path.clone() else { return Ok(()) };
        let _held = self.exclusive(control)?;
        inner.refresh(control, true)?;
        let layout = &*LAYOUT;
        let next = inner.generation + 1;
        let staging = sidecar(&path, &format!(".compact-{}", std::process::id()));
        let result = (|| {
            let mut file = Backing::File(open_file(&staging, true)?);
            file.truncate(0)?;
            file.write(0, &header(next))?;
            let mut at = layout.header_bytes as u64;
            let total = inner.index.live;
            let mut done = 0_u64;
            let mut batch: Vec<Event> = Vec::new();
            let mut batch_bytes = 0_usize;
            let flush = |file: &mut Backing, batch: &mut Vec<Event>, at: &mut u64| -> Result<(), LogError> {
                if batch.is_empty() {
                    return Ok(());
                }
                let (frame, _) = encode(batch)?;
                file.write(*at, &frame)?;
                *at += frame.len() as u64;
                batch.clear();
                Ok(())
            };
            for (table, key, record) in inner.index.records() {
                let mut first = true;
                let emit = |bytes: Vec<u8>, batch: &mut Vec<Event>, batch_bytes: &mut usize, first: &mut bool| {
                    let event = if *first { Event::set(table, key, &bytes).with(record.flags, record.aux) } else { Event::add(table, key, &bytes) };
                    *first = false;
                    *batch_bytes += layout.event_head + key.len() + bytes.len();
                    batch.push(event);
                };
                if record.len == 0 {
                    emit(Vec::new(), &mut batch, &mut batch_bytes, &mut first);
                }
                for (extent_at, extent_len) in record.all_spans() {
                    let mut piece = 0;
                    while piece < extent_len {
                        let take = (extent_len - piece).min(layout.compaction_frame);
                        emit(inner.backing.read(extent_at + piece as u64, take)?, &mut batch, &mut batch_bytes, &mut first);
                        piece += take;
                        done += take as u64;
                        if batch_bytes >= layout.compaction_frame {
                            flush(&mut file, &mut batch, &mut at)?;
                            batch_bytes = 0;
                            control.check()?;
                            (control.progress)(Progress { phase: Phase::Compact, done, total });
                        }
                    }
                }
            }
            flush(&mut file, &mut batch, &mut at)?;
            file.sync()?;
            Ok::<(), LogError>(())
        })();
        if let Err(error) = result {
            let _ = std::fs::remove_file(&staging);
            return Err(error);
        }
        let (frame, _) = encode(&[Event::seal(next)])?;
        let end = inner.cursor;
        inner.backing.write(end, &frame)?;
        inner.backing.sync()?;
        std::fs::rename(&staging, &path)?;
        sync_directory(&path)?;
        inner.adopt(&path, control)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
