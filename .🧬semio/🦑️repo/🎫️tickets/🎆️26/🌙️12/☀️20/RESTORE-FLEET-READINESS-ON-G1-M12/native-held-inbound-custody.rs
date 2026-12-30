//! 🧳️ Ticket-only proposed local custody handoff; requires review and integration.
use semio_framework_replica_boundary::hash::hash_file_checked;
use semio_framework_replica_journal::blob::barrier;
use serde_json::{json, Value};
use std::{fs, io::{self, Read, Write}, path::{Component, Path, PathBuf}, sync::atomic::{AtomicU64, Ordering}, time::{SystemTime, UNIX_EPOCH}};

static SERIAL: AtomicU64 = AtomicU64::new(0);

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Intent { version: u64, path: String, #[serde(rename="peerHlc")] peer_hlc: String, #[serde(rename="peerSha256")] peer_sha256: String, #[serde(rename="peerBytes")] peer_bytes: u64 }
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct InstallPhase { version: u64, installed: bool }
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RestorePhase { version: u64, restored: bool }

fn small(path: &Path) -> io::Result<Vec<u8>> {
    if !fs::symlink_metadata(path)?.file_type().is_file() { return Err(invalid("invalid custody record")); }
    let mut bytes=Vec::new();fs::File::open(path)?.take(4097).read_to_end(&mut bytes)?;
    if bytes.len()>4096 { return Err(invalid("oversized custody record")); } Ok(bytes)
}
fn read_intent(path: &Path) -> io::Result<Intent> {
    let intent:Intent=serde_json::from_slice(&small(path)?).map_err(|_| invalid("invalid custody intent"))?;
    if intent.version!=1 || !safe_relative(Path::new(&intent.path)) || intent.peer_hlc.is_empty() || intent.peer_sha256.len()!=64 || !intent.peer_sha256.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()) { return Err(invalid("invalid custody intent")); }
    let _=intent.peer_bytes;Ok(intent)
}

#[derive(Debug, Eq, PartialEq)]
pub enum Installed { Installed(PathBuf), TargetExists(PathBuf) }

fn invalid(message: &str) -> io::Error { io::Error::other(message) }
fn safe_relative(path: &Path) -> bool { !path.as_os_str().is_empty() && path.components().all(|part| matches!(part, Component::Normal(_))) }
fn checked(path: &Path) -> io::Result<(String, u64)> {
    hash_file_checked(path, &|| false, &mut |_, _| {}).map_err(|error| invalid(&format!("custody hash: {error:?}")))?.ok_or_else(|| invalid("custody file changed"))
}
fn phase(dir: &Path, name: &str, value: &Value) -> io::Result<()> {
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(dir.join(name))?;
    file.write_all(value.to_string().as_bytes())?;
    file.sync_all()?;
    barrier(dir)
}

/// 🔐️ Retains the displaced inode and a verified local snapshot before a create-only install.
/// The caller must enforce one replica owner and a trusted, same-volume worktree/cache layout.
pub fn retain_and_install(root: &Path, relative: &Path, staged: &Path, peer_sha: &str, peer_bytes: u64, peer_hlc: &str) -> io::Result<Installed> {
    retain_and_install_with(root, relative, staged, peer_sha, peer_bytes, peer_hlc, &mut |_, _| Ok(()))
}

