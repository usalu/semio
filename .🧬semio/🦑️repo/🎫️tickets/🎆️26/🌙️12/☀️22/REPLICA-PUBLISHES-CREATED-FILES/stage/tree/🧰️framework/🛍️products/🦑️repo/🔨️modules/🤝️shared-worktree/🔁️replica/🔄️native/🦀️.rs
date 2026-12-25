//! 🔄️ The native daemon binary of a machine: `<entry>/native/repo` with the digest of the code it was built from in `<entry>/native/repo.digest`. A new binary is staged atomically (copied beside the old one, checked, renamed over it), fetched from the sealed code snapshot of the store (`bin/repo-<os>-<arch>`, verified by its seal) or built with the toolchain of the machine (`native/build.json`).
//! @see ./🧬️schema/🔣️.json

use semio_framework_hash::sha256_hex;
use semio_framework_replica_supervisor::code;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{fs, io, path::{Path, PathBuf}, process::{Command, Stdio}, sync::LazyLock, thread, time::{Duration, Instant}};

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("native schema"));

fn layout(key: &str) -> String { ROOT["definitions"]["Layout"]["const"][key].as_str().expect("native layout").to_owned() }

/// 🧭️ The name of a target in a snapshot: `<os>-<arch>` with the operating system as `darwin`, `win32` or `linux`.
pub fn target_of(os: &str, arch: &str) -> String { format!("{os}-{arch}") }

/// 🧭️ The target of this machine.
pub fn target() -> String {
    let os = if cfg!(target_os = "macos") { "darwin" } else if cfg!(windows) { "win32" } else { "linux" };
    target_of(os, std::env::consts::ARCH)
}

/// 📦️ The path of the binary inside a snapshot for a target.
pub fn snapshot_name(target: &str) -> String { format!("{}{target}{}", layout("snapshotPrefix"), if target.starts_with("win32") { ".exe" } else { "" }) }

/// 📂️ The directory of the native binary below the entry directory.
pub fn directory(entry: &Path) -> PathBuf { entry.join(layout("directory")) }

/// 🦀️ The path of the installed binary.
pub fn binary(entry: &Path) -> PathBuf { directory(entry).join(binary_name()) }

fn digest_file(entry: &Path) -> PathBuf { directory(entry).join(layout("digest")) }

