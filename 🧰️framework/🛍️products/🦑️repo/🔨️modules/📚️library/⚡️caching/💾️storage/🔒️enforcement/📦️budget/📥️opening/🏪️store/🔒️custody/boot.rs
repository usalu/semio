//! 🥾️ Observes completed native storage boot maintenance under the existing lease namespace.

use semio_framework_repo_cache_store::{observation_error, read_charge_record, storage_definitions, GraphReservationError};
use semio_framework_filesystem_workspace::{EntryFacts, Workspace};
use semio_framework_hash::sha256_hex;
use semio_framework_schema_validator::{JsonBufferBounds, OwnedJsonSchemaValidator, ValidationControl, parse_bounded_buffer};
use std::path::Path;
use std::sync::LazyLock;
#[cfg(target_os = "macos")]
use std::time::{Duration, SystemTime};

use GraphReservationError::{Cancelled, Changed, Invalid, Unavailable};
const RECOVERY: &str = include_str!("../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🩹️recovery/🧬️schema/🔣️.json");
struct Policy {
    maximum_boot_bytes: usize,
    maximum_ledger_bytes: u64,
    maximum_line_bytes: usize,
    ledger_extension: String,
    #[cfg(target_os = "macos")]
    sweep: Duration,
    boot_session_port: String,
    event: OwnedJsonSchemaValidator,
}

static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    let decode = |source: &str| parse_bounded_buffer(source, JsonBufferBounds::for_bytes(source.len()), &|| false).expect("boot declaration");
    let boot = &storage_definitions()["ImageProtocol"]["const"]["bootSession"];
    let mut recovery = decode(RECOVERY);
    let protocol = &recovery["definitions"]["Protocol"]["const"];
    let ledger = &protocol["ledger"];
    let boot_session_port = if cfg!(target_os = "macos") { &boot["arguments"][1] } else { &boot["linuxFile"] };
    let maximum_ledger_bytes = ledger["maximumBytes"].as_u64().unwrap();
    let maximum_line_bytes = ledger["maximumLineBytes"].as_u64().unwrap() as usize;
    let ledger_extension = ledger["extension"].as_str().unwrap().into();
    #[cfg(target_os = "macos")]
    let sweep = Duration::from_millis(protocol["leakedImages"]["sweepMilliseconds"].as_u64().unwrap());
    recovery.as_object_mut().unwrap().insert("$ref", "#/definitions/LedgerEvent".into());
    Policy { maximum_boot_bytes: boot["maximumBytes"].as_u64().unwrap() as usize,
        maximum_ledger_bytes, maximum_line_bytes, ledger_extension, #[cfg(target_os = "macos")] sweep,
        boot_session_port: boot_session_port.as_str().unwrap().into(),
        event: OwnedJsonSchemaValidator::compile_value(&recovery).expect("boot ledger event schema"),
    }
});

fn canonical_boot(bytes: &[u8]) -> Option<String> {
    if bytes.len() > POLICY.maximum_boot_bytes { return None; }
    let id = std::str::from_utf8(bytes).ok()?.trim().to_ascii_uppercase();
    (id.len() == 36 && id.bytes().enumerate().all(|(at, byte)| {
        if matches!(at, 8 | 13 | 18 | 23) { byte == b'-' } else { byte.is_ascii_hexdigit() }
    })).then_some(id)
}

#[cfg(target_os = "linux")]
fn host_boot() -> Option<String> {
    use std::{fs::File, io::Read};
    let mut bytes = Vec::new();
    File::open(&POLICY.boot_session_port).ok()?.take(POLICY.maximum_boot_bytes as u64 + 1).read_to_end(&mut bytes).ok()?;
    canonical_boot(&bytes)
}

