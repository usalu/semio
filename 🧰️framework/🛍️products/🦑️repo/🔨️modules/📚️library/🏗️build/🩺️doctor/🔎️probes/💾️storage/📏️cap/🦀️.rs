//! 📏️ Images above the size macOS can still unmap: a mounted APFS image gives freed blocks back only up to 2^35 bytes, so a larger one never returns its slack to the host; it is a cache, so it is retired whole while idle and born again at the cap by its next opener, keeping the paths its ledger area carries. Pure planning and the carry are language-agnostic; the retirement reuses the orphan reclaim.
//! @see ../🗑️orphans/🦀️.rs
//! @see https://developer.apple.com/documentation/foundation/filemanager

use super::{orphans::{self, Orphan}, ports::DiskImages};
use semio_framework_repo_doctor::{Json, Q};
use std::{fs, path::{Path, PathBuf}, sync::LazyLock};

static LEDGER: LazyLock<Json> = LazyLock::new(|| Json::parse(include_str!("../../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json")).expect("ledger policy"));
static CARRY: LazyLock<Json> = LazyLock::new(|| Json::parse(include_str!("../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧳️carry/🧬️schema/🔣️.json")).expect("carry policy"));

/// 🔎️ The mounted partitions whose image is above the cap of this platform, in the order of the facts: a healthy receipt, a known cap and more image bytes than cap.
pub fn plan(storage: &Json) -> Vec<String> {
    storage.g("partitions").as_array().iter().filter(|row| row.g("state").s() == "mounted" && row.g("image").s() == "ok").filter(|row| matches!((row.g("imageBytes").on(), row.g("capBytes").on()), (Some(image), Some(cap)) if image > cap)).map(|row| row.g("id").s().to_owned()).collect()
}

/// 📜️ The paths the ledger says the image of a partition carries across its whole retirement.
pub fn carried(partition: &str) -> Vec<String> {
    LEDGER.g("areas").as_array().iter().find(|area| area.g("id").s() == partition && area.g("kind").s() == "partition").map(|area| area.g("carry").as_array().iter().map(|path| path.s().to_owned()).collect()).unwrap_or_default()
}

fn size(path: &Path, limit: u64) -> u64 {
    let Ok(facts) = fs::symlink_metadata(path) else { return 0 };
    if !facts.is_dir() { return facts.len(); }
    let mut total = 0;
    for row in fs::read_dir(path).into_iter().flatten().flatten() { total += size(&row.path(), limit - total.min(limit)); if total > limit { break; } }
    total
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    let facts = fs::symlink_metadata(from)?;
    if facts.is_dir() { fs::create_dir_all(to)?; for row in fs::read_dir(from)? { let row = row?; copy(&row.path(), &to.join(row.file_name()))?; } Ok(()) }
    else if facts.file_type().is_symlink() { #[cfg(unix)] { std::os::unix::fs::symlink(fs::read_link(from)?, to) } #[cfg(not(unix))] { Ok(()) } }
    else { fs::copy(from, to).map(|_| ()) }
}

/// 🧳️ The stash beside a partition directory that holds the carried paths of its retired image.
pub fn stash(directory: &Path) -> PathBuf { PathBuf::from(format!("{}{}", directory.display(), CARRY.g("definitions").g("Policy").g("const").g("stashSuffix").s())) }

/// 🧳️ Copies the carried paths that exist under the mounted `mount` into the stash in ledger order while they fit the carry bound; the stash appears by one rename, so a cut copy is never restored. Returns what was carried.
pub fn carry_out(directory: &Path, mount: &Path, paths: &[String]) -> std::io::Result<Vec<String>> {
    let policy = CARRY.g("definitions").g("Policy").g("const");
    let (target, partial) = (stash(directory), PathBuf::from(format!("{}{}", directory.display(), policy.g("partialSuffix").s())));
    let _ = (fs::remove_dir_all(&target), fs::remove_dir_all(&partial));
    let (mut remaining, mut kept) = (policy.g("maximumBytes").n() as u64, Vec::new());
    for path in paths {
        let source = mount.join(path);
        if fs::symlink_metadata(&source).is_err() { continue; }
        let bytes = size(&source, remaining);
        if bytes > remaining { continue; }
        let destination = partial.join(path);
        if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
        if let Err(error) = copy(&source, &destination) { let _ = fs::remove_dir_all(&partial); return Err(error); }
        remaining -= bytes;
        kept.push(path.clone());
    }
    if kept.is_empty() { let _ = fs::remove_dir_all(&partial); } else { fs::rename(&partial, &target)?; }
    Ok(kept)
}

/// 🌱️ Retires the idle image of `directory` whole so the next opener births it at the cap: nothing happens while `holds` finds an open file below it (`busy`); otherwise the carried paths go to the stash, the images attached below it detach without force and the directory goes (`done`). A failure after the carry drops the stash again.
pub fn recreate(directory: &Path, images: &dyn DiskImages, holds: &dyn Fn(&Path) -> bool, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<&'static str, String> {
    let real = fs::canonicalize(directory).map_err(|error| error.to_string())?;
    let id = real.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    if holds(&real) { return Ok("busy"); }
    carry_out(&real, &real.join("m"), &carried(&id)).map_err(|error| error.to_string())?;
    let outcome = orphans::reclaim(&Orphan { path: real.clone(), partition: id, kind: "oversize", bytes: 0 }, images, holds, cancelled);
    if !matches!(outcome, Ok("done")) { let _ = fs::remove_dir_all(stash(&real)); }
    outcome
}
