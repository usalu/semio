//! 🔏️ Sealed code snapshots: `<root>/.cache/f/k/<leading hex characters of the digest>/{sealed.json,files/}` is the copy of the code that ran on this machine, `<store>/v1/bootstrap/code/<digest>` the copy a healthy daemon published so that a machine whose own code is unusable can fetch working code. The layout and the seal are those of the TypeScript supervisor.
//! @see ../../🛡️resilience/🧬️schema/🔣️.json `SealedCode`

use super::{code_directory, code_key_characters, code_snapshot_directory, resilience};
use semio_framework_hash::sha256_hex;
use serde_json::{json, Value};
use std::{fs, io, path::{Path, PathBuf}, time::{Duration, SystemTime}};

/// 📚️ One snapshot on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot { pub digest: String, pub created_ms: u64, pub directory: PathBuf }

/// 🗄️ The directory of the code snapshots below a store root.
pub fn store_directory(store: &Path) -> PathBuf { store.join("v1").join("bootstrap").join("code") }

fn is_digest(name: &str) -> bool { name.len() == 64 && name.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

fn seal_of(directory: &Path) -> io::Result<Option<Value>> {
    let text = match fs::read_to_string(directory.join("sealed.json")) {
        Ok(text) => text,
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory | io::ErrorKind::InvalidData) => return Ok(None),
        Err(error) => return Err(error),
    };
    Ok(if resilience("SealedCode").validate_json(&text).is_ok() { serde_json::from_str(&text).ok() } else { None })
}

fn read_seal(directory: &Path) -> Option<Value> { seal_of(directory).ok().flatten() }

fn list_in(base: &Path, name_characters: usize) -> Vec<Snapshot> {
    let mut found: Vec<Snapshot> = fs::read_dir(base).into_iter().flatten().flatten().filter_map(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        let named = name.len() == name_characters && name.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        let seal = read_seal(&entry.path()).filter(|seal| named && seal["digest"].as_str().is_some_and(|digest| is_digest(digest) && digest.starts_with(&name)))?;
        Some(Snapshot { digest: seal["digest"].as_str()?.to_owned(), created_ms: seal["createdMs"].as_u64()?, directory: entry.path() })
    }).collect();
    found.sort_by(|left, right| right.created_ms.cmp(&left.created_ms).then_with(|| left.digest.cmp(&right.digest)));
    found
}

/// 📚️ Lists the valid local snapshots, newest first.
pub fn list(root: &Path) -> Vec<Snapshot> { list_in(&code_directory(root), code_key_characters()) }

/// 📚️ Lists the valid snapshots of a store, newest first.
pub fn list_store(store: &Path) -> Vec<Snapshot> { list_in(&store_directory(store), 64) }

/// 🔏️ Whether a sealed snapshot of the store holds a file at `relative` with `sha256`: the seals are read, no file is hashed; pinned, sealed and green code are all sealed snapshots of the store, so this is the one question "is this binary one the fleet sealed". The snapshot `named` answers first, so that a store with hundreds of snapshots is searched only when it does not hold the file; a seal or directory that cannot be read is an error unless another seal holds the file, never the answer "not sealed".
/// @see ../../🔄️native/🧪️tests/🧫️fixtures/🔏️seal-look.json
pub fn store_holds(store: &Path, named: Option<&str>, relative: &str, sha256: &str) -> io::Result<bool> {
    let base = store_directory(store);
    let holds = |digest: &str| seal_of(&base.join(digest)).map(|seal| seal.is_some_and(|seal| seal["digest"] == digest && seal["files"].as_array().into_iter().flatten().any(|file| file["path"] == relative && file["sha256"] == sha256)));
    let mut unread = None;
    if let Some(digest) = named.filter(|digest| is_digest(digest)) { match holds(digest) { Ok(true) => return Ok(true), Ok(false) => {} Err(error) => unread = Some(error) } }
    let entries = match fs::read_dir(&base) { Ok(entries) => entries, Err(error) if error.kind() == io::ErrorKind::NotFound => return unread.map_or(Ok(false), Err), Err(error) => return Err(error) };
    for entry in entries {
        let found = entry.and_then(|entry| { let name = entry.file_name().to_string_lossy().into_owned(); if is_digest(&name) && named != Some(name.as_str()) { holds(&name) } else { Ok(false) } });
        match found { Ok(true) => return Ok(true), Ok(false) => {} Err(error) => { unread.get_or_insert(error); } }
    }
    unread.map_or(Ok(false), Err)
}

/// 📦️ Returns a physical file only when this snapshot’s closed seal names it.
pub fn store_file(directory: &Path, relative: &str) -> Option<PathBuf> {
    if relative.contains('\\') || relative.split('/').any(|part| part.is_empty() || part == "." || part == "..") { return None; }
    let seal = read_seal(directory)?;
    if !seal["files"].as_array()?.iter().any(|file| file["path"] == relative) { return None; }
    let path = relative.split('/').fold(directory.join("files"), |base, part| base.join(part));
    path.is_file().then_some(path)
}

