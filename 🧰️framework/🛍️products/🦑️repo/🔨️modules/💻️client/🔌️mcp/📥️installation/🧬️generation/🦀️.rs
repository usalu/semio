//! 🧬️ Stages and selects an immutable repository installation.

#[cfg(unix)]
#[path = "../../../../../../../🔨️modules/📁️filesystem/🛡️durability/📂️open/🦀️.rs"]
mod posix_open;

use semio_framework_hash::{sha256_hex, Sha256};
use serde_json::{json, Value};
use std::collections::hash_map::RandomState;
use std::fs::{self, File, Metadata, OpenOptions, TryLockError};
use std::hash::BuildHasher;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("installation schema"));
static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🧬️generation.json")).expect("generation schema"));

#[path = "🔀️rename/🦀️.rs"]
mod rename;

#[cfg(unix)]
#[path = "📋️profiles/🦀️.rs"]
mod profiles;

#[cfg(any(windows,test))]
#[path = "🪟️path/🦀️.rs"]
mod windows_path;

#[path = "🚪️dispatch/🦀️.rs"]
mod dispatch;

#[path = "🧹️retirement/🦀️.rs"]
mod retirement;
pub use retirement::{hold_running_generation, running_executables, Hold, Reason, Retirement};
pub use dispatch::{
    active_installation, dispatch_installed, installation_root, installed_entry, publish_invocation,
    InstalledDispatch, InstalledInvocation,
};

const RELEASE_SCHEMA: &str = include_str!("../../🔨️build/📦️release/🔣️.json");
static RELEASE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(RELEASE_SCHEMA).expect("release source schema"));
static RELEASE_VALIDATOR: LazyLock<semio_framework_schema_validator::OwnedJsonSchemaValidator> = LazyLock::new(||
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(RELEASE_SCHEMA).expect("release source schema"));

fn release_policy() -> &'static Value { &RELEASE["definitions"]["publication"]["const"] }
fn release_filename() -> &'static str { release_policy()["filename"].as_str().unwrap() }

static LAYOUT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧬️schema/📍️install-layout.json")).expect("installation layout"));
fn layout_policy() -> &'static Value { &LAYOUT }
fn policy() -> &'static Value { &POLICY["$defs"]["Protocol"]["const"] }
fn contract() -> &'static Value { &SCHEMA["$defs"]["Protocol"]["const"] }
fn name(key: &str) -> &'static str { contract()[key].as_str().unwrap() }
fn refused(message: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, message) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Platform { Darwin, Linux, Windows }

impl Platform {
    pub fn host() -> Self {
        if cfg!(windows) { Self::Windows } else if cfg!(target_os = "macos") { Self::Darwin } else { Self::Linux }
    }

    fn text(self) -> &'static str {
        match self { Self::Darwin => "darwin", Self::Linux => "linux", Self::Windows => "win32" }
    }

    fn filename(self) -> String {
        format!("{}{}", layout_policy()["binaryName"].as_str().unwrap(), if self == Self::Windows { layout_policy()["windowsExecutableSuffix"].as_str().unwrap() } else { "" })
    }

    fn binary(self, header: &[u8]) -> bool {
        match self {
            Self::Linux => header.starts_with(b"\x7fELF"),
            Self::Windows => header.starts_with(b"MZ"),
            Self::Darwin => matches!(header.get(..4), Some([0xcf,0xfa,0xed,0xfe] | [0xce,0xfa,0xed,0xfe] |
                [0xfe,0xed,0xfa,0xcf] | [0xfe,0xed,0xfa,0xce] | [0xca,0xfe,0xba,0xbe] | [0xbe,0xba,0xfe,0xca] |
                [0xca,0xfe,0xba,0xbf] | [0xbf,0xba,0xfe,0xca])),
        }
    }
}

/// 📦️ The source pair and hashes recorded by the authorized installer.
pub struct InstallSource<'a> {
    pub frontend: &'a Path,
    pub frontend_digest: &'a str,
    pub release_digest: Option<&'a str>,
    pub mode: &'a str,
}

/// 📶️ Bounds cancellation between staging chunks and before activation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Progress { Waiting, Frontend(u64), Staged, Activating, Profiles }