/// 🧪️ Runs the handoff with a test-only phase observer for crash and race injection.
pub fn retain_and_install_with(root: &Path, relative: &Path, staged: &Path, peer_sha: &str, peer_bytes: u64, peer_hlc: &str, hook: &mut dyn FnMut(&str, &Path) -> io::Result<()>) -> io::Result<Installed> {
    if !cfg!(unix) { return Err(invalid("custody handoff unsupported on this platform")); }
    if !safe_relative(relative) || relative.to_str().is_none() || peer_sha.len()!=64 || !peer_sha.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()) || peer_hlc.is_empty() { return Err(invalid("invalid custody input")); }
    let tmp = fs::canonicalize(root.join(".cache").join("f").join("tmp"))?;
    let stage = fs::canonicalize(staged)?;
    if !stage.starts_with(&tmp) || !fs::symlink_metadata(staged)?.file_type().is_file() { return Err(invalid("untrusted stage")); }
    if checked(&stage)? != (peer_sha.to_owned(), peer_bytes) { return Err(invalid("invalid peer stage")); }
    let target = root.join(relative);
    if !fs::symlink_metadata(&target)?.file_type().is_file() { return Err(invalid("unsupported local intent")); }
    let parent = target.parent().ok_or_else(|| invalid("target parent"))?;
    let base = root.join(".cache").join("f").join("held-inbound-custody");
    fs::create_dir_all(&base)?;
    barrier(base.parent().ok_or_else(|| invalid("custody parent"))?)?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let op = base.join(format!("{}-{nonce}-{}", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir(&op)?;barrier(&base)?;
    phase(&op, "00-intent.json", &json!({"version":1,"path":relative.to_string_lossy(),"peerHlc":peer_hlc,"peerSha256":peer_sha,"peerBytes":peer_bytes}))?;
    hook("intent", &op)?;
    let displaced = op.join("displaced");
    fs::rename(&target, &displaced)?;
    barrier(parent)?;barrier(&op)?;hook("displaced", &op)?;
    if !fs::symlink_metadata(&displaced)?.file_type().is_file() { return Err(invalid("displaced intent unsupported; retained")); }
    let before = checked(&displaced)?;
    let temporary = op.join("snapshot.tmp");
    fs::copy(&displaced, &temporary)?;
    fs::File::open(&temporary)?.sync_all()?;
    if checked(&temporary)? != before || checked(&displaced)? != before { return Err(invalid("displaced file changed; retained")); }
    let snapshot = op.join(&before.0);
    fs::hard_link(&temporary, &snapshot)?;barrier(&op)?;
    fs::remove_file(&temporary)?;barrier(&op)?;
    phase(&op, "10-custody.json", &json!({"version":1,"localSha256":before.0,"localBytes":before.1,"displaced":"displaced"}))?;
    hook("custody", &op)?;
    match fs::hard_link(&stage, &target) {
        Ok(()) => { barrier(parent)?;hook("installed", &op)?;fs::remove_file(&stage)?;barrier(&tmp)?;phase(&op, "20-installed.json", &json!({"version":1,"installed":true}))?;Ok(Installed::Installed(op)) }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(Installed::TargetExists(op)),
        Err(error) => Err(error),
    }
}

/// 🛟️ Restores a retained regular inode only when the original path is absent, never replacing a new file.
/// The caller validates the operation journal and supplies the same relative path as its intent.
pub fn recover_if_absent(root: &Path, relative: &Path, op: &Path) -> io::Result<bool> {
    if !safe_relative(relative) { return Err(invalid("invalid recovery path")); }
    let base = fs::canonicalize(root.join(".cache").join("f").join("held-inbound-custody"))?;
    let operation = fs::canonicalize(op)?;
    if operation.parent()!=Some(base.as_path()) { return Err(invalid("invalid custody operation")); }
    let record=read_intent(&operation.join("00-intent.json"))?;
    if Some(record.path.as_str())!=relative.to_str() { return Err(invalid("custody intent mismatch")); }
    let displaced = operation.join("displaced");
    if !fs::symlink_metadata(&displaced)?.file_type().is_file() { return Err(invalid("unsupported retained intent")); }
    let target = root.join(relative);
    match fs::hard_link(&displaced, &target) {
        Ok(()) => { barrier(target.parent().ok_or_else(|| invalid("target parent"))?)?;Ok(true) }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error),
    }
}

/// 🚧️ Replays incomplete local operations conservatively before any later inbound apply.
/// An existing target, damaged journal or unsupported inode requires operator recovery.
pub fn recover_pending(root: &Path) -> io::Result<()> {
    let base = root.join(".cache").join("f").join("held-inbound-custody");
    if !cfg!(unix) && base.exists() { return Err(invalid("custody recovery unsupported on this platform")); }
    let entries = match fs::read_dir(&base) { Ok(entries) => entries, Err(error) if error.kind()==io::ErrorKind::NotFound => return Ok(()), Err(error) => return Err(error) };
    for entry in entries {
        let entry=entry?;
        if !entry.file_type()?.is_dir() { return Err(invalid("unknown custody entry")); }
        let op=entry.path();
        let installed=op.join("20-installed.json");
        match small(&installed) {
            Ok(bytes) => { let value:InstallPhase=serde_json::from_slice(&bytes).map_err(|_| invalid("invalid custody phase"))?;if value.version!=1 || !value.installed { return Err(invalid("invalid custody phase")); }continue; }
            Err(error) if error.kind()==io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let restored=op.join("30-restored.json");
        match small(&restored) {
            Ok(bytes) => { let value:RestorePhase=serde_json::from_slice(&bytes).map_err(|_| invalid("invalid custody phase"))?;if value.version!=1 || !value.restored { return Err(invalid("invalid custody phase")); }continue; }
            Err(error) if error.kind()==io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let record=read_intent(&op.join("00-intent.json"))?;
        let relative=Path::new(&record.path);
        if !recover_if_absent(root,relative,&op)? { return Err(invalid("custody target exists; review required")); }
        phase(&op,"30-restored.json",&json!({"version":1,"restored":true}))?;
    }
    Ok(())
}