/// 🛡️ Verifies a snapshot: the seal is closed and every file has its size and hash; `None` when intact, else the reason.
pub fn verify(directory: &Path) -> Option<String> {
    let Some(seal) = read_seal(directory) else { return Some("no closed seal".to_owned()) };
    for file in seal["files"].as_array().into_iter().flatten() {
        let path = file["path"].as_str().unwrap_or_default().split('/').fold(directory.join("files"), |base, part| base.join(part));
        match fs::read(&path) { Ok(bytes) if bytes.len() as u64 == file["bytes"].as_u64().unwrap_or(u64::MAX) && sha256_hex(&bytes) == file["sha256"].as_str().unwrap_or_default() => {} _ => return Some(format!("damaged {}", file["path"])) }
    }
    None
}

#[cfg(unix)]
fn executable(path: &Path) -> bool { use std::os::unix::fs::PermissionsExt; fs::metadata(path).is_ok_and(|info| info.permissions().mode() & 0o111 != 0) }
#[cfg(not(unix))]
fn executable(_: &Path) -> bool { false }

#[cfg(unix)]
fn mark(path: &Path, run: bool) { use std::os::unix::fs::PermissionsExt; let _ = fs::set_permissions(path, fs::Permissions::from_mode(if run { 0o755 } else { 0o644 })); }
#[cfg(not(unix))]
fn mark(_: &Path, _: bool) {}

/// 🔏️ The seal files of a set of `(relative path, source file)` pairs, in byte order of the path.
pub fn seal_files(files: &[(String, PathBuf)]) -> io::Result<Vec<Value>> {
    let mut rows = Vec::new();
    for (path, source) in files { let bytes = fs::read(source)?; rows.push(json!({"path": path, "bytes": bytes.len(), "sha256": sha256_hex(&bytes), "executable": executable(source)})); }
    rows.sort_by(|left, right| left["path"].as_str().cmp(&right["path"].as_str()));
    Ok(rows)
}

fn token() -> String { format!("{}-{}", std::process::id(), SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos())) }

fn copy_into(target: &Path, from: &Path, seal: &Value) -> io::Result<()> {
    for file in seal["files"].as_array().into_iter().flatten() {
        let relative = file["path"].as_str().unwrap_or_default();
        let (destination, source) = (relative.split('/').fold(target.join("files"), |base, part| base.join(part)), relative.split('/').fold(from.to_owned(), |base, part| base.join(part)));
        if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
        fs::write(&destination, fs::read(&source)?)?;
        mark(&destination, file["executable"].as_bool().unwrap_or(false));
    }
    fs::write(target.join("sealed.json"), seal.to_string())
}

/// 🔏️ Seals `files` (relative path, source) of the code with `digest` into `<root>/.cache/f/k/<leading hex characters of the digest>`: copied into a private temporary directory with `sealed.json` last and renamed, so a snapshot either is complete or does not exist; returns whether it was created. A snapshot of the same digest that lacks one of `files` (sealed before the closure of the sidecar roles belonged to the seal) is sealed again next to it and swapped in by two renames, so that a role that runs from it never finds its snapshot gone while the copy is made.
pub fn seal(root: &Path, module_root: &str, digest: &str, files: &[(String, PathBuf)], now: u64) -> io::Result<bool> {
    let target = code_snapshot_directory(root, digest);
    let whole = |seal: &Value| { let held: std::collections::BTreeSet<&str> = seal["files"].as_array().into_iter().flatten().filter_map(|file| file["path"].as_str()).collect(); files.iter().all(|(path, _)| held.contains(path.as_str())) };
    if read_seal(&target).is_some_and(|seal| seal["digest"] == digest && whole(&seal)) && verify(&target).is_none() { return Ok(false); }
    let rows = seal_files(files)?;
    let seal = json!({"version": 1, "digest": digest, "createdMs": now, "moduleRoot": module_root, "files": rows});
    let temporary = code_directory(root).join(format!(".tmp-{}", token()));
    fs::create_dir_all(&temporary)?;
    let staged = (|| { for (relative, source) in files { let destination = relative.split('/').fold(temporary.join("files"), |base, part| base.join(part)); if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; } fs::write(&destination, fs::read(source)?)?; mark(&destination, executable(source)); } fs::write(temporary.join("sealed.json"), seal.to_string()) })();
    if let Err(error) = staged { let _ = fs::remove_dir_all(&temporary); return Err(error); }
    let aside = code_directory(root).join(format!(".tmp-old-{}", token()));
    let moved = target.exists() && fs::rename(&target, &aside).is_ok();
    match fs::rename(&temporary, &target) {
        Ok(()) => { if moved { let _ = fs::remove_dir_all(&aside); } Ok(true) }
        Err(error) => { if moved { let _ = fs::rename(&aside, &target); } let _ = fs::remove_dir_all(&temporary); if read_seal(&target).is_some() { Ok(false) } else { Err(error) } }
    }
}

/// ✂️ Keeps the newest `keep` local snapshots and removes the others; returns the removed digests.
pub fn prune(root: &Path, keep: usize) -> Vec<String> { prune_keeping(root, keep, &[]) }

