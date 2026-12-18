//! 📊️ Native publication of named JSON build reports: the declared report name, the re-encoding that is byte-identical to `JSON.stringify(JSON.parse(text), null, 2)`, the
//! authored retention and atomic placement in the `reports` directory of the diagnostics store. Both runtime owners serialize publishers through the same physical writer lock.
//! @see 🟦️.ts (the TypeScript publisher this crate twins)
//! @see 🧬️schema/🔣️.json (the report name pattern and the publication constants)
//! @see 🔣️policy.json (the retention limits)

use semio_framework_io_ordered_json::Json;
use semio_framework_physical_lock::{PhysicalLock, PhysicalLockMode};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// 📏️ The largest report in bytes.
pub const MAXIMUM_REPORT_BYTES: usize = 16_777_216;

/// 🧮️ The most bytes the retained reports may occupy.
pub const MAXIMUM_RETAINED_BYTES: u64 = 67_108_864;

/// 🔢️ The most reports kept.
pub const MAXIMUM_REPORTS: usize = 64;

const MAXIMUM_DIRECTORY_ENTRIES: usize = 4096;
const MAXIMUM_PATH_UNITS: usize = 256;
const WRITER_FILE: &str = "reports.lock";
const WRITER_BUSY: (&str, &str) = ("The build report writer is busy", "Der Build-Berichtsschreiber ist belegt");

/// 🗣️ A refusal in both supported languages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal { pub en: String, pub de: String }

impl Refusal {
    fn new(en: impl Into<String>, de: impl Into<String>) -> Self { Self { en: en.into(), de: de.into() } }

    /// 🖨️ Renders one language, or both when none was selected.
    pub fn render(&self, language: Option<&str>) -> String {
        match language { Some("en") => self.en.clone(), Some("de") => self.de.clone(), _ => format!("{} / {}", self.en, self.de) }
    }
}

/// 🏷️ Admits a declared report name: `^[A-Za-z0-9][A-Za-z0-9._-]{0,63}\.json$` with at most 69 characters.
pub fn admit_name(name: &str) -> Result<&str, Refusal> {
    let stem = name.strip_suffix(".json").unwrap_or("");
    let mut characters = stem.chars();
    let first = characters.next().is_some_and(|character| character.is_ascii_alphanumeric());
    let rest = characters.all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-'));
    if first && rest && stem.len() <= 64 && name.len() <= 69 { Ok(name) } else { Err(Refusal::new("Declared build report name required", "Deklarierter Build-Berichtsname erforderlich")) }
}

/// 📝️ Re-encodes report text exactly as the TypeScript publisher does: parse, `JSON.stringify(value, null, 2)`, one trailing newline.
pub fn encode(text: &str) -> Result<String, Refusal> {
    let value = Json::parse(text).ok_or_else(|| Refusal::new("The build report is not valid JSON", "Der Build-Bericht ist kein gültiges JSON"))?;
    let bytes = format!("{}\n", value.pretty());
    if bytes.len() > MAXIMUM_REPORT_BYTES { return Err(Refusal::new("Build report exceeds 16MiB limit", "Der Build-Bericht überschreitet die Grenze von 16 MiB")); }
    Ok(bytes)
}

/// 🗄️ The mounted root of the diagnostics store: `<checkout>/.cache/b/o/m`, moved with the machine state.
pub fn diagnostics_root(root: &Path, environment: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    semio_framework_process_machine_state::path(root, [".cache", "b", "o", "m"], environment)
}

/// 📁️ The directory the reports live in.
pub fn reports_directory(root: &Path, environment: &dyn Fn(&str) -> Option<String>) -> PathBuf { diagnostics_root(root, environment).join("reports") }

fn nonce() -> String {
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
    let mixed = (time as u64) ^ (u64::from(std::process::id()) << 32) ^ ((time >> 64) as u64);
    format!("{:08x}", (mixed ^ (mixed >> 32)) as u32)
}

fn is_temporary(name: &str) -> bool {
    name.len() > 9 && name.is_char_boundary(name.len() - 9) && name.as_bytes()[name.len() - 9] == b'~' && name.as_bytes()[name.len() - 8..].iter().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(unix)]
fn allocated(metadata: &fs::Metadata) -> u64 { std::os::unix::fs::MetadataExt::blocks(metadata) * 512 }

#[cfg(not(unix))]
fn allocated(metadata: &fs::Metadata) -> u64 { metadata.len().div_ceil(512) * 512 }

struct Row { path: PathBuf, bytes: u64, stamp: std::time::SystemTime }

fn checkpoint(cancelled: &dyn Fn() -> bool) -> Result<(), Refusal> {
    if cancelled() { Err(Refusal::new("Cancelled.", "Abgebrochen.")) } else { Ok(()) }
}