fn is_digest(text: &str) -> bool { text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

/// 🔏️ The digest of the code the installed binary was built from.
pub fn installed_digest(entry: &Path) -> Option<String> { fs::read_to_string(digest_file(entry)).ok().map(|text| text.trim().to_owned()).filter(|text| is_digest(text)) }

/// 🚪️ Whether the running executable is the installed binary of an entry directory.
pub fn is_installed(entry: &Path, exe: &Path) -> bool { match (fs::canonicalize(binary(entry)), fs::canonicalize(exe)) { (Ok(left), Ok(right)) => left == right, _ => false } }

fn token() -> String { format!("{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos())) }

#[cfg(unix)]
fn mark(path: &Path) -> io::Result<()> { use std::os::unix::fs::PermissionsExt; fs::set_permissions(path, fs::Permissions::from_mode(0o755)) }
#[cfg(not(unix))]
fn mark(_: &Path) -> io::Result<()> { Ok(()) }

fn write_atomic(file: &Path, text: &str) -> io::Result<()> {
    let temporary = file.with_extension(format!("{}.tmp", token()));
    fs::write(&temporary, text)?;
    fs::rename(&temporary, file).inspect_err(|_| { let _ = fs::remove_file(&temporary); })
}

/// 🚚️ Stages `source` as the binary built from the code `digest`: it is copied next to the installed binary, `check` must accept the copy, then the copy replaces the binary by a rename (the old one is moved aside first where the operating system cannot replace a running file) and the digest file follows. A failing copy or check leaves the installed binary and digest untouched.
pub fn stage(entry: &Path, source: &Path, digest: &str, check: &dyn Fn(&Path) -> Result<(), String>) -> Result<(), String> {
    if !is_digest(digest) { return Err("the digest is not a sha256".to_owned()); }
    let (base, name) = (directory(entry), token());
    fs::create_dir_all(&base).map_err(|error| error.to_string())?;
    let fresh = base.join(format!(".repo.{name}.new"));
    let cleanup = |error: String| { let _ = fs::remove_file(&fresh); error };
    fs::copy(source, &fresh).map_err(|error| cleanup(format!("copy: {error}")))?;
    mark(&fresh).map_err(|error| cleanup(format!("mark: {error}")))?;
    check(&fresh).map_err(cleanup)?;
    let target = binary(entry);
    if cfg!(windows) && target.exists() { let _ = fs::rename(&target, base.join(format!(".repo.{name}.old"))); }
    fs::rename(&fresh, &target).map_err(|error| cleanup(format!("install: {error}")))?;
    write_atomic(&digest_file(entry), digest).map_err(|error| format!("digest: {error}"))?;
    for old in fs::read_dir(&base).into_iter().flatten().flatten() { if old.file_name().to_string_lossy().ends_with(".old") { let _ = fs::remove_file(old.path()); } }
    Ok(())
}

/// 🛒️ The binary of a sealed snapshot of the store for the code `digest` and this target, when the snapshot is intact (seal closed, every hash right) and holds it.
pub fn offered(store: &Path, digest: &str) -> Option<PathBuf> {
    if !is_digest(digest) { return None; }
    let snapshot = code::store_directory(store).join(digest);
    if code::verify(&snapshot).is_some() { return None; }
    let file = snapshot_name(&target()).split('/').fold(snapshot.join("files"), |base, part| base.join(part));
    file.is_file().then_some(file)
}

/// 🔏️ Whether a native binary with the sha256 `binary` is the binary of this target in a sealed snapshot of the store: a binary built on the machine, or one the store never sealed, is not, and a daemon that runs it only receives. The snapshot of the embedded source digest is asked first; an error means that nobody can say.
pub fn sealed(store: &Path, binary: &str) -> io::Result<bool> { code::store_holds(store, embedded_digest().as_deref(), &snapshot_name(&target()), binary) }

/// 🛒️ Fetches the offer of the store for `digest` and stages it; the error says whether the offer is missing (`Err(None)`) or failed (`Err(Some(reason))`).
pub fn fetch(entry: &Path, store: &Path, digest: &str, check: &dyn Fn(&Path) -> Result<(), String>) -> Result<(), Option<String>> {
    let source = offered(store, digest).ok_or(None)?;
    stage(entry, &source, digest, check).map_err(Some)
}

/// 🏗️ How this machine builds the binary: `native/build.json` (a `Build` definition), when the machine has chosen to build.
pub fn builder(entry: &Path) -> Option<Value> {
    let text = fs::read_to_string(directory(entry).join(layout("build"))).ok()?;
    let mut root = ROOT.clone();
    root["$ref"] = json!("#/definitions/Build");
    OwnedJsonSchemaValidator::compile(&root.to_string()).ok()?.validate_json(&text).ok()?;
    serde_json::from_str(&text).ok()
}

/// 🏗️ Builds the binary with the command of `build.json` in `worktree`, its output going to `native/build.log`; returns the path of the built file. `cancelled` is polled while the command runs.
pub fn build(entry: &Path, worktree: &Path, cancelled: &dyn Fn() -> bool) -> Result<PathBuf, String> {
    let spec = builder(entry).ok_or("no build.json")?;
    let words: Vec<String> = spec["command"].as_array().into_iter().flatten().filter_map(|word| word.as_str().map(str::to_owned)).collect();
    let (program, arguments) = words.split_first().ok_or("empty command")?;
    fs::create_dir_all(directory(entry)).map_err(|error| error.to_string())?;
    let log = fs::File::create(directory(entry).join(layout("log"))).map_err(|error| error.to_string())?;
    let mut child = Command::new(program).args(arguments).current_dir(worktree).env("SEMIO_NATIVE_SOURCE", worktree).stdin(Stdio::null()).stdout(log.try_clone().map_err(|error| error.to_string())?).stderr(log).spawn().map_err(|error| format!("build could not start: {error}"))?;
    let (started, limit) = (Instant::now(), Duration::from_secs(spec["timeoutSeconds"].as_u64().unwrap_or(7200)));
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(status)) => return Err(format!("build failed with {status}")),
            Ok(None) => {}
            Err(error) => return Err(format!("build lost: {error}")),
        }
        if cancelled() || started.elapsed() >= limit { let _ = child.kill(); let _ = child.wait(); return Err(if cancelled() { "build cancelled".to_owned() } else { format!("build timed out after {} s", limit.as_secs()) }); }
        thread::sleep(Duration::from_millis(200));
    }
    let output = spec["output"].as_str().unwrap_or_default().split('/').fold(worktree.to_owned(), |base, part| base.join(part));
    output.is_file().then_some(output).ok_or_else(|| "the build produced no binary".to_owned())
}

fn binary_name() -> String { layout(if cfg!(windows) { "binaryWindows" } else { "binary" }) }

/// 🎚️ A number of the publication policy of the schema (`upgradeAfterMilliseconds`, `upgradeEveryMilliseconds`, …).
pub fn policy(key: &str) -> u64 { policy_number(key) }

fn policy_number(key: &str) -> u64 { ROOT["definitions"]["Publication"]["const"][key].as_u64().expect("native publication policy") }

fn policy_text(key: &str) -> String { ROOT["definitions"]["Publication"]["const"][key].as_str().expect("native publication policy").to_owned() }

/// 🔏️ The digest of the sources the running binary was built from (`native_digest` of the cut it was compiled in), `None` for a build that did not embed one (every build but the release build of an install).
pub fn embedded_digest() -> Option<String> { Some(include_str!(concat!(env!("OUT_DIR"), "/native-digest.txt"))).filter(|text| is_digest(text)).map(str::to_owned) }

#[path = "📤️publication/🦀️.rs"]
mod publication;
pub use publication::{bootstrap_entry, installed, kept, publish, publish_bootstrap, records, source_digests, upgrade, upgrade_from_store, upgrade_hold, promote, promote_running, promotion_due, promotion_holds, promotion_proof, rebaseline_age, withdraw, withdrawal_holds, Hold, Installed, Record, Release, Upgrade};

/// 🔏️ The sha256 of a file, for the digest of a binary beside its seal.
pub fn file_digest(path: &Path) -> io::Result<String> { Ok(sha256_hex(&fs::read(path)?)) }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