/// 📌️ The two physical paths and provenance read from one committed selection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Generation {
    pub id: String,
    pub frontend: PathBuf,
    pub frontend_digest: String,
    pub release_digest: Option<String>,
    pub source: PathBuf,
    pub mode: String,
    dispatcher: Option<ReleaseDispatcher>,
}

impl Generation {
    fn dispatch_digest(&self) -> &str {
        self.dispatcher.as_ref().map_or(&self.frontend_digest, |artifact| &artifact.digest)
    }

    fn dispatch_binary(&self) -> PathBuf {
        self.dispatcher.as_ref().map_or_else(|| self.frontend.clone(), |artifact| self.frontend.with_file_name(&artifact.name))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ReleaseDispatcher { name: String, digest: String, bytes: u64 }

impl ReleaseDispatcher {
    fn inspect(&self, source: &Path, output: Option<File>, platform: Platform, check: &mut impl FnMut(Progress) -> io::Result<()>) -> io::Result<()> {
        let path = source.with_file_name(&self.name);
        let size = inspect_binary(&path, output, platform, &self.digest, &mut |bytes| check(Progress::Frontend(bytes)))?;
        if size != self.bytes { return Err(refused("Release source receipt does not bind dispatcher extent")); }
        Ok(())
    }
}

struct ReleaseEvidence { bytes: Vec<u8>, dispatcher: Option<ReleaseDispatcher> }

/// 🗄️ A generation store under the physical per-user installation root.
pub struct Store { root: PathBuf, platform: Platform }

fn digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn mode(value: &str) -> bool { matches!(value, "prototype" | "release") }

fn path_bound(path: &Path) -> bool {
    path.to_str().is_some_and(|path| path.encode_utf16().count() as u64 <= policy()["maximumPathLength"].as_u64().unwrap()
        && !path.contains(['\n','\r','\0']))
}

fn directory(path: &Path) -> io::Result<()> {
    let file = fs::symlink_metadata(path)?;
    if file.is_dir() && ordinary(&file) { Ok(()) } else { Err(refused("Physical installation directory required")) }
}

fn ordinary(metadata: &Metadata) -> bool {
    if metadata.is_symlink() { return false; }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 { return false; }
    }
    true
}

fn open_path(path: &Path, write: bool) -> io::Result<File> {
    let before = fs::symlink_metadata(path)?;
    if !before.is_file() || !ordinary(&before) { return Err(refused("Physical installation file required")); }
    let mut options = OpenOptions::new();
    options.read(true).write(write);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(posix_open::physical_flags(false, true));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000);
    }
    let opened = options.open(path)?;
    let metadata = opened.metadata()?;
    if !metadata.is_file() || !ordinary(&metadata) { return Err(refused("Physical installation descriptor required")); }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.nlink() != 1 && write { return Err(refused("Independent installer lock required")); }
    }
    Ok(opened)
}

fn create_file(path: &Path, executable: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(if executable { 0o755 } else { 0o600 });
    }
    #[cfg(not(unix))]
    let _ = executable;
    options.open(path)
}

fn read_record(path: &Path) -> io::Result<Value> {
    let file = open_path(path, false)?;
    let size = contract()["maximumRecordBytes"].as_u64().unwrap();
    let mut text = Vec::new();
    file.take(size + 1).read_to_end(&mut text)?;
    if text.len() as u64 > size { return Err(refused("Bounded installation record required")); }
    serde_json::from_slice(&text).map_err(|_| refused("Closed installation record required"))
}

fn write_record(path: &Path, value: &Value) -> io::Result<()> {
    write_record_file(create_file(path, false)?, value)
}

fn write_record_file(mut file: File, value: &Value) -> io::Result<()> {
    serde_json::to_writer(&mut file, value)?;
    file.write_all(b"\n")?;
    file.sync_all()
}

fn validate_keys(value: &Value, definition: &str) -> bool {
    let required = SCHEMA["$defs"][definition]["required"].as_array().unwrap();
    value.as_object().is_some_and(|object| object.len() == required.len()
        && required.iter().all(|field| object.contains_key(field.as_str().unwrap()))) && value["version"] == contract()["version"]
}

/// 🗑️ Whether an error means the entry is absent or not in the current format, never an I/O failure.
pub(crate) fn unreadable(error: &io::Error) -> bool { matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::InvalidData) }

fn sync_dir(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    { File::open(path)?.sync_all() }
    #[cfg(not(unix))]
    { let _ = path; Ok(()) }
}

