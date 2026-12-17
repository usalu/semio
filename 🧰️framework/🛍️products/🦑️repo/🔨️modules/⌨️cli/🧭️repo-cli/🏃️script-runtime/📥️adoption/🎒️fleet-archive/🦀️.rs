//! 🎒️ Verifies, probes and publishes a pinned runtime archive.
use super::{Staging, allowed_path, bounded_file, cancellation, hex, invalid, publish, verify_peer, write_receipt};
use semio_framework_repo_cli_launcher_context as version;
use semio_framework_deflate::zip_archive::ZipArchive;
use semio_framework_hash::sha256_hex;
use serde_json::{Value, json};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// 🎛 Carries the validated ZIP extraction and executable probe inputs.
pub struct ArchiveRuntime<'a> {
    pub member: &'a str,
    pub maximum_bytes: u64,
    pub version: &'a str,
    pub probe: Vec<&'a str>,
}

/// 🏪 Resolves the local fleet archive store under the existing machine-state policy.
pub fn store(root: &Path, env: version::Environment<'_>) -> Option<PathBuf> {
    if env("SEMIO_FLEET_FETCH").as_deref() == Some("off") { return None; }
    if let Some(path) = env("SEMIO_FLEET_STORE_ROOT").filter(|path| !path.is_empty()) {
        let path = PathBuf::from(path);
        return path.is_absolute().then_some(path);
    }
    let path = machine_state::path(root, [".cache/f/machine.json"], env);
    let doc: Value = serde_json::from_slice(&bounded_file(&path, 1 << 20)?).ok()?;
    let path = PathBuf::from(doc["storeRoot"].as_str()?);
    path.is_absolute().then_some(path)
}

struct ArchivePin {
    archive: String,
    bytes: u64,
    member: String,
    maximum: u64,
}

fn read_verified(blob: &Path, pin: &ArchivePin) -> io::Result<Vec<u8>> {
    let source = bounded_file(blob, pin.bytes).ok_or_else(invalid)?;
    if source.len() as u64 != pin.bytes || sha256_hex(&source) != pin.archive { return Err(invalid()); }
    Ok(source)
}

fn decode(source: &[u8], pin: &ArchivePin) -> io::Result<Vec<u8>> {
    let reader = ZipArchive::parse(source).map_err(io::Error::other)?;
    let mut entries = reader.entries().iter().filter(|item| item.name == pin.member);
    let entry = entries.next().ok_or_else(invalid)?;
    if entries.next().is_some() { return Err(invalid()); }
    reader.read_entry(entry, usize::try_from(pin.maximum).map_err(io::Error::other)?).map_err(io::Error::other)
}

enum ArchiveUpdate {
    Verified,
    Finished(io::Result<Vec<u8>>),
}

enum ArchiveSource {
    Fleet(PathBuf),
    Download(Arc<Vec<u8>>),
}

