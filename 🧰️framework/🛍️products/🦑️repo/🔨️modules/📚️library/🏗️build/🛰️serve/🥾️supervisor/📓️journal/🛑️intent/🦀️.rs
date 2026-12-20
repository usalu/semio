//! 🛑️ Publishes a single stop intent tied to the exact owned launch receipt.

use super::{custody_file, now, Directory, POLICY};
use super::super::super::{journal::{parse_heartbeat, read_journal, Phase, Record, HEARTBEAT_MAXIMUM_BYTES}, stop::{Receipt, Snapshot}};
use semio_framework_hash::sha256_hex;
use semio_framework_process_identity::observe;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{self, Write};
use std::path::Path;
use std::sync::{atomic::{AtomicU64, Ordering}, LazyLock};

static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../⌨️command/🛑️stop/🔣️.json")).unwrap());
static SERIAL: AtomicU64 = AtomicU64::new(0);

#[derive(Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Intent { version: u8, receipt_sha256: String }

pub(super) fn maximum() -> u64 { CONTRACT["definitions"]["IntentPolicy"]["const"]["maximumBytes"].as_u64().unwrap() }

fn intent(digest: String) -> Intent {
    Intent { version: CONTRACT["definitions"]["IntentPolicy"]["const"]["version"].as_u64().unwrap() as u8, receipt_sha256: digest }
}

fn name() -> &'static str { POLICY["stopFile"].as_str().unwrap() }

fn refused() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "The stop intent could not be tied to the live serve generation")
}

fn checkpoint(cancelled: &impl Fn() -> bool) -> io::Result<()> {
    if cancelled() { Err(io::ErrorKind::Interrupted.into()) } else { Ok(()) }
}

pub(super) fn read_record(directory: &Directory) -> io::Result<Record> {
    let file = |key| POLICY[key].as_str().expect("serve policy file");
    let recorded = read_journal(directory.open_read(file("journalFile"))?)?;
    let terminal_was_recorded = matches!(recorded.phase(), Phase::Failed | Phase::Stopped);
    let heartbeat = || directory.read_bounded(file("heartbeatFile"), HEARTBEAT_MAXIMUM_BYTES)
        .ok().and_then(|bytes| parse_heartbeat(&bytes));
    let mut observed = recorded.observe(now()?, heartbeat, |pid| observe(pid).is_some()).ok_or(io::ErrorKind::NotFound)?;
    if matches!(observed.phase(), Phase::Failed | Phase::Stopped) && !terminal_was_recorded {
        return Err(refused());
    }
    observed.measure_log(directory.file_size(file("logFile")).unwrap_or_default());
    Ok(observed)
}

pub(super) fn snapshot(record: &Record) -> Snapshot {
    let pid = |value: Option<i64>| value.and_then(|pid| u32::try_from(pid).ok());
    Snapshot { name: record.name().to_owned(), started_at_ms: record.started_at_ms(), supervisor_pid: pid(record.supervisor_pid()),
        child_pid: pid(record.child_pid()), terminal: record.exited() && matches!(record.phase(), Phase::Failed | Phase::Stopped) }
}

fn load(directory: &Directory) -> io::Result<Option<Intent>> {
    match directory.read_bounded(name(), maximum()) {
        Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes).map_err(|_| refused())?)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn requested(directory: &Directory, receipt_digest: &str) -> bool {
    load(directory).ok().flatten().is_some_and(|intent| intent == self::intent(receipt_digest.into()))
}

/// 📪️ Authorizes an idempotent stop intent while the physical generation and process births agree.
pub(in super::super::super) fn request(path: &Path, cancelled: &impl Fn() -> bool) -> io::Result<impl Fn() -> io::Result<Record>> {
    checkpoint(cancelled)?;
    let directory = Directory::open(path)?;
    let before = snapshot(&read_record(&directory)?);
    publish(&directory, &before, cancelled)?;
    Ok(move || {
        let record = read_record(&directory)?;
        let current = Snapshot { terminal: before.terminal, ..snapshot(&record) };
        if current == before { Ok(record) } else { Err(refused()) }
    })
}

fn publish(directory: &Directory, before: &Snapshot, cancelled: &impl Fn() -> bool) -> io::Result<()> {
    if before.terminal { return Ok(()); }
    let bytes = directory.read_bounded(custody_file(), maximum())?;
    let receipt: Receipt = serde_json::from_slice(&bytes).map_err(|_| refused())?;
    if !receipt.binds(before) { return Err(refused()); }
    let expected = intent(sha256_hex(&bytes));
    if let Some(existing) = load(directory)? {
        return if existing == expected { Ok(()) } else { Err(refused()) };
    }
    if !receipt.live_for(before) { return Err(refused()); }
    let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
    let stage = format!(".stop-{}-{serial}", std::process::id());
    let mut file = directory.file(&stage)?;
    let outcome = (|| {
        serde_json::to_writer(&mut file, &expected)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        drop(file);
        let current = snapshot(&read_record(directory)?);
        if current.terminal { return Ok(()); }
        if &current != before || !receipt.live_for(&current) || directory.read_bounded(custody_file(), maximum())? != bytes {
            return Err(refused());
        }
        checkpoint(cancelled)?;
        match directory.publish(&stage, name(), false) {
            Ok(()) => directory.sync(),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && load(directory)?.as_ref() == Some(&expected) => Ok(()),
            Err(error) => Err(error),
        }
    })();
    let _ = directory.remove(&stage);
    outcome
}