fn inspect_binary(source: &Path, mut output: Option<File>, platform: Platform, expected: &str,
    report: &mut impl FnMut(u64) -> io::Result<()>) -> io::Result<u64> {
    let mut input = open_path(source, false)?;
    let before = input.metadata()?;
    if before.len() < 4 || before.len() > policy()["maximumBinaryBytes"].as_u64().unwrap() {
        return Err(refused("Bounded native executable required"));
    }
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 1 << 20];
    let mut total = 0u64;
    while total < before.len() {
        let requested = (before.len() - total).min(buffer.len() as u64) as usize;
        input.read_exact(&mut buffer[..requested])?;
        if total == 0 && !platform.binary(&buffer[..requested]) { return Err(refused("Actual platform native executable required")); }
        hash.update(&buffer[..requested]);
        if let Some(file) = output.as_mut() { file.write_all(&buffer[..requested])?; }
        total += requested as u64;
        report(total)?;
    }
    let after = input.metadata()?;
    if input.read(&mut buffer[..1])? != 0 || before.len() != after.len() || before.modified()? != after.modified()? ||
        hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect::<String>() != expected {
        return Err(refused("Original native executable digest required"));
    }
    if let Some(file) = output { file.sync_all()?; }
    Ok(total)
}

fn generation(platform: Platform, frontend: &str) -> String {
    sha256_hex(format!("{}\0{}\0{frontend}", name("domain"), platform.text()).as_bytes())
}

fn release_generation(platform: Platform, frontend: &str, receipt: &str) -> String {
    sha256_hex(format!("{}\0{}\0{frontend}\0{receipt}", name("releaseDomain"), platform.text()).as_bytes())
}

/// 🧾️ The refusal of a release source receipt that is not closed: it names the receipt file and its state in English and German, of the kind `NotFound` when the file is absent and `InvalidData` otherwise, so a replaceable installation treats both as unreadable.
fn receipt_state(path: &Path, kind: io::ErrorKind, english: &str, german: &str) -> io::Error {
    let file = path.display();
    io::Error::new(kind, format!("Closed release source receipt required; {file} {english} / Geschlossener Release-Quellnachweis erforderlich; {file} {german}"))
}

