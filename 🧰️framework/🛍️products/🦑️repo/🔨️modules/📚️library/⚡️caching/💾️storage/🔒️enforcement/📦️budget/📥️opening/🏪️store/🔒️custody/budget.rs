//! 🧮️ Observes the existing partition receipts financing a repository graph read.

use crate::{observation_error, GraphReservationError, GraphStoreBackend, GraphStoreRead};
use crate::reservation::Charge;
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_repo_cache_budget::{BudgetError, RepositoryBudget};
use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

/// 🔏️ Returns a graph projection while the physical receipt ledger and both partition owners agree.
pub fn read_existing_repository_graph<R>(budget_root: &Path, backend: GraphStoreBackend, deadline: Instant,
    cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str),
    body: impl FnOnce(&GraphStoreRead<'_>) -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
    read_repository_charge(budget_root, backend, deadline, cancelled, progress, false, Charge::Graph, body)
}

/// 🔑️ Adds proof that the existing namespace has completed maintenance for the running boot.
pub fn read_settled_repository_graph<R>(budget_root: &Path, backend: GraphStoreBackend, deadline: Instant,
    cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str),
    body: impl FnOnce(&GraphStoreRead<'_>) -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
    read_repository_charge(budget_root, backend, deadline, cancelled, progress, true, Charge::Graph, body)
}

/// 📦️ A read-only observation of the admitted Products artifact allowance.
pub struct ProductsObservation<'a>(&'a GraphStoreRead<'a>);

impl ProductsObservation<'_> {
    /// 🧮️ Returns the Products artifact allowance after the persistent-state charge.
    pub fn allowance(&self) -> u64 { self.0.allowance() }

    /// 📊️ Counts action entries and the bytes of actions and blobs under the Products read leases.
    pub fn task_cache_usage(&self, relative: &str, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(u64)) -> Result<(std::path::PathBuf, u64, u64), GraphReservationError> {
        self.recheck(cancelled)?;
        let root = self.0.admitted_root();
        let workspace = Workspace::new(root).map_err(observation_error)?;
        let (entries, records) = directory_usage(&workspace, &format!("{relative}/ac"), 0, cancelled, progress)?;
        let (_, blobs) = directory_usage(&workspace, &format!("{relative}/cas"), entries, cancelled, progress)?;
        self.recheck(cancelled)?;
        Ok((root.join(relative), entries, records.checked_add(blobs).ok_or(GraphReservationError::Invalid)?))
    }

    /// 🔁️ Rechecks the original physical image and receipt under the live read leases.
    pub fn recheck(&self, cancelled: &dyn Fn() -> bool) -> Result<(), GraphReservationError> { self.0.recheck(cancelled) }
}

fn directory_usage(workspace: &Workspace, relative: &str, offset: u64, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(u64)) -> Result<(u64, u64), GraphReservationError> {
    let mut pending = vec![relative.to_owned()];
    let mut count = 0u64;
    let mut bytes = 0u64;
    while let Some(path) = pending.pop() {
        let Some(directory) = workspace.entry_facts(&path, cancelled).map_err(observation_error)? else {
            if path == relative { break; }
            return Err(GraphReservationError::Changed);
        };
        if !directory.directory { return Err(GraphReservationError::Unsupported); }
        for name in workspace.physical_names(&path, cancelled).map_err(observation_error)? {
            let child = format!("{path}/{name}");
            let facts = workspace.entry_facts(&child, cancelled).map_err(observation_error)?.ok_or(GraphReservationError::Changed)?;
            if facts.directory {
                pending.push(child);
            } else {
                count = count.checked_add(1).ok_or(GraphReservationError::Invalid)?;
                bytes = bytes.checked_add(facts.byte_length()).ok_or(GraphReservationError::Invalid)?;
                if count % 256 == 0 { progress(offset.saturating_add(count)); }
            }
        }
        if workspace.entry_facts(&path, cancelled).map_err(observation_error)? != Some(directory) {
            return Err(GraphReservationError::Changed);
        }
    }
    Ok((count, bytes))
}

/// 🧾️ Observes the existing Products receipt and physical image while their read leases remain live.
pub fn observe_existing_repository_products<R>(budget_root: &Path, backend: GraphStoreBackend, deadline: Instant,
    cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str),
    body: impl FnOnce(&ProductsObservation<'_>) -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
    read_repository_charge(budget_root, backend, deadline, cancelled, progress, false, Charge::Products, |read| body(&ProductsObservation(read)))
}

/// 📦️ Observes the admitted Products store only after boot maintenance has settled.
pub fn observe_settled_repository_products<R>(budget_root: &Path, backend: GraphStoreBackend, deadline: Instant,
    cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str),
    body: impl FnOnce(&ProductsObservation<'_>) -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
    read_repository_charge(budget_root, backend, deadline, cancelled, progress, true, Charge::Products, |read| body(&ProductsObservation(read)))
}

pub(crate) fn read_repository_charge<R>(budget_root: &Path, backend: GraphStoreBackend, deadline: Instant,
    cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str), settled_boot: bool, charge:Charge,
    body: impl FnOnce(&GraphStoreRead<'_>) -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
    use GraphReservationError::{Cancelled, Changed, Invalid, Unavailable};
    let cancelled = || cancelled() || Instant::now() >= deadline;
    if cancelled() { return Err(Cancelled); }
    let directory = Workspace::new(budget_root).map_err(observation_error)?;
    let root = directory.root_identity().map_err(observation_error)?;
    let mut capacities = BTreeMap::new();
    let mut records = Vec::new();
    for (id, partition) in RepositoryBudget::image_directories() {
        let path = format!("{}/image.json", partition.strip_prefix(".cache/b/").ok_or(Invalid)?);
        progress(&path);
        let facts = directory.entry_facts(&path, &cancelled).map_err(observation_error)?.ok_or(Unavailable)?;
        if facts.directory || facts.link_count() != 1 || facts.byte_length() > 4096 { return Err(Unavailable); }
        let bytes = crate::reservation::read(&directory, &path, 4096, &facts, &cancelled)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| Invalid)?;
        let receipt = parse_bounded_buffer(text, JsonBufferBounds::for_bytes(4096), &cancelled)
            .map_err(|_| if cancelled() { Cancelled } else { Invalid })?;
        capacities.insert(id.to_owned(), receipt["maximumPhysicalBytes"].as_u64().ok_or(Invalid)?);
        records.push((path, facts));
    }
    let budget = RepositoryBudget::for_existing_images(&capacities, &cancelled)
        .map_err(|error| match error { BudgetError::Invalid => Invalid, BudgetError::Cancelled => Cancelled })?;
    let result = crate::request::read_budgeted_repository_charge(&budget, charge, budget_root, backend, deadline, &cancelled, progress, settled_boot, body)?;
    for (path, facts) in records {
        if directory.entry_facts(&path, &cancelled).map_err(observation_error)? != Some(facts) { return Err(Changed); }
    }
    if Workspace::new(budget_root).and_then(|current| current.root_identity()).map_err(observation_error)? != root { return Err(Changed); }
    if cancelled() { return Err(Cancelled); }
    Ok(result)
}

#[cfg(test)]
#[path = "🧪️tests/task_usage.rs"]
mod task_usage_tests;