/// 🛡️ Like `prune`, and never removes a digest of `protect` (the code a running daemon started from, which it still has to publish).
pub fn prune_keeping(root: &Path, keep: usize, protect: &[&str]) -> Vec<String> {
    list(root).into_iter().skip(keep).filter(|snapshot| !protect.contains(&snapshot.digest.as_str())).filter_map(|snapshot| fs::remove_dir_all(&snapshot.directory).ok().map(|()| snapshot.digest)).collect()
}

/// 📌️ The event schema version this code writes (twin of `eventVersionV1` of the journal).
pub const EVENT_VERSION: u64 = 1;

/// 📌️ The pins of a store: `<store>/v1/bootstrap/event-pins.json` maps an event schema version to the digest of the code snapshot that reads it (twin of `readEventPinsV1`).
pub fn event_pins(store: &Path) -> Vec<(String, String)> {
    let record: Option<Value> = fs::read_to_string(store.join("v1").join("bootstrap").join("event-pins.json")).ok().and_then(|text| serde_json::from_str(&text).ok());
    let Some(record) = record.filter(|record| record["version"] == 1) else { return Vec::new() };
    record["pins"].as_object().into_iter().flatten().filter(|(key, digest)| !key.is_empty() && key.bytes().all(|byte| byte.is_ascii_digit()) && digest.as_str().is_some_and(is_digest)).map(|(key, digest)| (key.clone(), digest.as_str().unwrap_or_default().to_owned())).collect()
}

/// 📌️ Pins `digest` as the code that reads event version `version`, atomically replacing the file (twin of `pinEventVersionV1`).
pub fn pin_event_version(store: &Path, digest: &str, version: u64) -> io::Result<()> {
    let file = store.join("v1").join("bootstrap").join("event-pins.json");
    let mut pins: serde_json::Map<String, Value> = event_pins(store).into_iter().map(|(key, digest)| (key, Value::from(digest))).collect();
    pins.insert(version.to_string(), Value::from(digest));
    if let Some(parent) = file.parent() { fs::create_dir_all(parent)?; }
    let temporary = file.with_extension(format!("json.{}-{}.tmp", std::process::id(), token()));
    fs::write(&temporary, json!({"version": 1, "pins": pins}).to_string()).and_then(|()| fs::rename(&temporary, &file)).inspect_err(|_| { let _ = fs::remove_file(&temporary); })
}

/// 📤️ Publishes the verified local snapshot of `digest` to the store; returns `Ok(true)` when published, `Ok(false)` when the store already holds an intact copy.
pub fn publish(root: &Path, store: &Path, digest: &str, origin: &str) -> Result<bool, String> {
    let local = code_snapshot_directory(root, digest);
    if let Some(broken) = verify(&local) { return Err(format!("local snapshot: {broken}")); }
    let (base, target) = (store_directory(store), store_directory(store).join(digest));
    if verify(&target).is_none() { return Ok(false); }
    let seal = read_seal(&local).ok_or("local snapshot: no closed seal")?;
    let temporary = base.join(format!(".tmp-{origin}-{}", token()));
    let staged = fs::create_dir_all(&temporary).and_then(|()| copy_into(&temporary, &local.join("files"), &seal));
    if let Err(error) = staged { let _ = fs::remove_dir_all(&temporary); return Err(error.to_string().chars().take(256).collect()); }
    let aside = base.join(format!(".tmp-{origin}-{}-old", token()));
    let _ = fs::rename(&target, &aside);
    let renamed = fs::rename(&temporary, &target);
    let _ = fs::remove_dir_all(&aside);
    match renamed { Ok(()) => { let _ = pin_event_version(store, digest, EVENT_VERSION); Ok(true) } Err(error) => { let _ = fs::remove_dir_all(&temporary); if verify(&target).is_none() { Ok(false) } else { Err(error.to_string()) } } }
}

/// ✂️ Keeps the newest `keep` snapshots of a store and every digest in `protect`, removes the others and every unfinished `.tmp-` directory older than an hour; returns the removed digests.
pub fn prune_store(store: &Path, keep: usize, protect: &[String], now: u64) -> Vec<String> {
    let base = store_directory(store);
    let pinned: Vec<String> = event_pins(store).into_iter().map(|(_, digest)| digest).collect();
    let removed = list_store(store).into_iter().skip(keep).filter(|snapshot| !protect.contains(&snapshot.digest) && !pinned.contains(&snapshot.digest)).filter_map(|snapshot| fs::remove_dir_all(&snapshot.directory).ok().map(|()| snapshot.digest)).collect();
    for entry in fs::read_dir(&base).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with(".tmp-") && !name.starts_with("._") { continue; }
        let age = entry.metadata().and_then(|info| info.modified()).ok().and_then(|time| SystemTime::UNIX_EPOCH.checked_add(Duration::from_millis(now)).and_then(|at| at.duration_since(time).ok()));
        if age.is_some_and(|age| age > Duration::from_secs(3600)) { let _ = fs::remove_dir_all(entry.path()); }
    }
    removed
}