fn retained(directory: &Path, keep: &Path, cancelled: &dyn Fn() -> bool) -> Result<(Vec<Row>, Vec<PathBuf>), Refusal> {
    let original = || Refusal::new("Original retained build report required", "Original aufbewahrter Build-Bericht erforderlich");
    let mut rows = Vec::new();
    let mut stale = Vec::new();
    for (index, entry) in fs::read_dir(directory).map_err(|_| original())?.enumerate() {
        checkpoint(cancelled)?;
        if index == MAXIMUM_DIRECTORY_ENTRIES { return Err(original()); }
        let entry = entry.map_err(|_| original())?;
        let path = entry.path();
        let name = entry.file_name().into_string().map_err(|_| original())?;
        let metadata = fs::symlink_metadata(&path).map_err(|_| original())?;
        if !metadata.is_file() || metadata.len() > MAXIMUM_REPORT_BYTES as u64 { return Err(original()); }
        if is_temporary(&name) {
            admit_name(&name[..name.len() - 9])?;
            stale.push(path);
            continue;
        }
        admit_name(&name)?;
        if path != keep { rows.push(Row { path, bytes: allocated(&metadata), stamp: metadata.modified().unwrap_or(std::time::UNIX_EPOCH) }); }
    }
    Ok((rows, stale))
}
fn fits_path(path: &Path) -> bool {
    path.is_absolute() && path.to_str().is_some_and(|text| {
        text.encode_utf16().count() <= MAXIMUM_PATH_UNITS && !text.chars().any(char::is_control)
    })
}

fn sync_directory(directory: &Path) {
    #[cfg(unix)]
    if let Ok(handle) = fs::File::open(directory) { let _ = handle.sync_all(); }
    #[cfg(not(unix))]
    let _ = directory;
}

/// 📣️ Publishes report text under its declared name into the diagnostics store of the checkout and answers the path of the report. Cancellation is observed before each retention removal.
pub fn publish(root: &Path, name: &str, text: &str, environment: &dyn Fn(&str) -> Option<String>, cancelled: &dyn Fn() -> bool) -> Result<PathBuf, Refusal> {
    let name = admit_name(name)?;
    checkpoint(cancelled)?;
    let bytes = encode(text)?;
    checkpoint(cancelled)?;
    let store = diagnostics_root(root, environment);
    if !store.is_dir() {
        let shown = store.display();
        return Err(Refusal::new(format!("The diagnostics store is not provisioned at {shown}; run repo doctor --fix"), format!("Der Diagnosespeicher ist unter {shown} nicht eingerichtet; repo doctor --fix ausführen")));
    }
    let directory = store.join("reports");
    let temporary = directory.join(format!("{name}~{}", nonce()));
    if !fits_path(&temporary) {
        return Err(Refusal::new("Build report path exceeds the physical path bounds", "Der Build-Berichtspfad überschreitet die physischen Pfadgrenzen"));
    }
    let failure = |error: std::io::Error| Refusal::new(format!("Cannot publish the build report: {error}"), format!("Der Build-Bericht konnte nicht veröffentlicht werden: {error}"));
    let writer = PhysicalLock::open(&store.join(WRITER_FILE)).map_err(failure)?;
    if !writer.try_take(PhysicalLockMode::Exclusive).map_err(failure)? { return Err(Refusal::new(WRITER_BUSY.0, WRITER_BUSY.1)); }
    match fs::create_dir(&directory) {
        Ok(()) => (),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let metadata = fs::symlink_metadata(&directory).map_err(failure)?;
            let physical = metadata.is_dir() && !metadata.file_type().is_symlink();
            #[cfg(windows)]
            let physical = {
                use std::os::windows::fs::MetadataExt;
                physical && metadata.file_attributes() & 0x400 == 0
            };
            if !physical {
                return Err(Refusal::new("Physical report directory required", "Physisches Berichtsverzeichnis erforderlich"));
            }
        }
        Err(error) => return Err(failure(error)),
    }
    let path = directory.join(name);
    let (mut rows, stale) = retained(&directory, &path, cancelled)?;
    let mut total = rows.iter().map(|row| row.bytes).sum::<u64>() + (bytes.len() as u64).div_ceil(1_048_576) * 1_048_576;
    let mut count = rows.len() + 1;
    rows.sort_by(|left, right| left.stamp.cmp(&right.stamp).then_with(|| left.path.cmp(&right.path)));
    checkpoint(cancelled)?;
    let file = OpenOptions::new().write(true).create_new(true).open(&temporary).map_err(failure)?;
    let written = (|| {
        let mut file = file;
        for chunk in bytes.as_bytes().chunks(64 * 1024) {
            checkpoint(cancelled)?;
            file.write_all(chunk).map_err(failure)?;
        }
        file.sync_all().map_err(failure)?;
        drop(file);
        for path in stale {
            checkpoint(cancelled)?;
            writer.verify().map_err(failure)?;
            fs::remove_file(path).map_err(failure)?;
        }
        for row in rows {
            if total <= MAXIMUM_RETAINED_BYTES && count <= MAXIMUM_REPORTS { break; }
            checkpoint(cancelled)?;
            writer.verify().map_err(failure)?;
            fs::remove_file(row.path).map_err(failure)?;
            total = total.saturating_sub(row.bytes);
            count -= 1;
        }
        checkpoint(cancelled)?;
        writer.verify().map_err(failure)?;
        fs::rename(&temporary, &path).map_err(failure)
    })();
    if let Err(error) = written { let _ = fs::remove_file(&temporary); return Err(error); }
    sync_directory(&directory);
    Ok(path)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
