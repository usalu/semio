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

    /// 🔁️ Rechecks the original physical image and receipt under the live read leases.
    pub fn recheck(&self, cancelled: &dyn Fn() -> bool) -> Result<(), GraphReservationError> { self.0.recheck(cancelled) }
}

/// 🧾️ Observes the existing Products receipt and physical image while their read leases remain live.
pub fn observe_existing_repository_products<R>(budget_root: &Path, backend: GraphStoreBackend, deadline: Instant,
    cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str),
    body: impl FnOnce(&ProductsObservation<'_>) -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
    read_repository_charge(budget_root, backend, deadline, cancelled, progress, false, Charge::Products, |read| body(&ProductsObservation(read)))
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