#[cfg(target_os = "macos")]
fn host_boot() -> Option<String> {
    let key = std::ffi::CString::new(POLICY.boot_session_port.as_str()).ok()?;
    let mut bytes = vec![0u8; POLICY.maximum_boot_bytes];
    let mut length = bytes.len();
    let status = unsafe { libc::sysctlbyname(key.as_ptr(), bytes.as_mut_ptr().cast(), &mut length, std::ptr::null_mut(), 0) };
    if status != 0 || length == 0 || length > bytes.len() || bytes[length - 1] != 0 { return None; }
    canonical_boot(&bytes[..length - 1])
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn host_boot() -> Option<String> { None }

fn ends_committed(text: &str, boot: &str, cancelled: &dyn Fn()->bool) -> bool {
    if !text.ends_with('\n') || text.len() as u64 > POLICY.maximum_ledger_bytes { return false; }
    let mut last = None;
    for line in text.split_terminator('\n') {
        if cancelled() || line.len() > POLICY.maximum_line_bytes { return false; }
        let control = ValidationControl::new(POLICY.maximum_line_bytes * 32);
        let Ok((row, _)) = POLICY.event.validate_document_observing(line, &control, cancelled) else { return false; };
        last = Some(row);
    }
    last.is_some_and(|row| row["type"] == "commit" && row["boot"] == boot) && !cancelled()
}

pub(super) struct BootAuthority {
    directory: Workspace,
    ledger: (String, EntryFacts),
    #[cfg(target_os = "macos")]
    sweep: (String, EntryFacts),
}

impl BootAuthority {
    pub(super) fn observe(namespace: &Path, cancelled: &dyn Fn()->bool) -> Result<Self, GraphReservationError> {
        if cancelled() { return Err(Cancelled); }
        let boot = host_boot().ok_or(Unavailable(semio_framework_repo_cache_store::UnavailableCheck::HostBoot))?;
        let scope = namespace.to_str().ok_or(Invalid)?;
        let owner = namespace.parent().and_then(Path::parent).ok_or(Invalid)?;
        let directory = Workspace::new(owner).map_err(observation_error)?;
        let gate = |identity: &str| format!("boot-recovery/{}{}", sha256_hex(identity.as_bytes()), POLICY.ledger_extension);
        let path = gate(scope);
        let facts = directory.entry_facts(&path, cancelled).map_err(observation_error)?.ok_or(Unavailable(semio_framework_repo_cache_store::UnavailableCheck::BootLedgerAbsent))?;
        if facts.directory || facts.link_count() != 1 || facts.byte_length() > POLICY.maximum_ledger_bytes { return Err(Invalid); }
        let bytes = read_charge_record(&directory, &path, POLICY.maximum_ledger_bytes, &facts, cancelled)?;
        if !ends_committed(std::str::from_utf8(&bytes).map_err(|_| Invalid)?, &boot, cancelled) {
            return Err(if cancelled() { Cancelled } else { Unavailable(semio_framework_repo_cache_store::UnavailableCheck::BootNotCommitted) });
        }
        #[cfg(target_os = "macos")]
        let sweep = {
            let path = format!("{}.stamp", gate(&format!("{scope}#images")));
            let facts = directory.entry_facts(&path, cancelled).map_err(observation_error)?.ok_or(Unavailable(semio_framework_repo_cache_store::UnavailableCheck::ImageSweepStampAbsent))?;
            if facts.directory || facts.link_count() != 1 || facts.byte_length() != 0 || !recent(&facts) { return Err(Unavailable(semio_framework_repo_cache_store::UnavailableCheck::ImageSweepStampStale)); }
            (path, facts)
        };
        Ok(Self { directory, ledger: (path, facts), #[cfg(target_os = "macos")] sweep })
    }

    pub(super) fn recheck(&self, cancelled: &dyn Fn()->bool) -> Result<(), GraphReservationError> {
        let check = |(path, known): &(String, EntryFacts)| {
            if self.directory.entry_facts(path, cancelled).map_err(observation_error)?.as_ref() == Some(known) { Ok(()) } else { Err(Changed) }
        };
        check(&self.ledger)?;
        #[cfg(target_os = "macos")]
        {
            check(&self.sweep)?;
            if !recent(&self.sweep.1) { return Err(Unavailable(semio_framework_repo_cache_store::UnavailableCheck::ImageSweepStampStale)); }
        }
        if cancelled() { Err(Cancelled) } else { Ok(()) }
    }
}

#[cfg(target_os = "macos")]
fn recent(facts: &EntryFacts) -> bool {
    facts.modified.and_then(|time| SystemTime::now().duration_since(time).ok()).is_some_and(|age| age < POLICY.sweep)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_boot_recovery_ledgers() {
        let source = include_str!("../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🩹️recovery/🧪️tests/🔣️.json");
        let vectors = parse_bounded_buffer(source, JsonBufferBounds::for_bytes(source.len()), &|| false).unwrap();
        let session = "1E4A0CBE-3710-481F-9614-F8F1FCBD61D0";
        let prior = "1E4A0CBE-3710-481F-9614-F8F1FCBD61D1";
        for row in vectors["ledgers"].as_array().unwrap() {
            let expected = &row["expected"];
            let accepted = expected["state"] == "committed" && expected["boot"] == session
                && expected["corrupt"] == false && expected["tornTail"] == false;
            let text = row["text"].as_str().unwrap();
            assert_eq!(ends_committed(text, session, &|| false), accepted, "{}", row["name"]);
            assert!(!ends_committed(text, prior, &|| false));
            assert!(!ends_committed(text, session, &|| true));
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        assert_eq!(host_boot().unwrap().len(), 36);
    }
}
