//! ⚙️ The publish and follow core of a replica in Rust: local changes of explicit paths become journal events, journal events of other origins become files of the worktree; the same scenarios as the TypeScript daemon (`🧬️schema/🔣️.json`) play against both.
//! @see ./🧪️tests/🧫️fixtures/🌐️scenarios.json

use semio_framework_replica_boundary::{hash::hash_file, ignore::Ignore, policy::{link_refusal, refuse_path, shared}};
use semio_framework_replica_journal::{append::append_events, blob::{store_blob, StoreOptions}, event::{Entry, Event, Kind, Operation}, hlc::{self, Clock}, read::read_event_spans, store::{ensure_directory, list_origins, store_paths}, Cancelled, Error as JournalError};
use semio_framework_watch_policy::{Admit, ChurnGate};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet, HashMap, HashSet}, fs, io, path::{Path, PathBuf}, rc::Rc, sync::LazyLock};

#[path = "🛬️follow/🦀️.rs"]
pub mod follow;
#[path = "🔏️rules/🦀️.rs"]
pub mod rules;
#[path = "🌿️stage/🦀️.rs"]
pub mod stage;
#[path = "🧯️gate/🦀️.rs"]
pub mod gate;
#[path = "💽️persist/🦀️.rs"]
pub mod persist;
#[path = "../⚓️durable/🦀️.rs"]
pub mod durable;
#[path = "🚧️faults/🦀️.rs"]
pub mod faults;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("engine schema")["definitions"]["Policy"]["const"].clone());

/// 📐️ One number of the engine policy.
pub fn policy(key: &str) -> u64 { POLICY[key].as_u64().unwrap_or_else(|| panic!("engine policy {key}")) }

/// 🚫️ Why an engine step did not complete.
#[derive(Debug)]
pub enum Error { Journal(JournalError), Io(io::Error), ClockAhead(u64), OriginTaken(String), Killed }

impl From<JournalError> for Error { fn from(error: JournalError) -> Self { Self::Journal(error) } }
impl From<io::Error> for Error { fn from(error: io::Error) -> Self { Self::Io(error) } }

/// 💥️ Numbers the mutations of an engine and lets a test kill the process at one of them, before it happened or right after it happened; once dead every further mutation fails.
#[derive(Default)]
pub struct Kill { count: std::cell::Cell<usize>, armed: std::cell::Cell<Option<(usize, bool)>>, dead: std::cell::Cell<bool>, names: std::cell::RefCell<Vec<String>> }

