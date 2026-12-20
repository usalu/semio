//! 🪦️ The retirement of an own pack that a restart left without authorisation: its files in the register become normal deletes once every object id of its index is covered by a pack held on disk or is loose.
//! @see ../⚙️engine/🧬️schema/🔣️.json

use semio_framework_replica_engine_base::{absolute, wall, Known, Settings};
use semio_framework_replica_journal::{blob::blob_path, event::{Entry, Operation}, faults::{Fault, Faults}};
use std::{collections::{BTreeMap, HashMap}, fs, io, path::{Path, PathBuf}};

const PACK_PATH: &str = ".git/objects/pack/";
const PACK_FILES: [&str; 7] = ["pack", "idx", "rev", "mtimes", "bitmap", "keep", "promisor"];

/// 🔎️ The verdict on one retired pack stem: covered, or the fault kind with the count of ids no pack and no loose object holds.
pub type Verdict = Result<(), (&'static str, u64)>;

/// 🔎️ The verdicts kept per stem with the signature of the indexes on disk they were judged against.
pub type Checked = HashMap<String, (String, Verdict)>;

/// 🔎️ The coverage verdict of a retired pack stem: `Err(("retire-idx-missing", 0))` without a readable index blob, `Err(("retire-uncovered", n))` with the count of ids that no held index and no loose object has.
fn retire_verdict(manifest: &HashMap<String, Entry>, store: &Path, worktree: &Path, stem: &str, disk: &[PathBuf]) -> Verdict {
    let missing = ("retire-idx-missing", 0);
    let Some(Operation::Put { sha256, .. }) = manifest.get(&format!("{PACK_PATH}{stem}.idx")).map(|entry| &entry.operation) else { return Err(missing) };
    let old = blob_path(store, sha256).ok().and_then(|blob| semio_framework_replica_packgate::idx_names(&blob).ok()).ok_or(missing)?;
    let mut covered = vec![false; old.len()];
    for path in disk {
        let Ok(names) = semio_framework_replica_packgate::idx_names(path) else { continue };
        let mut at = 0;
        for id in &names {
            while at < old.len() && old[at] < *id { at += 1; }
            if at < old.len() && old[at] == *id { covered[at] = true; }
        }
    }
    let loose = |id: &[u8; 20]| { let hex: String = id.iter().map(|byte| format!("{byte:02x}")).collect(); worktree.join(".git").join("objects").join(&hex[..2]).join(&hex[2..]).is_file() };
    let uncovered = old.iter().zip(&covered).filter(|(id, done)| !**done && !loose(id)).count() as u64;
    if uncovered == 0 { Ok(()) } else { Err(("retire-uncovered", uncovered)) }
}

/// 🧾️ Derives the retirement of an own pack that a restart left without authorisation: its `.pack` is gone from the disk while a newer own `.pack` of the right length is held, and every object id of its `.idx` (read from the store blob) is in the `.idx` of a pack held on disk or is loose; only then do its files in the register become normal deletes. A missing `.idx` blob or an uncovered id deletes nothing and raises the fault `retire-idx-missing` or `retire-uncovered` with the count. Packs of other origins are never derived.
/// @see ../⚙️engine/🧬️schema/🔣️.json
pub fn derive_retired_packs(settings: &Settings, manifest: &HashMap<String, Entry>, files: &mut BTreeMap<String, Known>, faults: &mut Faults, checked: &mut Checked, deletions: &mut Vec<String>) {
    let origin = settings.origin.clone();
    let (mut gone, mut held): (Vec<(String, String)>, Vec<String>) = (Vec::new(), Vec::new());
    for (path, entry) in manifest {
        let Some(stem) = path.strip_prefix(PACK_PATH).and_then(|name| name.strip_suffix(".pack")) else { continue };
        let Operation::Put { bytes, .. } = &entry.operation else { continue };
        if !stem.starts_with("pack-") || entry.hlc.splitn(3, '-').nth(2) != Some(origin.as_str()) { continue; }
        match fs::metadata(absolute(&settings.worktree, path)) {
            Ok(meta) if meta.is_file() && meta.len() == *bytes => held.push(entry.hlc.clone()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => gone.push((stem.to_owned(), entry.hlc.clone())),
            _ => {}
        }
    }
    gone.sort();
    for (stem, hlc) in gone {
        if !held.iter().any(|newer| *newer > hlc) { continue; }
        let pack = format!("{PACK_PATH}{stem}.pack");
        let now = wall(settings);
        match retire_coverage(settings, manifest, checked, &stem) {
            Ok(()) => {
                faults.resolve_path(&pack);
                for extension in PACK_FILES {
                    let path = format!("{PACK_PATH}{stem}.{extension}");
                    if deletions.contains(&path) || fs::symlink_metadata(absolute(&settings.worktree, &path)).is_ok() { continue; }
                    let Some(entry) = manifest.get(&path).filter(|entry| matches!(entry.operation, Operation::Put { .. })).cloned() else { continue };
                    files.entry(path.clone()).or_insert(Known { entry, mtime_ms: 0.0, seen_ms: None, unverified: true });
                    deletions.push(path);
                }
            }
            Err((kind, uncovered)) => {
                let reason = if kind == "retire-uncovered" { uncovered.to_string() } else { format!("{stem}.idx") };
                faults.note(Fault { kind, origin: origin.clone(), path: Some(pack), segment: None, byte: None, event: None, reason, since_ms: now, last_ms: now, count: 0 }, now);
            }
        }
    }
    deletions.sort();
    deletions.dedup();
}

/// 🔎️ Whether every object id of the old pack index is in the index of a pack held on disk or is a loose object; the verdict is kept until the set of indexes on disk changes.
fn retire_coverage(settings: &Settings, manifest: &HashMap<String, Entry>, checked: &mut Checked, stem: &str) -> Result<(), (&'static str, u64)> {
    let directory = absolute(&settings.worktree, PACK_PATH.trim_end_matches('/'));
    let mut disk: Vec<PathBuf> = fs::read_dir(&directory).into_iter().flatten().flatten().map(|item| item.path()).filter(|path| path.extension().is_some_and(|extension| extension == "idx") && path.file_stem().is_some_and(|name| name != stem)).collect();
    disk.sort();
    let signature = disk.iter().map(|path| format!("{}:{}", path.display(), fs::metadata(path).map_or(0, |meta| meta.len()))).collect::<Vec<_>>().join(",");
    if let Some((seen, verdict)) = checked.get(stem) { if *seen == signature { return *verdict; } }
    let verdict = retire_verdict(manifest, &settings.store, &settings.worktree, stem, &disk);
    checked.insert(stem.to_owned(), (signature, verdict));
    verdict
}
