//! 👀️ Folder watch: the operating system tells when a watched folder changed, a fingerprint compares where it cannot.
//!
//! @see https://developer.apple.com/documentation/coreservices/file_system_events
//! @see https://man7.org/linux/man-pages/man7/inotify.7.html
//! @see https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-readdirectorychangesw

use serde_json::Value;
use std::any::Any;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, LazyLock, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

pub static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("folder watch schema"));

pub fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }

/// 📜️ The one watch-and-replication policy that the replica's native watch, nx and vite also derive their ignore lists from.
/// @see ../👁️watch-policy/🧬️schema/🔣️.json
static WATCH_POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../👁️watch-policy/🧬️schema/🔣️.json")).expect("watch policy"));

/// 🚫️ The direct children of `root` that `consumer` never watches, in policy order: every single-component name and rooted path of a class that lists the consumer, matched without U+FE0F like the TypeScript `unwatchedSegmentsV1`, as the entries that exist on disk. A backend that can exclude paths (FSEvents) passes them to the operating system so it never queues their events for this client.
/// @see https://developer.apple.com/documentation/coreservices/1443980-fseventstreamsetexclusionpaths
pub fn unwatched(root: &Path, consumer: &str) -> Vec<PathBuf> {
    let plain = |text: &str| text.replace('\u{fe0f}', "");
    let listed = |class: &Value, key: &str| -> Vec<String> { class[key].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|text| !text.contains('/')).map(plain).collect() };
    let names: Vec<String> = WATCH_POLICY["definitions"]["Policy"]["const"]["classes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|class| class["unwatched"].as_array().is_some_and(|users| users.iter().any(|user| user.as_str() == Some(consumer))))
        .flat_map(|class| [listed(class, "names"), listed(class, "rooted")].concat())
        .collect();
    let Ok(entries) = std::fs::read_dir(root) else { return Vec::new() };
    let mut found: Vec<(usize, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = plain(&entry.file_name().to_string_lossy());
            names.iter().position(|item| *item == name).map(|rank| (rank, entry.path()))
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, path)| path).collect()
}

fn limit(key: &str) -> u64 { policy()[key].as_u64().expect("folder watch limit") }

#[cfg(target_os = "macos")]
#[path = "🍎️fsevents/🦀️.rs"]
mod native;
#[cfg(target_os = "linux")]
#[path = "🐧️inotify/🦀️.rs"]
mod native;
#[cfg(windows)]
#[path = "🪟️windows/🦀️.rs"]
mod native;
#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
mod native {
    use super::{Sink, Subject};
    pub(crate) fn start(_: &Subject, _: &Sink) -> Option<Box<dyn std::any::Any + Send>> { None }
}

#[path = "🔏️fingerprint/🦀️.rs"]
mod fingerprint;
#[path = "🌐️remote/🦀️.rs"]
mod remote;
#[path = "📜️history/🦀️.rs"]
mod history;

pub use history::{cursor, journal, replay, Change, Cursor, Replay};

pub use remote::is_remote;

/// 📂️ A folder to watch and how many folder levels below it matter: files at a deeper level are not reported.
#[derive(Clone, Debug)]
pub struct Subject {
    pub path: PathBuf,
    pub depth: usize,
}

/// 🎯️ Whether a changed path is of interest; a folder is of interest when a file below it is.
pub type Accept = Arc<dyn Fn(&Path) -> bool + Send + Sync>;

/// 🧭️ What reports a subject's changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend { Native, Fingerprint }

/// ⚙️ How to watch: `Auto` asks the operating system and falls back to the fingerprint, `Fingerprint` always compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Auto, Fingerprint }

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub mode: Mode,
    pub debounce: Duration,
    pub interval: Duration,
}

impl Default for Options {
    fn default() -> Self {
        Self { mode: Mode::Auto, debounce: Duration::from_millis(limit("debounceMilliseconds")), interval: Duration::from_millis(limit("fingerprintIntervalMilliseconds")) }
    }
}

#[derive(Default)]
struct State { pending: bool, stopped: bool }

pub(crate) struct Signal { state: Mutex<State>, wake: Condvar }

impl Signal {
    fn new() -> Arc<Self> { Arc::new(Self { state: Mutex::default(), wake: Condvar::new() }) }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> { self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner) }

    pub(crate) fn raise(&self) { self.lock().pending = true; self.wake.notify_all(); }

    pub(crate) fn stop(&self) { self.lock().stopped = true; self.wake.notify_all(); }

    fn pending(&self) -> bool {
        let mut state = self.lock();
        while !state.pending && !state.stopped { state = self.wake.wait(state).unwrap_or_else(std::sync::PoisonError::into_inner); }
        !state.stopped
    }

    fn take(&self) { self.lock().pending = false; }

    /// 💤️ Sleeps for `span` unless stopped earlier; true when stopped.
    pub(crate) fn sleep(&self, span: Duration) -> bool {
        let deadline = std::time::Instant::now() + span;
        let mut state = self.lock();
        while !state.stopped {
            let Some(left) = deadline.checked_duration_since(std::time::Instant::now()).filter(|left| !left.is_zero()) else { break };
            state = self.wake.wait_timeout(state, left).unwrap_or_else(std::sync::PoisonError::into_inner).0;
        }
        state.stopped
    }
}