impl Kill {
    /// 💥️ Restarts the count at zero and forgets the death.
    pub fn reset(&self) { self.count.set(0); self.armed.set(None); self.dead.set(false); self.names.borrow_mut().clear(); }
    /// 💥️ Kills at mutation `index`, after it when `after`.
    pub fn arm(&self, index: usize, after: bool) { self.armed.set(Some((index, after))); }
    /// 🔢️ How many mutations ran since the reset.
    pub fn counted(&self) -> usize { self.count.get() }
    /// 📜️ The names of the mutations since the reset.
    pub fn named(&self) -> Vec<String> { self.names.borrow().clone() }
    /// 🔌️ Lets the process live again, as a restart does.
    pub fn revive(&self) { self.armed.set(None); self.dead.set(false); }
    pub(crate) fn point<T>(&self, name: &str, run: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> {
        if self.dead.get() { return Err(Error::Killed); }
        let index = self.count.get();
        self.count.set(index + 1);
        self.names.borrow_mut().push(name.to_owned());
        if self.armed.get() == Some((index, false)) { self.dead.set(true); return Err(Error::Killed); }
        let value = run()?;
        if self.armed.get() == Some((index, true)) { self.dead.set(true); return Err(Error::Killed); }
        Ok(value)
    }
}

/// 🔧️ The settings of one replica.
#[derive(Clone)]
pub struct Settings { pub worktree: PathBuf, pub store: PathBuf, pub origin: String, pub group: String, pub key: Option<String>, pub modeless: bool, pub now: Rc<dyn Fn() -> u64>, pub kill: Option<Rc<Kill>> }

impl Settings {
    pub(crate) fn mutate<T>(&self, name: &str, run: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> { match &self.kill { Some(kill) => kill.point(name, run), None => run() } }
}

/// 🧾️ What a replica knows of one path it applied or published.
#[derive(Clone, Debug, PartialEq)]
pub struct Known { pub entry: Entry, pub mtime_ms: f64, pub seen_ms: Option<f64> }

impl Known {
    fn racy(&self) -> bool { self.seen_ms.is_none_or(|seen| seen - self.mtime_ms < policy("racyMilliseconds") as f64) }
}

/// 📋️ What one publish turn did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report { pub scanned: u64, pub published: u64, pub deleted: u64, pub touched: u64, pub bytes: u64, pub restored: u64, pub retry: Vec<String> }

/// 🪞️ One replica: its files, the manifest folded from every origin, the read cursors and the clock.
pub struct Replica {
    pub settings: Settings,
    pub files: BTreeMap<String, Known>,
    pub manifest: HashMap<String, Entry>,
    pub cursors: BTreeMap<String, semio_framework_replica_journal::event::Cursor>,
    pub clock: Clock,
    pub memos: BTreeMap<String, Vec<u8>>,
    pub ignore: Ignore,
    pub(crate) churn: ChurnGate,
    pub(crate) home: bool,
    pub(crate) dropped: HashMap<String, String>,
    pub queue: BTreeSet<String>,
    pub(crate) bases: HashMap<String, String>,
    pub gate: gate::Gate,
    pub generation: u32,
    pub paused: bool,
    pub capped: Vec<String>,
    pub latency: semio_framework_replica_tiers::Latency,
    pub sampling: bool,
    pub started_ms: u64,
    pub durability: durable::Durability,
    pub torn: durable::TornLedger,
    pub faults: faults::Faults,
    pub(crate) reader: Option<Reader>,
}

/// ⏱️ The wall clock of the settings.
pub fn wall(settings: &Settings) -> u64 { (settings.now)() }

/// 🛣️ The absolute path of a worktree-relative path.
pub fn absolute(root: &Path, path: &str) -> PathBuf { path.split('/').fold(root.to_owned(), |base, part| base.join(part)) }

pub(crate) fn mtime_of(meta: &fs::Metadata) -> f64 {
    meta.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |span| span.as_secs() as f64 * 1000.0 + f64::from(span.subsec_nanos()) / 1e6)
}

#[cfg(unix)]
fn executable_of(meta: &fs::Metadata) -> bool { use std::os::unix::fs::PermissionsExt; meta.permissions().mode() & 0o111 != 0 }
#[cfg(not(unix))]
fn executable_of(_: &fs::Metadata) -> bool { false }

/// 🎚️ Gives the executable bit back to a file whose content changed while the fleet records it as executable: an editor that saves atomically drops the bit, a content change alone never clears it.
#[cfg(unix)]
fn restore_executable(target: &Path) { use std::os::unix::fs::PermissionsExt; let _ = fs::set_permissions(target, fs::Permissions::from_mode(0o755)); }
#[cfg(not(unix))]
fn restore_executable(_: &Path) {}

fn never() -> bool { false }

type Read = (String, Option<semio_framework_replica_journal::event::Cursor>, Result<semio_framework_replica_journal::read::Spans, JournalError>);

/// 📖️ Reads the new events of every origin of the store behind its cursor, up to 16 origins at once: the heads sit on a share whose every stat is slow, so the rounds overlap.
fn read_all(store: &Path, cursors: BTreeMap<String, semio_framework_replica_journal::event::Cursor>) -> Result<Vec<Read>, JournalError> {
    let origins = list_origins(store)?;
    let limit = policy("readEvents") as usize;
    let jobs: Vec<(String, Option<semio_framework_replica_journal::event::Cursor>)> = origins.into_iter().map(|origin| { let cursor = cursors.get(&origin).copied(); (origin, cursor) }).collect();
    let slots: Vec<std::sync::Mutex<Option<Result<semio_framework_replica_journal::read::Spans, JournalError>>>> = jobs.iter().map(|_| std::sync::Mutex::new(None)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..jobs.len().clamp(1, 16) {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((origin, cursor)) = jobs.get(index) else { break };
                *slots[index].lock().unwrap() = Some(read_event_spans(store, origin, *cursor, None, None, Some(limit), &never as Cancelled<'_>));
            });
        }
    });
    Ok(jobs.into_iter().zip(slots).map(|((origin, cursor), slot)| (origin, cursor, slot.into_inner().unwrap().expect("every origin was read"))).collect())
}

