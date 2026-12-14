//! 🧱️ The resumable chunked copy of a big blob into the worktree: at most `chunkBytes` per call, stable partial file named by the content hash, hash state kept between calls and rebuilt from the partial after a restart.
//! @see ../../⚙️engine/🧬️schema/🔣️.json

use semio_framework_hash::{hex_lower, Sha256};
use serde_json::Value;
use std::{fs, io::{self, Read, Seek, SeekFrom, Write}, path::{Path, PathBuf}, sync::LazyLock};

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../⚙️engine/🧬️schema/🔣️.json")).expect("engine schema")["definitions"]["Policy"]["const"].clone());

fn policy(key: &str) -> u64 { POLICY[key].as_u64().unwrap_or_else(|| panic!("engine policy {key}")) }

const BUFFER: usize = 1 << 20;

/// 📏️ The two byte limits of the apply path, from the engine policy: whole-file merges stay below `merge_bytes`, one copy call moves at most `chunk_bytes`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits { pub merge_bytes: u64, pub chunk_bytes: u64, pub stage_workers: usize, pub stage_bytes: u64, pub stage_rows: usize }

impl Default for Limits {
    fn default() -> Self { Self { merge_bytes: policy("mergeBytes"), chunk_bytes: policy("chunkBytes"), stage_workers: policy("stageWorkers") as usize, stage_bytes: policy("stageBytes"), stage_rows: policy("stageRows") as usize } }
}

/// 🧮️ The copy in progress: the bytes already hashed and the hash state over them.
pub struct Partial { sha256: String, hasher: Sha256, hashed: u64 }

/// 🧱️ The state of the chunked copy and the limits it works within.
#[derive(Default)]
pub struct ApplyState { pub limits: Limits, pub partial: Option<Partial>, pub swept: bool, pub chunks: u64, verify: Option<Verify>, pub batch: usize, pub staged_serial: u64, #[cfg(debug_assertions)] pub flush_model_ms: u64, #[cfg(debug_assertions)] pub flush_modelled_ms: u64 }

impl ApplyState {
    /// 🌊️ The modelled milliseconds of one flush for tests of slow disks, during which the real flush is skipped; it exists only in debug builds, so a release build always flushes for real.
    #[cfg(debug_assertions)]
    pub fn flush_model(&self) -> u64 { self.flush_model_ms }

    /// 🌊️ Always 0 in a release build: no value can skip a flush.
    #[cfg(not(debug_assertions))]
    pub fn flush_model(&self) -> u64 { 0 }

    /// 🌊️ Charges `rounds` sequential modelled flushes to the virtual disk clock (no real waiting: the cost is counted, so a loaded machine cannot change it); one flush per row when applied alone, one per wave of the pool when staged.
    #[cfg(debug_assertions)]
    pub fn charge_flush(&mut self, rounds: u64) { self.flush_modelled_ms += rounds * self.flush_model_ms; }

