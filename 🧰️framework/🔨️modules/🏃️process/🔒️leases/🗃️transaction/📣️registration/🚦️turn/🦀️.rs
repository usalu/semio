//! 🚦️ Observes the current physical queue before trying a registered reader’s transaction.

use super::{check, named_identity, QueueRegistration, Refusal};
use crate::fairness::{may_proceed, FairnessPolicy, LeaseMode, Predecessor, QueuePriority, Request};
use crate::{database_path, LeaseReadTransaction, QueueTicket};
use std::path::Path;
use semio_framework_filesystem_workspace::{Error, ErrorKind, IndexedRead, Workspace, MAXIMUM_FILE_BYTES};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

fn observation(error: Error) -> Refusal {
    match error.kind {
        ErrorKind::Cancelled => Refusal::Cancelled,
        ErrorKind::Busy | ErrorKind::Conflict => Refusal::Busy,
        _ => Refusal::Unavailable,
    }
}

fn read_row(directory: &Workspace, name: &str, cancelled: &dyn Fn() -> bool) -> Result<Option<Vec<u8>>, Refusal> {
    let Some(facts) = directory.entry_facts(name, cancelled).map_err(observation)? else { return Ok(None); };
    if facts.directory || facts.byte_length() > MAXIMUM_FILE_BYTES as u64 { return Err(Refusal::Invalid); }
    let mut bytes = Vec::with_capacity(facts.byte_length() as usize);
    match directory.observe_entry_bytes(name, MAXIMUM_FILE_BYTES as u64, &facts, cancelled, &mut |chunk| bytes.extend_from_slice(chunk)).map_err(observation)? {
        IndexedRead::Missing => Ok(None),
        IndexedRead::Stale => Err(Refusal::Busy),
        IndexedRead::Observed => Ok(Some(bytes)),
    }
}

fn predecessor(ticket: &QueueTicket, bytes: &[u8]) -> Option<Predecessor> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    let fields = value.as_object()?;
    if fields.keys().any(|key| !matches!(key.as_str(), "version" | "pid" | "mode" | "sharedCohort" | "priority" | "yielding")) ||
        value["version"].as_u64() != Some(1) || value["pid"].as_u64() != Some(ticket.pid()) {
        return None;
    }
    let mode = match value["mode"].as_str()? { "shared" => LeaseMode::Shared, "exclusive" => LeaseMode::Exclusive, _ => return None };
    let priority = match fields.get("priority") {
        None => QueuePriority::Agent,
        Some(p) if p == "interactive" => QueuePriority::Interactive,
        Some(p) if p == "background" => QueuePriority::Background,
        _ => return None,
    };
    let yielding = match fields.get("yielding") {
        None => false,
        Some(Value::Bool(true)) => true,
        _ => return None,
    };
    Predecessor::observed(mode, value["sharedCohort"].as_bool()?, yielding, ticket.arrived_at_ms(), priority).ok()
}

/// 🧷️ Borrows a queue registration holding the kernel read transaction for one named resource.
pub struct QueuedRead<'a> {
    registration: &'a QueueRegistration,
    transaction: &'a LeaseReadTransaction,
}

impl QueuedRead<'_> {
    /// 🪢️ Borrows this live transaction for a shorter nested observation.
    pub fn reborrow(&self) -> QueuedRead<'_> {
        QueuedRead { registration: self.registration, transaction: self.transaction }
    }

    /// 🔍️ Checks the namespace, resource key and current physical database against the acquired transaction.
    pub fn covers(&self, directory: &Path, resource: &str) -> bool {
        directory == self.registration.directory && resource == self.registration.resource &&
            database_path(directory, resource).and_then(|path| named_identity(&path)) == Ok(self.transaction.identity)
    }
}

impl QueueRegistration {
    /// 🔑️ Issues a borrowed grant only while the original queued data transaction is live.
    pub fn try_grant(&mut self, cancelled: &dyn Fn() -> bool) -> Result<Option<QueuedRead<'_>>, Refusal> {
        if !self.try_read(cancelled)? { return Ok(None); }
        let transaction = self.data.as_ref().ok_or(Refusal::Invalid)?;
        let grant = QueuedRead { registration: self, transaction };
        if !grant.covers(&self.directory, &self.resource) { return Err(Refusal::Invalid); }
        Ok(Some(grant))
    }

    /// 🚪️ Tries one queue turn and retains the actual data transaction until this registration closes.
    fn try_read(&mut self, cancelled: &dyn Fn() -> bool) -> Result<bool, Refusal> {
        check(cancelled)?;
        let entry = self.entry.as_ref().ok_or(Refusal::Invalid)?;
        if named_identity(&entry.path)? != entry.identity { return Err(Refusal::Invalid); }
        let policy = FairnessPolicy::authored(std::env::var_os("SEMIO_LEASE_ORDER_POLICY").as_deref())?;
        if !policy.queued_with_resource_leases { return Err(Refusal::Unavailable); }
        let path = entry.path.parent().ok_or(Refusal::Invalid)?;
        let directory = Workspace::new(path).map_err(observation)?;
        let verify_own = || -> Result<(), Refusal> {
            if named_identity(&entry.path)? != entry.identity ||
                read_row(&directory, self.ticket.name(), cancelled)?.as_deref() != Some(self.payload.as_slice()) {
                return Err(Refusal::Invalid);
            }
            Ok(())
        };
        verify_own()?;
        if self.data.is_some() { return Ok(true); }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| Refusal::Invalid)?.as_millis().try_into().map_err(|_| Refusal::Invalid)?;
        let request = Request { mode: LeaseMode::Shared, shared_cohort: true, yielding: false, holds_shared: false };
        let mut own = false;
        for row in std::fs::read_dir(path).map_err(|_| Refusal::Unavailable)? {
            check(cancelled)?;
            let name = row.map_err(|_| Refusal::Unavailable)?.file_name().into_string().map_err(|_| Refusal::Invalid)?;
            let ticket = QueueTicket::parse(&name)?;
            if ticket == self.ticket { own = true; continue; }
            if ticket.name() > self.ticket.name() { continue; }
            let bytes = match read_row(&directory, &name, cancelled) {
                Ok(Some(bytes)) => bytes,
                Ok(None) => continue,
                Err(Refusal::Busy) => return Ok(false),
                Err(error) => return Err(error),
            };
            let ahead = predecessor(&ticket, &bytes).unwrap_or_else(|| Predecessor::unreadable(now));
            if !may_proceed(request, &[ahead], now, &self.resource, policy, cancelled)? { return Ok(false); }
        }
        if !own { return Err(Refusal::Invalid); }
        let held = match LeaseReadTransaction::try_existing(&self.directory, &self.resource, cancelled) {
            Ok(held) => held,
            Err(Refusal::Busy) => return Ok(false),
            Err(error) => return Err(error),
        };
        verify_own()?;
        check(cancelled)?;
        self.data = Some(held);
        Ok(true)
    }
}