struct Mailbox { request: std::sync::Mutex<Option<BTreeMap<String, semio_framework_replica_journal::event::Cursor>>>, wake: std::sync::Condvar, ready: std::sync::Mutex<Option<Result<Vec<Read>, JournalError>>>, stop: std::sync::atomic::AtomicBool }

/// 🔭️ The thread that reads the journals of the store while the replica serves: it reads one round per request and keeps its result until the replica takes it.
pub(crate) struct Reader { mailbox: std::sync::Arc<Mailbox>, asked: bool }

impl Reader {
    fn start(store: PathBuf) -> Self {
        let mailbox = std::sync::Arc::new(Mailbox { request: std::sync::Mutex::new(None), wake: std::sync::Condvar::new(), ready: std::sync::Mutex::new(None), stop: std::sync::atomic::AtomicBool::new(false) });
        let own = mailbox.clone();
        std::thread::spawn(move || loop {
            let cursors = {
                let mut held = own.request.lock().unwrap();
                loop {
                    if own.stop.load(std::sync::atomic::Ordering::Relaxed) { return; }
                    if let Some(cursors) = held.take() { break cursors; }
                    held = own.wake.wait(held).unwrap();
                }
            };
            let round = read_all(&store, cursors);
            *own.ready.lock().unwrap() = Some(round);
        });
        Self { mailbox, asked: false }
    }

    fn take(&mut self, cursors: &BTreeMap<String, semio_framework_replica_journal::event::Cursor>) -> Option<Result<Vec<Read>, JournalError>> {
        let round = self.mailbox.ready.lock().unwrap().take();
        if round.is_some() || !self.asked {
            self.asked = true;
            *self.mailbox.request.lock().unwrap() = Some(cursors.clone());
            self.mailbox.wake.notify_one();
        }
        round
    }
}

impl Drop for Reader {
    fn drop(&mut self) { self.mailbox.stop.store(true, std::sync::atomic::Ordering::Relaxed); self.mailbox.wake.notify_one(); }
}

impl Replica {
    /// 🔭️ From now on `refresh` reads the store on a thread of its own and folds what that thread found, so a slow store never stalls the loop.
    pub fn read_in_background(&mut self) { self.reader = Some(Reader::start(self.settings.store.clone())); }
}

