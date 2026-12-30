//! 🪢️ What the shared worktree holds back: stalled change sets and held publish rounds, read from the replica's two records on a thread of its own. It reads and shows; releasing is a command a person runs.
//!
//! @see ../../../🧬️schema/🪢️replica-holds/🔣️.json

use dashboard_terminal_work::{plain, wrap};
use semio_framework_filesystem_folder_watch::{Subject, Watch};
use serde::Deserialize;
use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::LazyLock;
use std::time::Duration;

const FOLDER: [&str; 2] = [".cache", "f"];
const SETS: &str = "sets-stalled.json";
const ROUNDS: &str = "rounds-held.json";

/// 📐️ The record shapes, texts and limits.
pub static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🧬️schema/🪢️replica-holds/🔣️.json")).expect("replica holds schema"));

/// 📄️ One record file as found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Record {
    #[default]
    Absent,
    Text(String),
    Unreadable,
}

/// 🗂️ Both records.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Records { pub sets: Record, pub rounds: Record }

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StalledSets { version: u64, sets: Vec<Set> }

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Set {
    #[serde(rename = "id")]
    _id: String,
    origin: String,
    size: u64,
    #[serde(rename = "seen")]
    _seen: u64,
    missing_count: u64,
    missing: Vec<String>,
    #[serde(rename = "sinceMs")]
    _since_ms: u64,
    command: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HeldRounds { version: u64, rounds: Vec<Round> }

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Round {
    #[serde(rename = "id")]
    _id: String,
    #[serde(rename = "sinceMs")]
    _since_ms: u64,
    path_count: u64,
    paths: Vec<String>,
    origin: String,
    command: String,
}

fn say(key: &str, language: &str, values: &[(&str, &str)]) -> String {
    let template = SCHEMA["x-messages"][key][language].as_str().unwrap_or(key);
    values.iter().fold(template.to_owned(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}

fn named(paths: &[String], total: u64) -> String {
    let shown = SCHEMA["x-policy"]["namedPaths"].as_u64().unwrap_or_default() as usize;
    let mut text = paths.iter().take(shown).map(|path| plain(path)).collect::<Vec<_>>().join(", ");
    if total > paths.len().min(shown) as u64 { text.push_str(", …"); }
    text
}

fn entries<T: for<'a> Deserialize<'a>>(record: &Record, parsed: impl Fn(T) -> Option<Vec<(String, String)>>) -> Option<Vec<(String, String)>> {
    match record {
        Record::Absent => Some(Vec::new()),
        Record::Text(text) => serde_json::from_str(text).ok().and_then(parsed),
        Record::Unreadable => None,
    }
}

/// 📜️ The rows that say what is held back and how to release it, folded to `width`; none when nothing is held.
pub fn rows(records: &Records, language: &str, width: u16) -> Vec<String> {
    let sets = entries(&records.sets, |record: StalledSets| (record.version == 1).then(|| record.sets.iter().map(|set| {
        let text = say("set", language, &[("origin", &plain(&set.origin)), ("missing", &set.missing_count.to_string()), ("size", &set.size.to_string()), ("paths", &named(&set.missing, set.missing_count))]);
        (text, say("release", language, &[("command", &plain(&set.command))]))
    }).collect()));
    let rounds = entries(&records.rounds, |record: HeldRounds| (record.version == 1).then(|| record.rounds.iter().map(|round| {
        let text = say("round", language, &[("count", &round.path_count.to_string()), ("origin", &plain(&round.origin)), ("paths", &named(&round.paths, round.path_count))]);
        (text, say("release", language, &[("command", &plain(&round.command))]))
    }).collect()));
    let mut lines = Vec::new();
    for (file, found) in [(SETS, sets), (ROUNDS, rounds)] {
        match found {
            Some(found) => for (text, release) in found {
                lines.extend(wrap(&text, width));
                lines.extend(wrap(&release, width));
            },
            None => lines.extend(wrap(&say("unreadable", language, &[("file", file)]), width)),
        }
    }
    lines
}

fn record(path: &Path) -> Record {
    let limit = SCHEMA["x-policy"]["recordBytes"].as_u64().unwrap_or_default();
    let mut text = String::new();
    match std::fs::File::open(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Record::Absent,
        Ok(file) if file.take(limit + 1).read_to_string(&mut text).is_ok() && text.len() as u64 <= limit => Record::Text(text),
        _ => Record::Unreadable,
    }
}

enum Signal { Changed, Stop }

/// 🔭️ A running subscription to both records; dropping it ends the thread.
pub struct Reader { signals: Sender<Signal>, updates: Receiver<Records> }

impl Reader {
    /// 🚀️ Starts reading below `root`; `wake` is called after every change.
    pub fn start(root: &Path, wake: impl Fn() + Send + 'static) -> std::io::Result<Self> {
        let (signals, received) = mpsc::channel();
        let (published, updates) = mpsc::channel();
        let folder = root.join(FOLDER[0]).join(FOLDER[1]);
        let changes = signals.clone();
        std::thread::Builder::new().name("dashboard holds".into()).spawn(move || run(folder, received, changes, published, wake))?;
        Ok(Self { signals, updates })
    }

    pub fn poll(&self) -> Option<Records> { self.updates.try_recv().ok() }
}

impl Drop for Reader {
    fn drop(&mut self) { let _ = self.signals.send(Signal::Stop); }
}

fn run(folder: PathBuf, signals: Receiver<Signal>, changes: Sender<Signal>, published: Sender<Records>, wake: impl Fn()) {
    let _watch = folder.is_dir().then(|| Watch::start(vec![Subject { path: folder.clone(), depth: 1 }], std::sync::Arc::new(|path: &Path| path.file_name().is_some_and(|name| name == SETS || name == ROUNDS)), move || { let _ = changes.send(Signal::Changed); }));
    let pause = Duration::from_millis(SCHEMA["x-policy"]["refreshMilliseconds"].as_u64().unwrap_or_default());
    let mut known = Records::default();
    loop {
        let found = Records { sets: record(&folder.join(SETS)), rounds: record(&folder.join(ROUNDS)) };
        if found != known {
            known = found.clone();
            if published.send(found).is_err() { return; }
            wake();
        }
        match signals.recv_timeout(pause) {
            Ok(Signal::Changed) | Err(RecvTimeoutError::Timeout) => {}
            Ok(Signal::Stop) | Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