/// 🚰️ Where a backend reports: paths are filtered by the subscriber's interest and coalesced into one notification.
#[derive(Clone)]
pub(crate) struct Sink { accept: Accept, signal: Arc<Signal>, scope: Option<(PathBuf, usize)>, tap: Option<Tap>, skip: Option<Skip> }

/// 🎙️ Receives every raw event `(path, is folder, appeared, removed)` of a recording watch.
pub(crate) type Tap = Arc<dyn Fn(&Path, bool, bool, bool) + Send + Sync>;
/// 🚫️ Whether a folder is left out of a recording watch.
pub(crate) type Skip = Arc<dyn Fn(&Path) -> bool + Send + Sync>;

impl Sink {
    pub(crate) fn scoped(&self, subject: &Subject) -> Self { Self { scope: Some((subject.path.clone(), subject.depth)), ..self.clone() } }

    pub(crate) fn path(&self, path: &Path) {
        let room = match &self.scope {
            Some((root, depth)) => {
                let Ok(relative) = path.strip_prefix(root) else { return };
                let levels = relative.components().count();
                if levels > depth + 1 { return; }
                depth.checked_sub(levels)
            }
            None => Some(limit("maximumScanDepth") as usize),
        };
        if (self.accept)(path) || room.is_some_and(|room| path.is_dir() && contains(path, &*self.accept, room)) { self.signal.raise(); }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn recording(tap: Tap, skip: Skip) -> Self { Self { accept: Arc::new(|_| false), signal: Signal::new(), scope: None, tap: Some(tap), skip: Some(skip) } }

    #[cfg(target_os = "linux")]
    pub(crate) fn event(&self, path: &Path, folder: bool, appeared: bool, removed: bool) {
        match &self.tap { Some(tap) => tap(path, folder, appeared, removed), None => self.path(path) }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn skip_fn(&self) -> Option<Skip> { self.skip.clone() }

    #[cfg(target_os = "linux")]
    pub(crate) fn recorded(&self) -> bool { self.tap.is_some() }

    pub(crate) fn everything(&self) { self.signal.raise(); }

    pub(crate) fn accepts(&self, path: &Path) -> bool { (self.accept)(path) }
}

pub(crate) fn contains(folder: &Path, accept: &dyn Fn(&Path) -> bool, depth: usize) -> bool {
    std::fs::read_dir(folder).into_iter().flatten().filter_map(Result::ok).any(|entry| {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) { depth > 0 && contains(&path, accept, depth - 1) } else { accept(&path) }
    })
}

/// 👀️ A running subscription; dropping it stops every backend and the notifier.
pub struct Watch {
    signal: Arc<Signal>,
    backends: Vec<Backend>,
    guards: Vec<Box<dyn Any + Send>>,
    pump: Option<JoinHandle<()>>,
}

impl Watch {
    /// 🔔️ Calls `notify` once after a quiet period whenever something `accept` likes changed below a subject.
    pub fn start(subjects: Vec<Subject>, accept: Accept, notify: impl Fn() + Send + 'static) -> Self { Self::with(subjects, accept, Options::default(), notify) }

    pub fn with(subjects: Vec<Subject>, accept: Accept, options: Options, notify: impl Fn() + Send + 'static) -> Self {
        let signal = Signal::new();
        let sink = Sink { accept, signal: Arc::clone(&signal), scope: None, tap: None, skip: None };
        let (mut backends, mut guards) = (Vec::new(), Vec::<Box<dyn Any + Send>>::new());
        for subject in subjects {
            let native = (options.mode == Mode::Auto && !is_remote(&subject.path)).then(|| {
                let canonical = Subject { path: std::fs::canonicalize(&subject.path).unwrap_or_else(|_| subject.path.clone()), depth: subject.depth };
                native::start(&canonical, &sink.scoped(&canonical))
            }).flatten();
            let (backend, guard) = match native {
                Some(guard) => (Backend::Native, guard),
                None => (Backend::Fingerprint, Box::new(fingerprint::start(subject, sink.clone(), options.interval)) as Box<dyn Any + Send>),
            };
            backends.push(backend);
            guards.push(guard);
        }
        let waiting = Arc::clone(&signal);
        let pump = std::thread::Builder::new().name("folder watch".into()).spawn(move || {
            while waiting.pending() {
                if waiting.sleep(options.debounce) { break; }
                waiting.take();
                notify();
            }
        }).ok();
        Self { signal, backends, guards, pump }
    }

    /// 🧭️ The backend of each subject, in the order given.
    pub fn backends(&self) -> &[Backend] { &self.backends }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.signal.stop();
        self.guards.clear();
        if let Some(pump) = self.pump.take() { let _ = pump.join(); }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
