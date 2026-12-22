//! ⚓️ Crash durability of the Rust replica, twin of `🟦️.ts`: the verdict on a local change of a recorded file, the NUL test, the durability barrier of applies and the ledger of restored torn files; the numbers and texts come from the same schema and catalogue.
//! @see ./🧪️tests/🔣️.json

use semio_framework_replica_journal::faults::finding_text_maximum;
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, io::{self, Read, Write}, path::{Path, PathBuf}, sync::LazyLock};

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const TEXTS: &str = include_str!("📖️texts/🔣️.json");

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("durable schema")["definitions"]["Policy"]["const"].clone());
static MESSAGES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(TEXTS).expect("durable texts")["messages"].clone());

/// 📐️ One number of the durability policy.
pub fn policy(key: &str) -> u64 { POLICY[key].as_u64().unwrap_or_else(|| panic!("durable policy {key}")) }

/// ⚖️ What a local change of a recorded file is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict { Unchanged, Publish, Restore }

impl Verdict {
    /// 🏷️ The name of the verdict in the schema.
    pub fn name(self) -> &'static str { match self { Self::Unchanged => "unchanged", Self::Publish => "publish", Self::Restore => "restore" } }
}

/// ⚖️ Judges the file the publish found against the recorded put `(sha256, bytes)` (`None` for no record, a delete or a link): a recorded non-empty put that now holds only NUL bytes at its recorded size is torn and is restored, never published.
pub fn verdict(recorded: Option<(&str, u64)>, observed_sha256: &str, observed_bytes: u64, zero: bool) -> Verdict {
    let Some((sha256, bytes)) = recorded else { return Verdict::Publish };
    if sha256 == observed_sha256 && bytes == observed_bytes { return Verdict::Unchanged; }
    if bytes > 0 && observed_bytes == bytes && zero { Verdict::Restore } else { Verdict::Publish }
}

/// 🕳️ Whether the file holds at least one byte and nothing but NUL bytes; stops at the first chunk with another byte.
pub fn zero_file(path: &Path) -> io::Result<bool> {
    let mut file = fs::File::open(path)?;
    let mut chunk = vec![0u8; 1 << 20];
    let mut seen = 0u64;
    loop {
        let read = file.read(&mut chunk)?;
        if read == 0 { return Ok(seen > 0); }
        if chunk[..read].iter().any(|byte| *byte != 0) { return Ok(false); }
        seen += read as u64;
    }
}

/// 🧱️ The durability barrier of applies: `note` names the directory of every rename, link or unlink an apply made, `settle` makes them durable before the state that names them is saved (each directory fsynced on POSIX; on Windows the sentinel replaced and flushed, which flushes the NTFS log over every earlier rename and unlink of the volume). [fsync](https://pubs.opengroup.org/onlinepubs/9799919799/functions/fsync.html) [FlushFileBuffers](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers)
pub struct Durability { directory: PathBuf, noted: BTreeSet<PathBuf>, generation: u64 }

fn tolerated(error: &io::Error) -> bool { matches!(error.kind(), io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported | io::ErrorKind::PermissionDenied | io::ErrorKind::IsADirectory) }

fn flush_directory(directory: &Path) -> io::Result<()> {
    let mut current = directory.to_owned();
    loop {
        match fs::File::open(&current).and_then(|file| file.sync_all()) {
            Ok(()) => return Ok(()),
            Err(error) if tolerated(&error) => return Ok(()),
            Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => match current.parent() { Some(parent) => current = parent.to_owned(), None => return Ok(()) },
            Err(error) => return Err(error),
        }
    }
}

impl Durability {
    /// 🧱️ A barrier for the worktree whose local state directory (`.cache/f`) is `directory`.
    pub fn new(directory: PathBuf) -> Self { Self { directory, noted: BTreeSet::new(), generation: 0 } }
    /// 📝️ Notes the directory of one change of an apply.
    pub fn note(&mut self, directory: &Path) { self.noted.insert(directory.to_owned()); }
    /// 🔢️ How many directories wait for the barrier.
    pub fn pending(&self) -> usize { self.noted.len() }
    /// ⚓️ Makes every noted change durable; on an error the notes stay pending.
    pub fn settle(&mut self) -> io::Result<()> {
        if self.noted.is_empty() { return Ok(()); }
        if cfg!(windows) {
            let sentinel = self.directory.join(POLICY["sentinel"].as_str().expect("durable sentinel"));
            let next = sentinel.with_extension("next");
            self.generation += 1;
            { let mut file = fs::File::create(&next)?; file.write_all(self.generation.to_string().as_bytes())?; file.sync_all()?; }
            fs::rename(&next, &sentinel)?;
            fs::OpenOptions::new().read(true).write(true).open(&sentinel)?.sync_all()?;
        } else {
            for directory in &self.noted { flush_directory(directory)?; }
        }
        self.noted.clear();
        Ok(())
    }
}

/// 📒️ The restores of torn files for the health record, kept until `findingMilliseconds` after the last one.
#[derive(Default)]
pub struct TornLedger { held: Option<(u64, u64, u64, Vec<String>)> }

impl TornLedger {
    /// 📝️ Counts one restore of `path` at `ms`.
    pub fn note(&mut self, path: &str, ms: u64) {
        let window = policy("findingMilliseconds");
        if self.held.as_ref().is_none_or(|held| ms.saturating_sub(held.2) >= window) { self.held = Some((0, ms, ms, Vec::new())); }
        let held = self.held.as_mut().expect("torn ledger");
        held.0 += 1;
        held.2 = ms;
        if held.3.len() < policy("sampleLimit") as usize && !held.3.iter().any(|known| known == path) { held.3.push(path.to_owned()); }
    }
    /// 🩺️ The bilingual finding while restores are recent.
    pub fn findings(&self, origin: &str, ms: u64) -> Vec<Value> {
        match &self.held {
            Some((count, since, last, sample)) if ms.saturating_sub(*last) < policy("findingMilliseconds") => vec![finding(origin, *count, *since, sample)],
            _ => Vec::new(),
        }
    }
}

/// 🩺️ The finding of `count` restored torn files since `since_ms`, with the sentence in English and German.
pub fn finding(origin: &str, count: u64, since_ms: u64, sample: &[String]) -> Value {
    let (number, paths) = (count.to_string(), sample.join(", "));
    let say = |language: &str| semio_framework_runtime_language::render_bounded(MESSAGES["finding.torn-restored"][language].as_str(), "finding.torn-restored", &[("count", &number), ("paths", &paths)], finding_text_maximum());
    let sample: Vec<String> = sample.iter().map(|path| semio_framework_runtime_language::clipped(path, finding_text_maximum())).collect();
    json!({"version": 1, "kind": "torn-restored", "origin": origin, "reason": "all-nul", "count": count, "sinceMs": since_ms, "sample": sample, "en": say("en"), "de": say("de")})
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
