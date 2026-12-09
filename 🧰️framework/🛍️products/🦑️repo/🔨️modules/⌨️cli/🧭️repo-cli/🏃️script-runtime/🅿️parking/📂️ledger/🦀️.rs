//! 📂️ The parking ports over the shared capacity ledger directory: the queue is read, the tickets live in `parked` beside it.

use super::{Ports, Row, Ticket};
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}};

/// 📒️ The ledger directory with the process-liveness and parent probes of the host.
pub struct Ledger<'a> { pub root: PathBuf, pub alive: &'a dyn Fn(u64, u64) -> bool, pub parent: &'a dyn Fn() -> u64, pub started_under: u64, pub announce: &'a dyn Fn() }

const PARKED: &str = "parked";

fn files(directory: &Path) -> Vec<PathBuf> {
    let mut rows: Vec<PathBuf> = fs::read_dir(directory).into_iter().flatten().flatten().map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "json")).collect();
    rows.sort();
    rows
}

impl Ports for Ledger<'_> {
    fn queued(&self) -> Vec<Row> {
        files(&self.root.join("queue")).iter().filter_map(|path| {
            let value: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
            if !(self.alive)(value["pid"].as_u64()?, value["startMs"].as_u64()?) { return None; }
            if let Some(requester) = value.get("requester") {
                if !(self.alive)(requester["pid"].as_u64()?, requester["startMs"].as_u64()?) { return None; }
            }
            Some(Row { session: value["session"].as_str().map(str::to_owned) })
        }).collect()
    }

    fn parked(&self) -> Vec<Ticket> {
        let mut rows: Vec<Ticket> = files(&self.root.join(PARKED)).into_iter().filter_map(|path| {
            let ticket = fs::read(&path).ok().and_then(|bytes| Ticket::read(&bytes));
            match ticket {
                Some(ticket) if (self.alive)(ticket.pid, ticket.start_ms) => Some(ticket),
                _ => { let _ = fs::remove_file(&path); None }
            }
        }).collect();
        rows.sort_by_key(|ticket| (ticket.arrived_ms, ticket.pid));
        rows
    }

    fn park(&self, ticket: &Ticket) {
        let directory = self.root.join(PARKED);
        if fs::create_dir_all(&directory).is_err() { return; }
        let staged = directory.join(format!(".{}.tmp", ticket.name()));
        if fs::write(&staged, ticket.write()).is_ok() && fs::rename(&staged, directory.join(ticket.name())).is_err() { let _ = fs::remove_file(&staged); }
    }

    fn unpark(&self, ticket: &Ticket) { let _ = fs::remove_file(self.root.join(PARKED).join(ticket.name())); }

    fn abandoned(&self) -> bool { (self.parent)() != self.started_under }

    fn announce(&self) { (self.announce)(); }

    fn sleep(&self, milliseconds: u64) { std::thread::sleep(std::time::Duration::from_millis(milliseconds)); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
