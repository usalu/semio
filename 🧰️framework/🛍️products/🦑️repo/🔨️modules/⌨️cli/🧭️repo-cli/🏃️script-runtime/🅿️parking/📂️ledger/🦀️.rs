//! 📂️ The parking ports over the shared capacity ledger directory: the queue is read, the tickets live in `parked` beside it.

use super::{ObservationFailure, Occupancy, Ports, Ticket};
use semio_framework_process_lease_status::snapshot;
use serde_json::Value;
use std::{fs, io::{self,Write}, path::{Path, PathBuf}};

/// 📒️ The ledger directory with the process-liveness and parent probes of the host.
pub struct Ledger<'a> { pub root: PathBuf, pub alive: &'a dyn Fn(u64, u64) -> bool, pub parent: &'a dyn Fn() -> u64, pub started_under: u64, pub announce: &'a dyn Fn() }

const PARKED: &str = "parked";

#[derive(Clone, Copy)]
struct ScanLimits { entries: usize, file_bytes: usize }

impl ScanLimits {
    fn shipped() -> Option<Self> {
        let definitions = &crate::repo_cli::host_capacity::SCHEMA["definitions"];
        let read = |value: &Value| usize::try_from(value.as_u64()?).ok().filter(|value| *value != 0);
        Some(Self { entries: read(&definitions["StatusReader"]["const"]["maximumRosterEntries"])?,
            file_bytes: read(&definitions["Protocol"]["const"]["maximumFileBytes"])? })
    }
}

fn unavailable(_: io::Error) -> ObservationFailure { ObservationFailure::Unavailable }

fn scan(directory: &Path, limits: ScanLimits, cancelled: &dyn Fn() -> bool,
    mut observe: impl FnMut(&Path, &[u8])) -> Result<(), ObservationFailure> {
    match directory.symlink_metadata() {
        Ok(metadata) if metadata.is_dir() => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        _ => return Err(ObservationFailure::Unavailable),
    }
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(unavailable(error)),
    };
    for (count, entry) in entries.enumerate() {
        if cancelled() { return Err(ObservationFailure::Cancelled); }
        if count >= limits.entries { return Err(ObservationFailure::Limit); }
        let entry = entry.map_err(unavailable)?;
        let path = entry.path();
        if path.extension().is_none_or(|extension| extension != "json") { continue; }
        match entry.file_type() {
            Ok(kind) if kind.is_file() => {}
            Ok(_) => continue,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(unavailable(error)),
        }
        let Some(bytes) = snapshot::bounded_document_bytes(&path, limits.file_bytes) else {
            match path.symlink_metadata() {
                Ok(metadata) if metadata.is_file() && metadata.len() > limits.file_bytes as u64 => return Err(ObservationFailure::Limit),
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                _ => return Err(ObservationFailure::Unavailable),
            }
        };
        observe(&path, &bytes);
    }
    Ok(())
}

impl Ledger<'_> {
    fn observe(&self, me: &Ticket, cancelled: &dyn Fn() -> bool, limits: ScanLimits) -> Result<Occupancy, ObservationFailure> {
        let mut occupancy = Occupancy::default();
        let alive = |value: &Value| value["pid"].as_u64().zip(value["startMs"].as_u64()).is_some_and(|(pid, start)| (self.alive)(pid, start));
        scan(&self.root.join("queue"), limits, cancelled, |_, bytes| {
            let Ok(value) = serde_json::from_slice::<Value>(bytes) else { return; };
            if alive(&value) && value.get("requester").is_none_or(alive) {
                occupancy.queued(value["session"].as_str(), me);
            }
        })?;
        scan(&self.root.join(PARKED), limits, cancelled, |path, bytes| {
            let Some(ticket) = Ticket::read(bytes).filter(|ticket| path.file_name().is_some_and(|name| name == ticket.name().as_str())) else { return; };
            if (self.alive)(ticket.pid, ticket.start_ms) {
                occupancy.parked(&ticket, me);
            } else {
                let _ = fs::remove_file(path);
            }
        })?;
        Ok(occupancy)
    }
}

impl Ports for Ledger<'_> {
    fn occupancy(&self, me: &Ticket, cancelled: &dyn Fn() -> bool) -> Result<Occupancy, ObservationFailure> {
        self.observe(me, cancelled, ScanLimits::shipped().ok_or(ObservationFailure::Unavailable)?)
    }

    fn park(&self, ticket: &Ticket) -> io::Result<()> {
        let document = ticket.write();
        if ScanLimits::shipped().is_none_or(|limits| document.len() > limits.file_bytes) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let directory = self.root.join(PARKED);
        fs::create_dir_all(&directory)?;
        let name = ticket.name();
        let staged = directory.join(format!(".{name}.tmp"));
        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&staged)?;
        let written = file.write_all(&document);
        drop(file);
        let published = written.and_then(|()| fs::rename(&staged, directory.join(name)));
        if published.is_err() { let _ = fs::remove_file(&staged); }
        published
    }

    fn unpark(&self, ticket: &Ticket) { let _ = fs::remove_file(self.root.join(PARKED).join(ticket.name())); }

    fn abandoned(&self) -> bool { (self.parent)() != self.started_under }

    fn announce(&self) { (self.announce)(); }

    fn sleep(&self, milliseconds: u64) { std::thread::sleep(std::time::Duration::from_millis(milliseconds)); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