impl Replica {
    /// 🚪️ Opens a replica: clears the staging directory, folds the journal of every origin into the manifest (the cursors end behind the folded events), takes the clock from the own head and adopts every path whose file already equals its manifest entry.
    pub fn open(settings: Settings) -> Result<Self, Error> {
        let tmp = settings.worktree.join(".cache").join("f").join("tmp");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp)?;
        let text = fs::read_to_string(settings.worktree.join(".gitignore")).unwrap_or_default();
        let (now, started_ms) = (settings.now.clone(), (settings.now)());
        let mut replica = Self { files: BTreeMap::new(), manifest: HashMap::new(), cursors: BTreeMap::new(), clock: Clock { ms: 0, counter: 0 }, memos: BTreeMap::new(), ignore: Ignore::compile(&text, false), churn: ChurnGate::new(move || now()), home: false, dropped: HashMap::new(), queue: BTreeSet::new(), bases: HashMap::new(), gate: gate::Gate::default(), generation: 0, paused: false, capped: Vec::new(), latency: semio_framework_replica_tiers::Latency::new(), sampling: true, started_ms, durability: durable::Durability::new(settings.worktree.join(".cache").join("f")), torn: durable::TornLedger::default(), faults: faults::Faults::default(), reader: None, settings };
        let restored = persist::load_state(&replica.settings.worktree).map_err(|text| Error::Io(io::Error::other(text)))?;
        let loaded = restored.is_some();
        if let Some(state) = restored { (replica.files, replica.manifest, replica.cursors, replica.clock, replica.memos, replica.generation) = (state.files, state.manifest, state.cursors, state.clock, state.memos, state.generation); }
        replica.refresh()?;
        if let Some(head) = semio_framework_replica_journal::read::read_head(&replica.settings.store, &replica.settings.origin)? {
            replica.clock = hlc::merge(replica.clock, &head.hlc, wall(&replica.settings).saturating_add(policy("futureMilliseconds")))?;
        }
        if !loaded { replica.adopt(); }
        replica.requeue();
        Ok(replica)
    }

    /// 📥️ Reads every new event of every origin behind its cursor into the manifest and returns how many events won; with a background reader (`read_in_background`) it folds what the reader found since the last call and asks it for the next round, so the call never waits for the store.
    pub fn refresh(&mut self) -> Result<usize, Error> {
        let mut won = 0;
        let batch = match &mut self.reader {
            None => Some(read_all(&self.settings.store, self.cursors.clone())?),
            Some(reader) => reader.take(&self.cursors).transpose()?,
        };
        for (origin, used, read) in batch.into_iter().flatten() {
            if self.gate.full(&self.settings, &origin) || self.cursors.get(&origin).copied() != used { continue; }
            let spans = match read { Ok(spans) => spans, Err(JournalError::Cancelled) => return Err(Error::Journal(JournalError::Cancelled)), Err(error) => { self.read_failed(&origin, &error); continue; } };
            self.faults.resolve_reads(&origin);
            let cap = spans.events.len() >= policy("readEvents") as usize;
            self.capped.retain(|held| *held != origin);
            if cap { self.capped.push(origin.clone()); }
            self.fold(&origin, spans.events)?;
            won += 1;
            self.cursors.insert(origin, spans.cursor);
        }
        if self.manifest.contains_key(".gitignore") { self.reload_ignore(); }
        Ok(won)
    }

    /// 🚧️ One origin could not be read: the fault is published and the other origins and the queue go on. A line that is of a newer event version is never skipped (the origin waits for newer code); a line that stays corrupt for `quarantineCorruptAfterMilliseconds` and `quarantineCorruptAfterTurns` turns is set aside byte for byte and the read continues behind it.
    fn read_failed(&mut self, origin: &str, error: &JournalError) {
        let now = wall(&self.settings);
        let (kind, segment, byte, newer) = match error { JournalError::Corrupt { segment, byte, newer, .. } => (if *newer { "newer-code" } else { "read-failed" }, Some(segment.clone()), Some(*byte), *newer), _ => ("read-failed", None, None, false) };
        let fault = faults::Fault { kind, origin: origin.to_owned(), path: None, segment: segment.clone(), byte, event: None, reason: error.message(semio_framework_replica_journal::Language::En), since_ms: now, last_ms: now, count: 0 };
        let (since, count) = { let noted = self.faults.note(fault, now); (noted.since_ms, noted.count) };
        let (Some(segment), Some(byte), false) = (segment, byte, newer) else { return };
        if now.saturating_sub(since) < policy("quarantineCorruptAfterMilliseconds") || count < policy("quarantineCorruptAfterTurns") { return; }
        if let Err(reason) = self.quarantine_line(origin, &segment, byte) {
            let fault = faults::Fault { kind: "read-failed", origin: origin.to_owned(), path: None, segment: Some(segment), byte: Some(byte), event: None, reason: format!("quarantine failed: {reason}"), since_ms: now, last_ms: now, count: 0 };
            self.faults.note(fault, now);
        }
    }

    /// 🧺️ Folds the good events in front of the bad line, keeps the line byte for byte in `.cache/f/quarantine/<origin>.corrupt.jsonl` and moves the cursor behind it.
    fn quarantine_line(&mut self, origin: &str, segment_name: &str, byte: u64) -> Result<(), String> {
        let segment: u64 = segment_name.trim_end_matches(".jsonl").parse().map_err(|_| format!("segment name {segment_name}"))?;
        let file = semio_framework_replica_journal::store::store_paths(&self.settings.store).origins.join(origin).join("segments").join(segment_name);
        let data = fs::read(&file).map_err(|error| error.to_string())?;
        let start = byte as usize;
        let end = data.get(start..).and_then(|tail| tail.iter().position(|each| *each == b'\n')).map(|at| start + at).ok_or("no complete line")?;
        let cursor = self.cursors.get(origin).copied();
        if cursor.is_none_or(|held| (held.segment, held.bytes) < (segment, byte)) {
            let clip = semio_framework_replica_journal::event::Head { segment, bytes: byte, events: 0, hlc: String::new() };
            let good = semio_framework_replica_journal::read::read_event_spans(&self.settings.store, origin, cursor, None, Some(clip), None, &never).map_err(|error| error.message(semio_framework_replica_journal::Language::En))?;
            self.fold(origin, good.events).map_err(|error| format!("{error:?}"))?;
        }
        let directory = self.settings.worktree.join(".cache").join("f").join("quarantine");
        fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        let record = json!({"origin": origin, "segment": segment_name, "byte": byte, "bytes": end - start, "sha256": semio_framework_hash::sha256_hex(&data[start..end]), "line": String::from_utf8_lossy(&data[start..end]), "atMs": wall(&self.settings)});
        { use std::io::Write; let mut handle = fs::OpenOptions::new().append(true).create(true).open(directory.join(format!("{origin}.corrupt.jsonl"))).map_err(|error| error.to_string())?; writeln!(handle, "{record}").map_err(|error| error.to_string())?; handle.sync_all().map_err(|error| error.to_string())?; }
        self.cursors.insert(origin.to_owned(), semio_framework_replica_journal::event::Cursor { segment, bytes: end as u64 + 1 });
        let now = wall(&self.settings);
        self.faults.note(faults::Fault { kind: "event-quarantined", origin: origin.to_owned(), path: None, segment: Some(segment_name.to_owned()), byte: Some(byte), event: None, reason: "unreadable line".into(), since_ms: now, last_ms: now, count: 0 }, now);
        Ok(())
    }

    pub(crate) fn fold(&mut self, origin: &str, events: Vec<Event>) -> Result<usize, Error> {
        let events = if origin == self.settings.origin { events } else { self.gate.quarantine_incoming(&self.settings, origin, events)? };
        let limit = wall(&self.settings).saturating_add(policy("futureMilliseconds"));
        let events: Vec<Event> = events.into_iter().filter(|event| hlc::merge(self.clock, &event.hlc, limit).map(|clock| self.clock = clock).is_ok()).collect();
        let won = semio_framework_replica_journal::fold::fold_events(&mut self.manifest, &events);
        for index in &won {
            let path = &events[*index].path;
            match &events[*index].base { Some(base) => { self.bases.insert(path.clone(), base.clone()); } None => { self.bases.remove(path); } }
            if self.manifest.get(path).is_some_and(|entry| self.files.get(path).is_none_or(|known| known.entry.hlc != entry.hlc)) { self.queue.insert(path.clone()); }
        }
        Ok(won.len())
    }

    pub(crate) fn requeue(&mut self) {
        let (mut matched, mut queue) = (0usize, BTreeSet::new());
        for (path, known) in &self.files {
            if let Some(entry) = self.manifest.get(path) {
                matched += 1;
                if known.entry.hlc != entry.hlc { queue.insert(path.clone()); }
            }
        }
        if matched < self.manifest.len() { queue.extend(self.manifest.keys().filter(|path| !self.files.contains_key(*path)).cloned()); }
        self.queue = queue;
    }

    pub(crate) fn reload_ignore(&mut self) {
        let text = fs::read_to_string(self.settings.worktree.join(".gitignore")).unwrap_or_default();
        self.ignore = Ignore::compile(&text, false);
    }

    fn adopt(&mut self) {
        let wall = wall(&self.settings) as f64;
        for (path, entry) in self.manifest.clone() {
            let target = absolute(&self.settings.worktree, &path);
            let meta = fs::symlink_metadata(&target).ok();
            let same = match (&entry.operation, &meta) {
                (Operation::Delete, None) => true,
                (Operation::Put { sha256, bytes, .. }, Some(meta)) if meta.is_file() && meta.len() == *bytes => hash_file(&target).is_ok_and(|hashed| hashed.stable && hashed.sha256 == *sha256),
                (Operation::Link { target: link }, Some(meta)) if meta.file_type().is_symlink() => fs::read_link(&target).is_ok_and(|read| read.to_string_lossy() == *link),
                _ => false,
            };
            let own = hlc::parse_hlc(&entry.hlc).is_ok_and(|parsed| parsed.origin == self.settings.origin);
            if same { self.files.insert(path, Known { mtime_ms: meta.as_ref().map_or(0.0, mtime_of), seen_ms: Some(wall), entry }); }
            else if own { self.files.insert(path, Known { mtime_ms: 0.0, seen_ms: None, entry }); }
        }
    }

    fn mint(&mut self) -> Result<String, Error> {
        let wall = wall(&self.settings);
        if self.clock.ms > wall + policy("futureMilliseconds") { return Err(Error::ClockAhead((self.clock.ms - wall).div_ceil(1000))); }
        self.clock = hlc::tick(self.clock, wall)?;
        Ok(hlc::format_hlc(self.clock, &self.settings.origin)?)
    }

    /// 🪪️ Refuses to run as an origin whose `home.json` records the key of another machine.
    pub fn check_home(&self) -> Result<(), Error> {
        let (Some(key), Ok(text)) = (&self.settings.key, fs::read_to_string(store_paths(&self.settings.store).origins.join(&self.settings.origin).join("home.json"))) else { return Ok(()) };
        match serde_json::from_str::<Value>(&text).ok().and_then(|home| home["key"].as_str().map(str::to_owned)) { Some(held) if held != *key => Err(Error::OriginTaken(self.settings.origin.clone())), _ => Ok(()) }
    }

    fn ensure_home(&mut self) -> Result<(), Error> {
        if self.home { return Ok(()); }
        self.check_home()?;
        let directory = store_paths(&self.settings.store).origins.join(&self.settings.origin);
        ensure_directory(&self.settings.store, &directory)?;
        let file = directory.join("home.json");
        let key = self.settings.key.clone().unwrap_or_else(|| format!("{:032x}", u128::from(std::process::id()) << 64 | u128::from(wall(&self.settings))));
        let record = json!({"version": 1, "group": self.settings.group, "key": key}).to_string();
        let opened = self.settings.mutate("home", || Ok(fs::OpenOptions::new().write(true).create_new(true).open(&file)))?;
        match opened {
            Ok(mut handle) => { use io::Write; handle.write_all(record.as_bytes())?; handle.sync_all()?; }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.into()),
        }
        self.home = true;
        Ok(())
    }

    /// 📤️ Publishes the given paths: a changed file or link becomes a put or link event, a vanished one a delete event; an unchanged one is skipped, a file whose bytes did not change but whose stamp did is only touched.
    pub fn publish_paths(&mut self, paths: &[String]) -> Result<Report, Error> {
        self.reload_ignore();
        let mut report = Report { scanned: paths.len() as u64, ..Report::default() };
        self.paused = false;
        let (mut events, mut updates, mut deletions): (Vec<Event>, Vec<(String, Known)>, Vec<String>) = (vec![], vec![], vec![]);
        let wall_ms = wall(&self.settings) as f64;
        let mut ordered: Vec<&String> = paths.iter().collect();
        ordered.sort();
        ordered.dedup();
        ordered.retain(|path| !semio_framework_replica_git::index_realm(path));
        let mut metas: Vec<Option<fs::Metadata>> = Vec::with_capacity(ordered.len());
        for path in &ordered {
            metas.push(match fs::symlink_metadata(absolute(&self.settings.worktree, path)) { Ok(meta) => Some(meta), Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => None, Err(error) => return Err(error.into()) });
        }
        let admitted: Vec<bool> = { let rules = self.rules(); ordered.iter().zip(&metas).map(|(path, meta)| meta.as_ref().is_some_and(|meta| !meta.is_dir() && !self.unchanged(path, meta)) && shared(path, false, &rules)).collect() };
        for (index, path) in ordered.into_iter().enumerate() {
            let target = absolute(&self.settings.worktree, path);
            let meta = metas[index].take();
            let current = self.files.get(path).cloned();
            let Some(meta) = meta else {
                if current.as_ref().is_some_and(|known| !matches!(known.entry.operation, Operation::Delete)) && !self.manifest_queued(path) { deletions.push(path.clone()); }
                continue;
            };
            if meta.is_dir() || !admitted[index] || self.manifest_queued(path) { continue; }
            let (mtime_ms, link) = (mtime_of(&meta), meta.file_type().is_symlink());
            let executable = !self.settings.modeless && !link && executable_of(&meta);
            if link {
                let Ok(read) = fs::read_link(&target) else { continue };
                let text = read.to_string_lossy().into_owned();
                if link_refusal(path, &text).is_some() { continue; }
                if matches!(&current, Some(known) if matches!(&known.entry.operation, Operation::Link { target } if *target == text)) { continue; }
                let hlc = self.mint()?;
                let base = current.as_ref().and_then(|known| match &known.entry.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None });
                events.push(Event { hlc: hlc.clone(), path: path.clone(), operation: Operation::Link { target: text.clone() }, base, kind: None });
                updates.push((path.clone(), Known { entry: Entry { hlc, operation: Operation::Link { target: text } }, mtime_ms, seen_ms: Some(wall_ms) }));
                continue;
            }
            if !meta.is_file() { continue; }
            if let Some(known) = &current {
                if let Operation::Put { bytes, executable: recorded, .. } = &known.entry.operation {
                    if *bytes == meta.len() && known.mtime_ms == mtime_ms && !known.racy() && (self.settings.modeless || *recorded == executable) { continue; }
                }
            }
            let stamp = format!("{mtime_ms}:{}:", meta.len());
            if self.churn.admit(path, &stamp, meta.len()) == Admit::Hold { report.retry.push(path.clone()); continue; }
            let recorded = match current.as_ref().map(|known| &known.entry.operation) { Some(Operation::Put { sha256, bytes, executable }) => Some((sha256.clone(), *bytes, *executable)), _ => None };
            let modeless = self.settings.modeless;
            let decide = |sha: &str| if modeless { recorded.as_ref().is_some_and(|row| row.2) } else { executable || recorded.as_ref().is_some_and(|row| row.2 && row.0 != sha) };
            let (sha256, bytes, exec, touch) = if let Some((known_sha, known_bytes, _)) = recorded.as_ref().filter(|row| row.1 == meta.len()) {
                let hashed = hash_file(&target)?;
                if !hashed.stable { report.retry.push(path.clone()); continue; }
                if hashed.sha256 != *known_sha && durable::verdict(Some((known_sha, *known_bytes)), &hashed.sha256, hashed.bytes, durable::zero_file(&target)?) == durable::Verdict::Restore {
                    if follow::restore_torn(self, path, known_sha, *known_bytes, recorded.as_ref().is_some_and(|row| row.2))? { report.restored += 1; } else { report.retry.push(path.clone()); }
                    continue;
                }
                let exec = decide(&hashed.sha256);
                if hashed.sha256 == *known_sha && recorded.as_ref().is_some_and(|row| row.2 == exec) { (hashed.sha256, *known_bytes, exec, true) }
                else {
                    let stored = self.settings.mutate("blob", || Ok(store_blob(&self.settings.store, &self.settings.origin, &target, StoreOptions { known: Some((hashed.sha256.clone(), hashed.bytes)), ..StoreOptions::plain(&never) })?))?;
                    if !stored.stable { report.retry.push(path.clone()); continue; }
                    (hashed.sha256, hashed.bytes, exec, false)
                }
            } else {
                let stored = self.settings.mutate("blob", || Ok(store_blob(&self.settings.store, &self.settings.origin, &target, StoreOptions::plain(&never))?))?;
                if !stored.stable { report.retry.push(path.clone()); continue; }
                let exec = decide(&stored.sha256);
                (stored.sha256, stored.bytes, exec, false)
            };
            if touch {
                if let Some(known) = current { updates.push((path.clone(), Known { mtime_ms, seen_ms: Some(wall_ms), ..known })); report.touched += 1; }
                continue;
            }
            if exec && !executable && !self.settings.modeless { restore_executable(&target); }
            let hlc = self.mint()?;
            let base = recorded.map(|row| row.0);
            if self.sampling { self.latency.publish(wall_ms - mtime_ms); }
            events.push(Event { hlc: hlc.clone(), path: path.clone(), operation: Operation::Put { sha256: sha256.clone(), bytes, executable: exec }, base, kind: Some(Kind::File { executable: None }) });
            updates.push((path.clone(), Known { entry: Entry { hlc, operation: Operation::Put { sha256, bytes, executable: exec } }, mtime_ms, seen_ms: Some(wall_ms) }));
            report.bytes += bytes;
        }
        if !events.is_empty() {
            self.ensure_home()?;
            self.settings.mutate("append", || Ok(append_events(&self.settings.store, &self.settings.origin, &events, &mut |_| {}, &never).map(|_| ())?))?;
            report.published += events.len() as u64;
        }
        for event in &events { self.manifest.insert(event.path.clone(), event.entry()); }
        for (path, known) in updates { self.files.insert(path, known); }
        deletions.sort();
        { let rules = self.rules(); deletions.retain(|path| rules.may_retire(path)); }
        let mut gate = std::mem::take(&mut self.gate);
        let admitted = { let files = &self.files; gate.admit_own(&self.settings, &mut deletions, &|prefix| gate::tracked_below(files, prefix), &|| files.values().filter(|known| !matches!(known.entry.operation, Operation::Delete)).count() as u64) };
        self.paused = admitted.paused;
        self.gate = gate;
        if !deletions.is_empty() { self.ensure_home()?; self.gate.record_batch(&self.settings, &deletions, &self.files, &admitted.audit)?; }
        let mut removed = Vec::new();
        for path in deletions {
            let current = self.files.get(&path).expect("known").clone();
            let hlc = self.mint()?;
            let (base, kind) = match &current.entry.operation {
                Operation::Put { sha256, executable, .. } => (Some(sha256.clone()), Some(Kind::File { executable: Some(*executable) })),
                Operation::Link { target } => (None, Some(Kind::Link { target: target.clone() })),
                Operation::Delete => (None, None),
            };
            removed.push(Event { hlc, path, operation: Operation::Delete, base, kind });
        }
        if !removed.is_empty() {
            self.ensure_home()?;
            self.settings.mutate("append", || Ok(append_events(&self.settings.store, &self.settings.origin, &removed, &mut |_| {}, &never).map(|_| ())?))?;
            report.deleted += removed.len() as u64;
        }
        for event in &removed {
            self.manifest.insert(event.path.clone(), event.entry());
            self.files.insert(event.path.clone(), Known { entry: event.entry(), mtime_ms: 0.0, seen_ms: None });
            follow::prune(&self.settings.worktree, &event.path);
        }
        Ok(report)
    }

    /// 🔭️ Publishes the whole shared tree: every file and link of the worktree and every path this replica holds as live.
    pub fn publish_all(&mut self) -> Result<Report, Error> {
        let paths = self.walk_paths(&|| false);
        self.publish_paths(&paths)
    }

    /// 🟰️ Whether a regular file still looks like the entry this replica recorded for it: same size, same modification time, not racy and the same executable bit; such a file is skipped before any rule is asked about its path.
    fn unchanged(&self, path: &str, meta: &fs::Metadata) -> bool {
        if !meta.is_file() { return false; }
        let Some(Known { entry: Entry { operation: Operation::Put { bytes, executable: recorded, .. }, .. }, mtime_ms, .. }) = self.files.get(path) else { return false };
        let known = &self.files[path];
        let executable = !self.settings.modeless && executable_of(meta);
        *bytes == meta.len() && *mtime_ms == mtime_of(meta) && !known.racy() && (self.settings.modeless || *recorded == executable)
    }

    fn manifest_queued(&self, path: &str) -> bool {
        self.manifest.get(path).is_some_and(|entry| self.files.get(path).is_none_or(|known| known.entry.hlc != entry.hlc))
    }

    /// 🧾️ The shared tree of the worktree: every regular file outside `.cache` and `.git` with its text, links as `->target`.
    pub fn shared_tree(&self) -> BTreeMap<String, String> {
        fn walk(root: &Path, directory: &Path, out: &mut BTreeMap<String, String>) {
            let Ok(list) = fs::read_dir(directory) else { return };
            for item in list.flatten() {
                let path = item.path();
                let Ok(relative) = path.strip_prefix(root) else { continue };
                let name = relative.to_string_lossy().replace('\\', "/");
                if name == ".cache" || name == ".git" { continue; }
                let Ok(meta) = fs::symlink_metadata(&path) else { continue };
                if meta.file_type().is_symlink() { out.insert(name, format!("->{}", fs::read_link(&path).map(|read| read.to_string_lossy().into_owned()).unwrap_or_default())); }
                else if meta.is_dir() { walk(root, &path, out); }
                else { out.insert(name, fs::read_to_string(&path).unwrap_or_default()); }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.settings.worktree, &self.settings.worktree, &mut out);
        out
    }
}

/// 🧰️ Paths the structural refusal never lets through, re-exported for the scenario runner.
pub fn refused(path: &str) -> bool { refuse_path(path).is_some() }

/// 🧮️ The distinct origins that appear in the manifest entries' hlcs.
pub fn origins_of(manifest: &HashMap<String, Entry>) -> HashSet<String> { manifest.values().filter_map(|entry| hlc::parse_hlc(&entry.hlc).ok().map(|parsed| parsed.origin)).collect() }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