fn release_evidence(path: &Path, platform: Platform, frontend: &str, size: u64, expected: &str) -> io::Result<ReleaseEvidence> {
    let file = open_path(path, false).map_err(|error| if error.kind() == io::ErrorKind::NotFound {
        receipt_state(path, io::ErrorKind::NotFound, "is missing", "fehlt")
    } else { error })?;
    let length = file.metadata()?.len();
    let maximum = release_policy()["maximumReceiptBytes"].as_u64().unwrap();
    let invalid = |english: &str, german: &str| receipt_state(path, io::ErrorKind::InvalidData, english, german);
    if length > maximum {
        return Err(invalid(&format!("holds {length} bytes, more than the bound of {maximum}"), &format!("enthält {length} Bytes, mehr als die Grenze von {maximum}")));
    }
    let mut bytes = Vec::with_capacity(length as usize);
    file.take(maximum + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 != length {
        return Err(invalid("is torn, its length changed while it was read", "ist abgerissen, seine Länge änderte sich beim Lesen"));
    }
    if sha256_hex(&bytes) != expected {
        return Err(invalid("differs from the digest the installation recorded (torn or replaced)", "weicht von der vermerkten Prüfsumme der Installation ab (abgerissen oder ersetzt)"));
    }
    let text = std::str::from_utf8(&bytes).map_err(|_| invalid("is not UTF-8", "ist kein UTF-8"))?;
    let (row, _) = RELEASE_VALIDATOR.validate_document_with_control(text, &Default::default())
        .map_err(|error| invalid(&format!("is not closed by the receipt schema ({error})"), &format!("ist vom Nachweis-Schema nicht geschlossen ({error})")))?;
    let binary = &row["binary"];
    if binary["name"].as_str() != Some(platform.filename().as_str()) || binary["sha256"].as_str() != Some(frontend) || binary["bytes"].as_u64() != Some(size) {
        return Err(refused("Release source receipt does not bind the executable"));
    }
    let separate = &row["dispatcher"];
    let dispatcher = if let Some(name) = separate["name"].as_str() {
        let stem = release_policy()["dispatcherStem"].as_str().unwrap();
        let executable = if platform == Platform::Windows { format!("{stem}.exe") } else { stem.to_owned() };
        let digest = separate["sha256"].as_str().unwrap();
        if name != executable || digest == frontend { return Err(refused("Release source receipt does not bind a separate platform dispatcher")); }
        Some(ReleaseDispatcher { name: executable, digest: digest.into(), bytes: separate["bytes"].as_u64().unwrap() })
    } else { None };
    Ok(ReleaseEvidence { bytes, dispatcher })
}

struct Scratch { path: PathBuf, directory: bool }
impl Drop for Scratch {
    fn drop(&mut self) {
        if self.directory { let _ = fs::remove_dir_all(&self.path); }
        else { let _ = fs::remove_file(&self.path); }
    }
}

impl Store {
    /// 📂️ Binds to an installation root prepared and checked by the existing installer.
    pub fn open(root: &Path, platform: Platform) -> io::Result<Self> {
        if !root.is_absolute() || !path_bound(root) { return Err(refused("Bounded absolute installation root required")); }
        directory(root)?;
        let canonical = root.canonicalize()?;
        if !path_bound(&canonical.join(name("directory")).join("0".repeat(64)).join(platform.filename())) {
            return Err(refused("Installation generation exceeds path bound"));
        }
        Ok(Self { root: canonical, platform })
    }

    fn lock(&self, check: &mut impl FnMut(Progress) -> io::Result<()>) -> io::Result<File> {
        self.lock_publication(File::try_lock, check)
    }

    fn lock_publication(&self, try_lock: fn(&File) -> Result<(), TryLockError>,
        check: &mut impl FnMut(Progress) -> io::Result<()>) -> io::Result<File> {
        let path = self.root.join(name("lock"));
        let lock = match open_path(&path, true) {
            Ok(lock) => lock,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                match create_file(&path, false) {
                    Ok(file) => file.sync_all()?,
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(error),
                }
                open_path(&path, true)?
            }
            Err(error) => return Err(error),
        };
        if lock.metadata()?.len() != 0 { return Err(refused("Managed installer lock required")); }
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            check(Progress::Waiting)?;
            match try_lock(&lock) {
                Ok(()) => return Ok(lock),
                Err(TryLockError::WouldBlock) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
                Err(TryLockError::WouldBlock) => return Err(io::Error::new(io::ErrorKind::TimedOut, "Installer lock is busy")),
                Err(TryLockError::Error(error)) => return Err(error),
            }
        }
    }

    fn pair(&self, id: &str, source: PathBuf, mode: String) -> io::Result<Generation> {
        if !digest(id) { return Err(refused("Invalid installation generation identifier")); }
        let generations = self.root.join(name("directory"));
        directory(&generations)?;
        let selected = generations.join(id);
        directory(&selected)?;
        let receipt = read_record(&selected.join(name("receipt")))?;
        let frontend_digest = receipt["frontend"].as_str().filter(|value| digest(value)).ok_or_else(|| refused("Invalid frontend digest"))?;
        let release_digest = match receipt.get("release") {
            None if validate_keys(&receipt, "Pair") && generation(self.platform, frontend_digest) == id => None,
            Some(Value::String(value)) if validate_keys(&receipt, "ReleasePair") && digest(value) && release_generation(self.platform, frontend_digest, value) == id => Some(value.clone()),
            _ => return Err(refused("Managed installation generation required")),
        };
        if receipt["platform"] != self.platform.text() { return Err(refused("Installation generation platform changed")); }
        let frontend = selected.join(self.platform.filename());
        let size = open_path(&frontend, false)?.metadata()?.len();
        let release_path = selected.join(release_filename());
        let dispatcher = if let Some(expected) = &release_digest {
            if !path_bound(&release_path) { return Err(refused("Release source receipt exceeds path bound")); }
            let evidence = release_evidence(&release_path, self.platform, frontend_digest, size, expected)?;
            if let Some(artifact) = &evidence.dispatcher {
                let path = selected.join(&artifact.name);
                if !path_bound(&path) || open_path(&path, false)?.metadata()?.len() != artifact.bytes {
                    return Err(refused("Original dispatcher extent required"));
                }
            }
            evidence.dispatcher
        } else {
            match fs::symlink_metadata(&release_path) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
                Ok(_) => return Err(refused("Unexpected release source receipt in installation generation")),
            }
            None
        };
        Ok(Generation { id: id.into(), frontend, frontend_digest: frontend_digest.into(), release_digest, source, mode, dispatcher })
    }

    /// 🧭️ Selects a generation whose release receipt agrees with its declared execution mode.
    pub fn active(&self) -> io::Result<Option<Generation>> {
        let selection = self.selected()?;
        if selection.as_ref().is_some_and(|generation| (generation.mode == "release") != generation.release_digest.is_some()) {
            return Err(refused("Release activation mode requires a matching source receipt"));
        }
        Ok(selection)
    }

    /// 📍️ The prior activation for compare-and-replace; a record whose generation is absent or in an older format counts as no prior but stays in place, so the generation it names keeps running until the new one replaces it.
    pub(crate) fn selected_or_replaceable(&self) -> io::Result<Option<Generation>> {
        match self.selected() { Err(error) if unreadable(&error) => Ok(None), other => other }
    }

    /// 🧹️ Removes the obsolete record files of earlier installers; they name no generation, so nothing can be running from them.
    pub(crate) fn remove_obsolete(&self) {
        for file in contract()["obsolete"].as_array().into_iter().flatten().filter_map(Value::as_str) { let _ = fs::remove_file(self.root.join(file)); }
    }

    /// 🛡️ Discards unreadable unselected generations only after the published activation has been validated under the installer lock.
    pub(crate) fn discard_unreadable(&self) -> io::Result<()> {
        let selected = self.active()?.map(|generation| generation.id);
        let referenced = retirement::references(self)?;
        let generations = self.root.join(name("directory"));
        if let Ok(entries) = fs::read_dir(&generations) {
            for entry in entries.flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())) {
                let Some(id) = entry.file_name().into_string().ok().filter(|id| digest(id)) else { continue };
                if selected.as_ref() == Some(&id) || referenced.iter().any(|(_, reference)| reference == &id) || retirement::held(&entry.path()) { continue; }
                if self.pair(&id, PathBuf::new(), "prototype".into()).is_err_and(|error| unreadable(&error)) { let _ = fs::remove_dir_all(entry.path()); }
            }
            sync_dir(&generations)?;
        }
        Ok(())
    }

    /// 📍️ Reads the prior pointer for compare-and-replace under the publication lock.
    fn selected(&self) -> io::Result<Option<Generation>> {
        let pointer = match read_record(&self.root.join(name("pointer"))) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            outcome => outcome?,
        };
        if !validate_keys(&pointer, "Activation") { return Err(refused("Managed installation activation required")); }
        let id = pointer["generation"].as_str().ok_or_else(|| refused("Installation generation required"))?;
        let source = pointer["source"].as_str().map(PathBuf::from).filter(|path| path.is_absolute() && path_bound(path))
            .ok_or_else(|| refused("Installation source required"))?;
        let selected_mode = pointer["mode"].as_str().filter(|value| mode(value)).ok_or_else(|| refused("Installation mode required"))?;
        self.pair(id, source, selected_mode.into()).map(Some)
    }

    /// 📦️ Stages the original binaries, then publishes one activation record.
    pub fn publish(&self, source: InstallSource<'_>, mut check: impl FnMut(Progress) -> io::Result<()>) -> io::Result<Generation> {
        let _lock = self.lock(&mut check)?;
        match self.discard_unreadable() { Err(error) if unreadable(&error) => {}, other => other? }
        let prior = self.selected_or_replaceable()?;
        let candidate = self.stage(source, &mut check)?;
        self.activate(&candidate, prior.as_ref(), &mut check)?;
        Ok(candidate)
    }

    fn stage(&self, source: InstallSource<'_>, check: &mut impl FnMut(Progress) -> io::Result<()>) -> io::Result<Generation> {
        if !source.frontend.is_absolute() || !path_bound(source.frontend) || !mode(source.mode) ||
            !digest(source.frontend_digest) ||
            (source.mode == "release") != source.release_digest.is_some() ||
            source.release_digest.is_some_and(|value| !digest(value)) {
            return Err(refused("Original native source required"));
        }
        let release = source.release_digest.map(|expected| {
            let size = open_path(source.frontend, false)?.metadata()?.len();
            release_evidence(&source.frontend.with_file_name(release_filename()), self.platform, source.frontend_digest, size, expected)
        }).transpose()?;
        if let Some(artifact) = release.as_ref().and_then(|evidence| evidence.dispatcher.as_ref()) {
            artifact.inspect(source.frontend, None, self.platform, check)?;
        }
        let generations = self.root.join(name("directory"));
        match fs::create_dir(&generations) {
            Ok(()) => { sync_dir(&self.root)?; }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => directory(&generations)?,
            Err(error) => return Err(error),
        }
        let id = source.release_digest.map_or_else(|| generation(self.platform, source.frontend_digest),
            |receipt| release_generation(self.platform, source.frontend_digest, receipt));
        let selected = generations.join(&id);
        if release.is_some() && !path_bound(&selected.join(release_filename())) { return Err(refused("Release source receipt exceeds path bound")); }
        let mut copy = match fs::symlink_metadata(&selected) {
            Ok(_) => false,
            Err(error) if error.kind() == io::ErrorKind::NotFound => true,
            Err(error) => return Err(error),
        };
        if !copy {
            let intact = self.pair(&id, source.frontend.to_path_buf(), source.mode.into())
                .and_then(|held| {
                    inspect_binary(&held.frontend, None, self.platform, &held.frontend_digest, &mut |bytes| check(Progress::Frontend(bytes)))?;
                    if let Some(artifact) = &held.dispatcher { artifact.inspect(&held.frontend, None, self.platform, check)?; }
                    Ok(())
                });
            match intact {
                Err(error) if unreadable(&error) => {
                    if retirement::held(&selected) {
                        return Err(io::Error::new(io::ErrorKind::WouldBlock, "Held installation generation cannot be replaced"));
                    }
                    fs::remove_dir_all(&selected)?;
                    sync_dir(&generations)?;
                    copy = true;
                }
                other => { other?; }
            }
        }
        let random = RandomState::new().hash_one(std::process::id());
        if copy {
            let stage = generations.join(format!("{}-{random:016x}", name("stage")));
            fs::create_dir(&stage)?;
            let _cleanup = Scratch { path: stage.clone(), directory: true };
            let frontend_out = create_file(&stage.join(self.platform.filename()), true)?;
            inspect_binary(source.frontend, Some(frontend_out), self.platform, source.frontend_digest, &mut |bytes| check(Progress::Frontend(bytes)))?;
            let mut receipt = json!({"version":1,"platform":self.platform.text(),"frontend":source.frontend_digest});
            if let Some(evidence) = release {
                if let Some(artifact) = &evidence.dispatcher {
                    let output = create_file(&stage.join(&artifact.name), true)?;
                    artifact.inspect(source.frontend, Some(output), self.platform, check)?;
                }
                let mut file = create_file(&stage.join(release_filename()), false)?;
                file.write_all(&evidence.bytes)?;
                file.sync_all()?;
                receipt["release"] = json!(source.release_digest);
            }
            write_record(&stage.join(name("receipt")), &receipt)?;
            sync_dir(&stage)?;
            check(Progress::Staged)?;
            rename::publish(&stage, &selected, false)?;
            sync_dir(&generations)?;
        }
        self.pair(&id, source.frontend.to_path_buf(), source.mode.into())
    }

    fn activate(&self, candidate: &Generation, prior: Option<&Generation>, check: &mut impl FnMut(Progress) -> io::Result<()>) -> io::Result<()> {
        if prior == Some(candidate) { return Ok(()); }
        let random = RandomState::new().hash_one(std::process::id());
        let next = self.root.join(format!("{}-{random:016x}", name("stage")));
        let next_file = create_file(&next, false)?;
        let _cleanup = Scratch { path: next.clone(), directory: false };
        write_record_file(next_file, &json!({"version":1,"generation":candidate.id,"source":candidate.source,"mode":candidate.mode}))?;
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            check(Progress::Activating)?;
            if self.selected_or_replaceable()?.as_ref() != prior { return Err(refused("Original installation activation changed")); }
            match rename::publish(&next, &self.root.join(name("pointer")), fs::symlink_metadata(self.root.join(name("pointer"))).is_ok()) {
                Ok(()) => break,
                Err(error) if cfg!(windows) && matches!(error.raw_os_error(), Some(5 | 32 | 33)) && Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(error) => return Err(error),
            }
        }
        sync_dir(&self.root)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