fn receive_archive(source: ArchiveSource, pin: ArchivePin, cancelled: &mut impl FnMut() -> bool,
    progress: impl FnOnce()) -> io::Result<Vec<u8>> {
    let (sender, receiver) = mpsc::sync_channel(1);
    std::thread::Builder::new().name("repo-runtime-archive".into()).spawn(move || {
        let result = match source {
            ArchiveSource::Fleet(path) => read_verified(&path, &pin).map(Arc::new),
            ArchiveSource::Download(bytes) if bytes.len() as u64 == pin.bytes && sha256_hex(&bytes) == pin.archive => Ok(bytes),
            ArchiveSource::Download(_) => Err(invalid()),
        }.and_then(|bytes| {
            sender.send(ArchiveUpdate::Verified).map_err(io::Error::other)?;
            decode(&bytes, &pin)
        });
        let _ = sender.send(ArchiveUpdate::Finished(result));
    })?;
    let mut deadline = Instant::now() + Duration::from_secs(20);
    let mut progress = Some(progress);
    loop {
        cancellation(cancelled)?;
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() { return Err(io::ErrorKind::TimedOut.into()); }
        match receiver.recv_timeout(remaining.min(Duration::from_millis(100))) {
            Ok(ArchiveUpdate::Verified) => {
                if let Some(progress) = progress.take() { progress(); }
                deadline = Instant::now() + Duration::from_secs(90);
            }
            Ok(ArchiveUpdate::Finished(result)) => return result,
            Err(RecvTimeoutError::Disconnected) => return Err(invalid()),
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

#[derive(Debug)]
struct ProbeFailure(String);

impl std::fmt::Display for ProbeFailure {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { out.write_str(&self.0) }
}

impl std::error::Error for ProbeFailure {}

/// 🔍 Returns the version reported by a failing executable probe.
pub fn failed_probe(error: &io::Error) -> Option<&str> {
    Some(&error.get_ref()?.downcast_ref::<ProbeFailure>()?.0)
}

fn probe(executable: &Path, version: &str, args: &[&str], cancelled: &mut impl FnMut() -> bool) -> io::Result<()> {
    let capture = executable.with_file_name(".probe-output");
    if !allowed_path(&capture) { return Err(invalid()); }
    let file = OpenOptions::new().write(true).create_new(true).open(&capture)?;
    let mut command = Command::new(executable);
    command.args(args).stdin(Stdio::null()).stdout(file).stderr(Stdio::null());
    #[cfg(windows)]
    let (mut child, _job) = {
        use semio_framework_process_owned_child::windows_child::{ChildJob, configure_console};
        configure_console(&mut command);
        ChildJob::spawn(&mut command, false)?
    };
    #[cfg(unix)]
    let mut child = command.spawn()?;
    drop(command);

    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let ready = cancellation(cancelled).and_then(|_| child.try_wait());
        match ready {
            Ok(Some(status)) => {
                if !status.success() { return Err(io::Error::other(status.to_string())); }
                let output = bounded_file(&capture, 1024).ok_or_else(invalid)?;
                fs::remove_file(&capture)?;
                let actual = String::from_utf8_lossy(&output);
                return if actual.trim() == version { Ok(()) } else { Err(io::Error::other(actual.trim().to_owned())) };
            }
            Ok(None) if Instant::now() < deadline && fs::metadata(&capture).is_ok_and(|facts| facts.len() <= 1024) => {
                std::thread::sleep(Duration::from_millis(25));
            }
            result => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(result.err().unwrap_or_else(|| io::ErrorKind::TimedOut.into()));
            }
        }
    }
}

/// 📥 Installs the pinned archive from the fleet store.
pub fn acquire(
    store: &Path, pin: &version::RuntimeStores<'_>, name: &str, runtime: &ArchiveRuntime<'_>,
    cancelled: impl FnMut() -> bool, progress: impl FnOnce(),
) -> io::Result<PathBuf> {
    if !store.is_absolute() || !hex(pin.archive, 64) { return Err(invalid()); }
    let path = store.join("v1/fleet/fetch").join(&pin.archive[..2]).join(pin.archive);
    if !allowed_path(&path) { return Err(invalid()); }
    install(ArchiveSource::Fleet(path), pin, name, runtime, cancelled, progress)
}

/// 📤️ Shares an already-verified download through the existing content-addressed fleet tier.
/// 🌱 Retains verified archive bytes in the fleet store.
pub fn seed(store: &Path, digest: &str, archive: Arc<Vec<u8>>,
    cancelled: &mut impl FnMut() -> bool) {
    if !store.is_absolute() || !hex(digest, 64) { return; }
    let directory = store.join("v1/fleet/fetch").join(&digest[..2]);
    let target = directory.join(digest);
    let sample = directory.join(".prepare-0123456789abcdef/archive");
    if !allowed_path(&target) || !allowed_path(&sample) { return; }
    let (sender, receiver) = mpsc::sync_channel(1);
    let task = move || -> io::Result<()> {
        if target.symlink_metadata().is_ok() { return Ok(()); }
        let stage = Staging::create(&directory)?;
        let staged = stage.0.join("archive");
        let mut file = OpenOptions::new().write(true).create_new(true).open(&staged)?;
        file.write_all(&archive)?;
        file.sync_all()?;
        drop(file);
        fs::hard_link(staged, target)
    };
    if std::thread::Builder::new().name("repo-runtime-fleet-publish".into()).spawn(move || {
        let _ = sender.send(task());
    }).is_err() { return; }
    let deadline = Instant::now() + Duration::from_secs(60);
    while !cancelled() && Instant::now() < deadline {
        if !matches!(receiver.recv_timeout(Duration::from_millis(100)), Err(RecvTimeoutError::Timeout)) { break; }
    }
}

/// 💽 Installs already downloaded and verified archive bytes.
pub fn install_download(
    archive: Arc<Vec<u8>>, pin: &version::RuntimeStores<'_>, name: &str, runtime: &ArchiveRuntime<'_>,
    cancelled: impl FnMut() -> bool,
) -> io::Result<PathBuf> {
    install(ArchiveSource::Download(archive), pin, name, runtime, cancelled, || {})
}

fn install(
    source: ArchiveSource, pin: &version::RuntimeStores<'_>, name: &str, runtime: &ArchiveRuntime<'_>,
    mut cancelled: impl FnMut() -> bool, progress: impl FnOnce(),
) -> io::Result<PathBuf> {
    let executable = pin.executable;
    let archive_name = pin.distribution["archive"].as_str().ok_or_else(invalid)?;
    let stem = archive_name.strip_suffix(".zip").ok_or_else(invalid)?;
    let maximum = runtime.maximum_bytes;
    let args = &runtime.probe;
    let runtime_version = runtime.version;
    let bytes = pin.distribution["bytes"].as_u64().ok_or_else(invalid)?;
    if !hex(pin.archive, 64) || !pin.user.is_absolute()
        || !(1..=1 << 30).contains(&maximum)
        || !(1..=1 << 30).contains(&bytes)
        || Path::new(executable).file_name().is_none_or(|name| name != executable) { return Err(invalid()); }
    let member = runtime.member.replace("{stem}", stem).replace("{executable}", executable);
    let parent = pin.user.parent().ok_or_else(invalid)?;
    let output = pin.user.join(executable);
    let example_staging = parent.join(".prepare-0123456789abcdef");
    if [&output, &example_staging.join(executable), &example_staging.join(super::RECEIPT)]
        .iter().any(|entry| !allowed_path(entry)) { return Err(invalid()); }
    if fs::symlink_metadata(&pin.user).is_ok() { return verify_peer(&pin.user, executable, pin.archive, maximum, &mut cancelled); }
    let payload = receive_archive(source, ArchivePin { archive: pin.archive.into(), bytes, member, maximum }, &mut cancelled, progress)?;
    if payload.is_empty() { return Err(invalid()); }

    let staging = Staging::create(parent)?;
    let image = staging.0.join(executable);
    let mut created = OpenOptions::new().write(true).create_new(true).open(&image)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        created.set_permissions(fs::Permissions::from_mode(0o755))?;
    }
    for chunk in payload.chunks(128 << 10) {
        cancellation(&mut cancelled)?;
        created.write_all(chunk)?;
    }
    created.sync_all()?;
    drop(created);
    probe(&image, runtime_version, args, &mut cancelled).map_err(|error| {
        if error.kind() == io::ErrorKind::Interrupted { error } else { io::Error::other(ProbeFailure(error.to_string())) }
    })?;
    let receipt = json!({"archive":pin.archive,"executable":sha256_hex(&payload),"bytes":payload.len(),"runtime":name,"version":runtime_version});
    write_receipt(&staging.0, receipt.to_string().as_bytes())?;
    publish(staging, &pin.user, output, executable, pin.archive, maximum, &mut cancelled)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
