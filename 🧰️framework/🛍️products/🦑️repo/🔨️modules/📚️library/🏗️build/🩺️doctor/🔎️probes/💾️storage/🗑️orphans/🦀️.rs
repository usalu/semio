//! 🗑️ Cache images that no declared partition owns: duplicates under the root a machine does not use, generations its ledger retired and generations that were never published; judged from the ledger and the open files, never guessed.
//! @see https://man7.org/linux/man-pages/man8/lsof.8.html

use super::ports::{self, DiskImages};
use semio_framework_repo_doctor::{Json, Q};
use std::{fs, path::{Path, PathBuf}, time::Duration};

/// 🗑️ One directory of `b/` that is none of the canonical partitions: what it is (`duplicate`, `retired`, `unpublished`), whose partition it belongs to and what it occupies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Orphan { pub path: PathBuf, pub partition: String, pub kind: &'static str, pub bytes: u64 }

impl Orphan { pub fn json(&self) -> Json { Json::obj().with("partition", Json::str(&self.partition)).with("path", Json::str(self.path.to_string_lossy())).with("kind", Json::str(self.kind)).with("bytes", Json::Int(self.bytes as i64)) } }

fn split(name: &str) -> Option<(&str, &str)> { Some(name.split_once('.').unwrap_or((name, ""))).filter(|(id, _)| !id.is_empty()) }

fn generation(rest: &str) -> Option<u64> { rest.strip_prefix('g').filter(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))?.parse().ok() }

/// 📜️ The generations a partition's ledger `<id>.generations.jsonl` retired.
pub fn retired(b: &Path, id: &str) -> Vec<u64> {
    let text = fs::read_to_string(b.join(format!("{id}.generations.jsonl"))).unwrap_or_default();
    text.lines().filter_map(Json::parse).filter(|row| row.g("type").s() == "retired").map(|row| row.g("generation").n() as u64).collect()
}

#[cfg(unix)]
fn allocated(path: &Path) -> u64 { std::os::unix::fs::MetadataExt::blocks(&fs::symlink_metadata(path).unwrap_or_else(|_| fs::metadata(".").unwrap())) * 512 }
#[cfg(not(unix))]
fn allocated(path: &Path) -> u64 { fs::metadata(path).map_or(0, |facts| facts.len()) }

fn occupied(directory: &Path) -> u64 { fs::read_dir(directory).map(|rows| rows.flatten().map(|row| match row.file_type() { Ok(kind) if kind.is_dir() => occupied(&row.path()), _ => allocated(&row.path()) }).sum()).unwrap_or(0) }

fn owns(b: &Path, id: &str) -> bool { fs::symlink_metadata(b.join(id).join("fixed.dmg")).is_ok_and(|facts| facts.is_file()) }

/// 🔎️ Every orphan below the canonical `b/` and the other root's `b/`. A directory of the other root is a duplicate while the canonical root owns the partition; below the canonical root a generation is orphaned when its own ledger retired it, and anything `.unpublished-*` is orphaned because it was never published.
pub fn find(canonical: &Path, other: Option<&Path>) -> Vec<Orphan> {
    let mut found = Vec::new();
    for (b, foreign) in std::iter::once((canonical, false)).chain(other.filter(|path| *path != canonical).map(|path| (path, true))) {
        let mut names: Vec<String> = fs::read_dir(b).map(|rows| rows.flatten().filter(|row| row.file_type().is_ok_and(|kind| kind.is_dir())).map(|row| row.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
        names.sort();
        for name in names {
            let Some((id, rest)) = split(&name) else { continue };
            let unpublished = rest.starts_with("unpublished-");
            let kind = if foreign { (owns(canonical, id) && fs::symlink_metadata(b.join(&name).join("fixed.dmg")).is_ok() && (rest.is_empty() || generation(rest).is_some() || unpublished)).then_some("duplicate") } else if unpublished { Some("unpublished") } else { generation(rest).filter(|number| retired(b, id).contains(number)).map(|_| "retired") };
            if let Some(kind) = kind { found.push(Orphan { path: b.join(&name), partition: id.to_owned(), kind, bytes: occupied(&b.join(&name)) }); }
        }
    }
    found
}

/// 🔒️ Whether any process holds a file below `path`; a lister that fails answers that it is held.
pub fn held(path: &Path, cancelled: &(dyn Fn() -> bool + Sync)) -> bool {
    let script = "out=$(/usr/sbin/lsof -t +D \"$1\" 2>/dev/null); code=$?; [ \"$code\" -le 1 ] || exit 9; printf %s \"$out\"";
    ports::run("/bin/sh", &["-c", script, "sh", &path.to_string_lossy()], Duration::from_secs(120), cancelled).map_or(true, |out| !out.trim().is_empty())
}

/// 🧹️ Reclaims one orphan: refuses while an open file holds it, detaches the images attached below it without force, removes the directory and answers what happened (`busy`, `done`).
pub fn reclaim(orphan: &Orphan, images: &dyn DiskImages, holds: &dyn Fn(&Path) -> bool, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<&'static str, String> {
    let name = orphan.path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    if split(&name).is_none() || orphan.path.parent().and_then(Path::file_name).is_none_or(|parent| parent != "b") { return Err(format!("{} is no directory of a cache partition", orphan.path.display())); }
    if holds(&orphan.path) { return Ok("busy"); }
    if images.available() {
        let inventory = images.inventory(cancelled)?;
        let prefix = format!("{}/", fs::canonicalize(&orphan.path).map_err(|error| error.to_string())?.display());
        for row in inventory.g("images").as_array().iter().filter(|row| row.g("image-path").s().starts_with(&prefix)) {
            let Some((mounts, device)) = ports::attached(&inventory, row.g("image-path").s()) else { continue };
            if mounts.iter().any(|mount| holds(Path::new(mount))) { return Ok("busy"); }
            images.detach(&device, cancelled)?;
        }
    }
    fs::remove_dir_all(&orphan.path).map_err(|error| error.to_string())?;
    Ok("done")
}
