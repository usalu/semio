//! 🧹️ The garbage sweep of a git directory: dead temporary files of git writers, a multi-pack index that names a retired pack, and observed trees nothing has written for a day.
//! @see ../🧬️schema/🔣️.json

use crate::{runner::observed_directory, timing};
use std::{fs, io::{Read, Seek, SeekFrom}, path::Path, time::{SystemTime, UNIX_EPOCH}};

fn millis(time: SystemTime) -> f64 { time.duration_since(UNIX_EPOCH).map_or(0.0, |elapsed| elapsed.as_secs_f64() * 1000.0) }

#[cfg(unix)]
fn changed(meta: &fs::Metadata) -> f64 { use std::os::unix::fs::MetadataExt; meta.ctime() as f64 * 1000.0 + meta.ctime_nsec() as f64 / 1e6 }

#[cfg(not(unix))]
fn changed(meta: &fs::Metadata) -> f64 { meta.modified().map_or(0.0, millis) }

fn identity(meta: &fs::Metadata) -> (u64, u64, u64) {
    #[cfg(unix)]
    { use std::os::unix::fs::MetadataExt; (meta.dev(), meta.ino(), meta.len()) }
    #[cfg(not(unix))]
    { (0, 0, meta.len()) }
}

fn valid_pack_name(name: &str) -> bool {
    let Some((stem, extension)) = name.rsplit_once('.') else { return false };
    matches!(extension, "idx" | "pack") && !stem.is_empty() && stem.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

fn stale_pack_index(directory: &Path, names: &[String]) -> Option<fs::Metadata> {
    let path = directory.join("multi-pack-index");
    let mut file = fs::File::open(&path).ok()?;
    let mut header = [0u8; 12];
    file.read_exact(&mut header).ok()?;
    if &header[..4] != b"MIDX" || ![1, 2].contains(&header[4]) || header[7] != 0 { return None; }
    let mut chunks = vec![0u8; (usize::from(header[6]) + 1) * 12];
    file.seek(SeekFrom::Start(12)).ok()?;
    file.read_exact(&mut chunks).ok()?;
    let mut offset = 0;
    while offset + 12 < chunks.len() {
        if &chunks[offset..offset + 4] != b"PNAM" { offset += 12; continue; }
        let word = |at: usize| u64::from_be_bytes(chunks[at..at + 8].try_into().unwrap_or([0; 8]));
        let (start, end) = (word(offset + 4), word(offset + 16));
        let snapshot = file.metadata().ok()?;
        if start < 12 + chunks.len() as u64 || end > snapshot.len() || end <= start || end - start > 4 * 1024 * 1024 { return None; }
        let mut table = vec![0u8; (end - start) as usize];
        file.seek(SeekFrom::Start(start)).ok()?;
        file.read_exact(&mut table).ok()?;
        let text = String::from_utf8_lossy(&table).into_owned();
        let packs: Vec<&str> = text.split('\0').filter(|name| !name.is_empty()).collect();
        if packs.len() as u32 != u32::from_be_bytes(header[8..12].try_into().unwrap_or([0; 4])) || packs.iter().any(|name| !valid_pack_name(name)) { return None; }
        let missing = packs.iter().any(|name| { let stem = &name[..name.len() - 4]; !names.iter().any(|known| *known == format!("{stem}.pack")) || !names.iter().any(|known| *known == format!("{stem}.idx")) });
        return missing.then_some(snapshot);
    }
    None
}

fn discard_stale_pack_index(directory: &Path, names: &[String]) -> u64 {
    if !names.iter().any(|name| name == "multi-pack-index") { return 0; }
    let Some(seen) = stale_pack_index(directory, names) else { return 0 };
    let path = directory.join("multi-pack-index");
    let Ok(current) = fs::symlink_metadata(&path) else { return 0 };
    if identity(&current) != identity(&seen) || current.modified().ok() != seen.modified().ok() { return 0; }
    if fs::remove_file(&path).is_ok() { seen.len() } else { 0 }
}

/// 🧹️ Removes the dead temporary files of git writers from `.git/objects/pack` (`tmp_*` and `.tmp-*`, silent for `older_than` milliseconds, default one hour), a multi-pack index that names a retired pack and the observed trees nothing has written for a day; returns the files and bytes removed. Never fails.
pub fn sweep_git_garbage(worktree: &Path, older_than: Option<u64>, now: Option<f64>) -> (u64, u64) {
    let directory = worktree.join(".git").join("objects").join("pack");
    let limit = older_than.unwrap_or_else(|| timing("sweepMilliseconds")) as f64;
    let now = now.unwrap_or_else(|| millis(SystemTime::now()));
    let list = |path: &Path| -> Vec<String> { fs::read_dir(path).map(|entries| entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).collect()).unwrap_or_default() };
    let names = list(&directory);
    let mut bytes = discard_stale_pack_index(&directory, &names);
    let mut files = u64::from(bytes != 0);
    for name in names.iter().filter(|name| name.starts_with("tmp_") || name.starts_with(".tmp-")) {
        let file = directory.join(name);
        let Ok(meta) = fs::symlink_metadata(&file) else { continue };
        if !meta.is_file() || now - millis(meta.modified().unwrap_or(UNIX_EPOCH)).max(changed(&meta)) <= limit { continue; }
        if fs::remove_file(&file).is_ok() { files += 1; bytes += meta.len(); }
    }
    let observed = observed_directory(worktree);
    let keep = timing("observedKeepMilliseconds") as f64;
    for fan in list(&observed) {
        for name in list(&observed.join(&fan)) {
            let file = observed.join(&fan).join(name);
            let Ok(meta) = fs::symlink_metadata(&file) else { continue };
            if !meta.is_file() || now - millis(meta.modified().unwrap_or(UNIX_EPOCH)) <= keep { continue; }
            if fs::remove_file(&file).is_ok() { files += 1; bytes += meta.len(); }
        }
    }
    (files, bytes)
}
