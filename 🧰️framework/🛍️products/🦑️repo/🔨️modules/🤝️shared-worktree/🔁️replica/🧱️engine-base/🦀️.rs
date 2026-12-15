//! 🧱️ The base types of a replica engine: the failure, the settings with the kill switch of a test, what a replica knows of a path and the engine policy; the parts the engine and its gate share.
//! @see ../⚙️engine/🧬️schema/🔣️.json

use semio_framework_replica_journal::{event::Entry, Error as JournalError};
use serde_json::Value;
use std::{io, path::PathBuf, rc::Rc, sync::LazyLock};

const SCHEMA: &str = include_str!("../⚙️engine/🧬️schema/🔣️.json");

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
    pub fn point<T>(&self, name: &str, run: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> {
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
    pub fn mutate<T>(&self, name: &str, run: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> { match &self.kill { Some(kill) => kill.point(name, run), None => run() } }
}

/// 🧾️ What a replica knows of one path it applied or published; `unverified` marks a row adopted by a snapshot, a seed, a jump, a hold or a keep that was not matched against the disk yet: an edit over it publishes no base.
#[derive(Clone, Debug, PartialEq)]
pub struct Known { pub entry: Entry, pub mtime_ms: f64, pub seen_ms: Option<f64>, pub unverified: bool }

impl Known {
    pub fn racy(&self) -> bool { self.seen_ms.is_none_or(|seen| seen - self.mtime_ms < policy("racyMilliseconds") as f64) }
}

/// ⏱️ The wall clock of a replica in milliseconds.
pub fn wall(settings: &Settings) -> u64 { (settings.now)() }

/// 🛣️ The absolute path of a worktree-relative path.
pub fn absolute(root: &std::path::Path, path: &str) -> PathBuf { path.split('/').fold(root.to_owned(), |base, part| base.join(part)) }

/// 🕰️ The modification time of a file in fractional milliseconds since the epoch.
pub fn mtime_of(meta: &std::fs::Metadata) -> f64 {
    meta.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |span| span.as_secs() as f64 * 1000.0 + f64::from(span.subsec_nanos()) / 1e6)
}

/// 🔑️ Whether a file carries an executable bit (never on a platform without modes).
#[cfg(unix)]
pub fn executable_of(meta: &std::fs::Metadata) -> bool { use std::os::unix::fs::PermissionsExt; meta.permissions().mode() & 0o111 != 0 }
#[cfg(not(unix))]
pub fn executable_of(_: &std::fs::Metadata) -> bool { false }
