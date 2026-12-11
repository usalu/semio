//! 🪧️ Read-only projection of the graph generation custody door.

use serde::{de::DeserializeOwned, Deserialize};
use serde_json::Value;
use std::fs::{self, File};
use std::io::{self, BufReader, Read as _};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🔐️custody/🧬️schema/🔣️.json")).expect("graph custody schema"));
const MAXIMUM_CLAIM_BYTES: u64 = 128 << 20;
const MAXIMUM_SIDE_BYTES: u64 = 16 << 10;
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }

/// 🚪️ Locates the custody board beside the generation publications.
pub fn directory(publication: &Path) -> PathBuf {
    publication.parent().expect("graph publication directory")
        .join("generations").join(policy()["directory"].as_str().expect("custody directory"))
}

/// 👀️ One live holder and its current work counters.
#[derive(Debug)]
pub struct Read {
    pub pid: u64,
    pub command: String,
    pub started_ms: u64,
    pub progress: Option<(u64, u64)>,
}

#[derive(Deserialize)]
struct Claim { token: String, state: String, ticket: i64, holder: Option<Value> }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Holder { pid: u64, command: String, started_ms: u64, digest: String }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Progress { phase: String, done: u64, total: u64, advanced_ms: u64, beats: u64, beat_ms: u64, finish_done: u64, finish_total: u64 }

fn hexadecimal(value: &str, length: usize) -> bool {
    value.len() == length && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn bounded_json<T: DeserializeOwned>(path: &Path, maximum: u64) -> io::Result<Option<T>> {
    let physical = match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => metadata,
        Ok(_) => return Ok(None),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if physical.len() > maximum { return Err(io::Error::other("graph door document exceeds observation limit")); }
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    Ok(serde_json::from_reader(BufReader::new(file.take(maximum + 1))).ok())
}

fn read_progress(path: &Path) -> Option<(u64, u64)> {
    let row: Progress = bounded_json(path, MAXIMUM_SIDE_BYTES).ok()??;
    let times = [row.done, row.total, row.advanced_ms, row.beats, row.beat_ms, row.finish_done, row.finish_total];
    (row.phase.len() <= 40 && !row.phase.is_empty() && row.phase.bytes().all(|byte| byte.is_ascii_lowercase())
        && times.into_iter().all(|value| value <= MAX_SAFE_INTEGER)).then_some((row.done, row.total))
}

/// 📖️ Reads live holders in ticket order without acquiring or modifying custody.
pub fn read(publication: &Path, mut alive: impl FnMut(u64, u64) -> bool) -> io::Result<Vec<Read>> {
    let path = directory(publication);
    if path.to_str().is_none_or(|path| path.encode_utf16().count() > 256 || path.chars().any(|character| character <= '\u{1f}' || character == '\u{7f}')) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "graph door path is outside the publication contract"));
    }
    let entries = match fs::read_dir(&path) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let maximum = policy()["maximumClaims"].as_u64().expect("custody claim limit");
    let characters = policy()["commandCharacters"].as_u64().expect("holder command limit") as usize;
    let mut claims = 0;
    let mut rows = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        if !name.to_str().and_then(|name| name.strip_suffix(".json")).is_some_and(|stem| hexadecimal(stem, 24)) { continue; }
        claims += 1;
        if claims > maximum { return Err(io::Error::other("too many graph custody claims")); }
        let Some(claim): Option<Claim> = bounded_json(&entry.path(), MAXIMUM_CLAIM_BYTES)? else { continue };
        if claim.state != "held" || claim.ticket.unsigned_abs() > MAX_SAFE_INTEGER { continue; }
        let Some(holder) = claim.holder.and_then(|holder| serde_json::from_value::<Holder>(holder).ok()) else { continue };
        if holder.pid == 0 || holder.pid > MAX_SAFE_INTEGER || holder.started_ms > MAX_SAFE_INTEGER
            || holder.command.encode_utf16().count() > characters || !holder.digest.is_empty() && !hexadecimal(&holder.digest, 64)
            || !alive(holder.pid, holder.started_ms) { continue; }
        let progress = hexadecimal(&claim.token, 24).then(|| read_progress(&path.join(format!("{}.progress.json", claim.token)))).flatten();
        rows.push((claim.ticket, Read { pid: holder.pid, command: holder.command, started_ms: holder.started_ms, progress }));
    }
    rows.sort_by_key(|(ticket, _)| *ticket);
    Ok(rows.into_iter().map(|(_, row)| row).collect())
}