    /// 🌊️ No cost in a release build.
    #[cfg(not(debug_assertions))]
    pub fn charge_flush(&mut self, _rounds: u64) {}
}

struct Verify { path: PathBuf, bytes: u64, hasher: Sha256, hashed: u64 }

/// 🔍️ The sha256 of a local file of `bytes` length, read at most `chunkBytes` per call: `Some(digest)` once the whole file was read (the position is kept between calls, a changed length restarts it), `None` while more calls are needed or `stop` ended the call.
pub fn digest(state: &mut ApplyState, target: &Path, bytes: u64, stop: &dyn Fn() -> bool) -> io::Result<Option<String>> {
    if state.verify.as_ref().is_none_or(|held| held.path != target || held.bytes != bytes) { state.verify = Some(Verify { path: target.to_owned(), bytes, hasher: Sha256::new(), hashed: 0 }); }
    let mut budget = state.limits.chunk_bytes.max(BUFFER as u64);
    let mut buffer = vec![0u8; BUFFER];
    let verify = state.verify.as_mut().expect("verify");
    let mut input = fs::File::open(target)?;
    input.seek(SeekFrom::Start(verify.hashed))?;
    while budget > 0 {
        if stop() { return Ok(None); }
        let count = input.read(&mut buffer)?;
        if count == 0 { break; }
        verify.hasher.update(&buffer[..count]);
        verify.hashed += count as u64;
        budget = budget.saturating_sub(count as u64);
        state.chunks += 1;
    }
    if budget == 0 && verify.hashed < bytes { return Ok(None); }
    let done = state.verify.take().expect("verify");
    Ok(Some(hex_lower(&done.hasher.finalize())))
}

/// 🚦️ What one call of `advance` left behind.
#[derive(Debug, PartialEq, Eq)]
pub enum Staged { Ready(PathBuf), More, NoRoom, Corrupt }

/// 📍️ The directory of partial copies below the worktree.
pub fn partial_directory(worktree: &Path) -> PathBuf { worktree.join(".cache").join("f").join("partial") }

fn forget(directory: &Path, keep: &str) {
    for item in fs::read_dir(directory).into_iter().flatten().flatten() {
        if item.file_name().to_str() != Some(keep) { let _ = fs::remove_file(item.path()); }
    }
}

/// 🧹️ Removes the staged files of other processes from `.cache/f/tmp` the first time a copy starts in this process: a process that died mid-copy leaves its half file there until some replica opens again, and a native takeover can run for a long time before that.
pub fn sweep(state: &mut ApplyState, worktree: &Path) {
    if std::mem::replace(&mut state.swept, true) { return; }
    let own = format!("{}-", std::process::id());
    for item in fs::read_dir(worktree.join(".cache").join("f").join("tmp")).into_iter().flatten().flatten() {
        if !item.file_name().to_string_lossy().starts_with(&own) { let _ = fs::remove_file(item.path()); }
    }
}

/// 🧱️ Copies the next chunk of `blob` (`sha256`, `bytes` long) into its partial file and answers `Ready(path)` once the whole file is there and its hash matches; `NoRoom` (the partial is dropped) when `room` refuses the bytes still missing, `More` when the chunk budget or `stop` ended the call, `Corrupt` when the blob is short or its hash differs (the partial is dropped).
pub fn advance(state: &mut ApplyState, worktree: &Path, blob: &Path, sha256: &str, bytes: u64, stop: &dyn Fn() -> bool, room: &dyn Fn(u64) -> bool) -> io::Result<Staged> {
    let directory = partial_directory(worktree);
    fs::create_dir_all(&directory)?;
    sweep(state, worktree);
    forget(&directory, sha256);
    let path = directory.join(sha256);
    if state.partial.as_ref().is_none_or(|held| held.sha256 != sha256) { state.partial = Some(Partial { sha256: sha256.to_owned(), hasher: Sha256::new(), hashed: 0 }); }
    let mut budget = state.limits.chunk_bytes.max(BUFFER as u64);
    let mut buffer = vec![0u8; BUFFER];
    let present = fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0).min(bytes);
    let partial = state.partial.as_mut().expect("partial");
    if partial.hashed > present { *partial = Partial { sha256: sha256.to_owned(), hasher: Sha256::new(), hashed: 0 }; }
    if partial.hashed < present {
        let mut input = fs::File::open(&path)?;
        input.seek(SeekFrom::Start(partial.hashed))?;
        while partial.hashed < present && budget > 0 {
            if stop() { return Ok(Staged::More); }
            let want = (present - partial.hashed).min(budget).min(BUFFER as u64) as usize;
            let count = input.read(&mut buffer[..want])?;
            if count == 0 { break; }
            partial.hasher.update(&buffer[..count]);
            partial.hashed += count as u64;
            budget -= count as u64;
            state.chunks += 1;
        }
        if partial.hashed < present { return Ok(Staged::More); }
    }
    if partial.hashed < bytes {
        if !room(bytes - partial.hashed) { state.partial = None; let _ = fs::remove_file(&path); return Ok(Staged::NoRoom); }
        let mut input = fs::File::open(blob)?;
        input.seek(SeekFrom::Start(partial.hashed))?;
        let mut output = fs::OpenOptions::new().create(true).truncate(false).write(true).open(&path)?;
        output.set_len(partial.hashed)?;
        output.seek(SeekFrom::Start(partial.hashed))?;
        while partial.hashed < bytes && budget > 0 {
            if stop() { output.flush()?; return Ok(Staged::More); }
            let want = (bytes - partial.hashed).min(budget).min(BUFFER as u64) as usize;
            let count = input.read(&mut buffer[..want])?;
            if count == 0 { state.partial = None; let _ = fs::remove_file(&path); return Ok(Staged::Corrupt); }
            output.write_all(&buffer[..count])?;
            partial.hasher.update(&buffer[..count]);
            partial.hashed += count as u64;
            budget -= count as u64;
            state.chunks += 1;
        }
        output.sync_data()?;
        if partial.hashed < bytes { return Ok(Staged::More); }
    }
    let done = state.partial.take().expect("partial");
    if hex_lower(&done.hasher.finalize()) != sha256 { let _ = fs::remove_file(&path); return Ok(Staged::Corrupt); }
    fs::File::open(&path)?.sync_all()?;
    Ok(Staged::Ready(path))
}
