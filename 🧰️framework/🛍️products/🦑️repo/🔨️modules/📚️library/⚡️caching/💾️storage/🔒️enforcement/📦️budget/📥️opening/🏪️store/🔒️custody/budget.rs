//! 🧮️ Observes the existing partition receipts financing a repository graph read.

use crate::{GraphStoreBackend, GraphStoreRead, JournalCustody};
use semio_framework_repo_cache_store::{observation_error, read_charge_record, Charge, GraphReservationError};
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
    read_repository_charge(budget_root, backend, deadline, cancelled, progress, false, Charge::Graph, JournalCustody::Snapshot, body)
}

/// 🔑️ Adds proof that the existing namespace has completed maintenance for the running boot.
pub fn read_settled_repository_graph<R>(budget_root: &Path, backend: GraphStoreBackend, deadline: Instant,
    cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str),
    body: impl FnOnce(&GraphStoreRead<'_>) -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
    read_repository_charge(budget_root, backend, deadline, cancelled, progress, true, Charge::Graph, JournalCustody::Snapshot, body)
}

/// 📦️ A read-only observation of the admitted Products artifact allowance.
pub struct ProductsObservation<'a>(&'a GraphStoreRead<'a>);

impl ProductsObservation<'_> {
    /// 🧮️ Returns the Products artifact allowance: the whole filesystem of the image, the machine state lives in its own `state` image.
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

    /// 🧾️ Reads one bounded action record under the original Products leases.
    pub fn task_cache_entry(&self, relative: &str, key: &str, maximum: u64,
        cancelled: &dyn Fn() -> bool) -> Result<(std::path::PathBuf, Option<Vec<u8>>), GraphReservationError> {
        if key.len() != 64 || !key.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f')) {
            return Err(GraphReservationError::Invalid);
        }
        self.recheck(cancelled)?;
        let root = self.0.admitted_root();
        let workspace = Workspace::new(root).map_err(observation_error)?;
        let path = format!("{relative}/ac/{}/{key}.json", &key[..2]);
        let entry = workspace.entry_facts(&path, cancelled).ok().flatten()
            .filter(|facts| !facts.directory && facts.byte_length() <= maximum)
            .and_then(|facts| read_charge_record(&workspace, &path, maximum, &facts, cancelled).ok());
        self.recheck(cancelled)?;
        Ok((root.join(relative), entry))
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
    read_repository_charge(budget_root, backend, deadline, cancelled, progress, false, Charge::Products, JournalCustody::Snapshot, |read| body(&ProductsObservation(read)))
}

/// 📦️ Observes the admitted Products store only after boot maintenance has settled.
pub fn observe_settled_repository_products<R>(budget_root: &Path, backend: GraphStoreBackend, deadline: Instant,
    cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str),
    body: impl FnOnce(&ProductsObservation<'_>) -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
    read_repository_charge(budget_root, backend, deadline, cancelled, progress, true, Charge::Products, JournalCustody::Snapshot, |read| body(&ProductsObservation(read)))
}

/// 🔒️ Whether a read of one charge needs the published image of a partition: the charged partition and the essential images, never an unrelated partition whose image this machine lacks.
pub(crate) fn needs_image(id: &str, charge: Charge) -> bool {
    RepositoryBudget::essential_partitions().any(|essential| essential == id) || id == match charge { Charge::Graph => "graph", Charge::Diagnostics => "diagnostics", Charge::Products => "products" }
}

/// 🎯️ The missing image a refusal names: the partition the read is about when it is among them, else the first missing essential one, so a graph read never blames an unrelated partition while its own store is unborn.
pub(crate) fn blamed_image(missing: &[&'static str], charge: Charge) -> Option<&'static str> {
    let own = match charge { Charge::Graph => "graph", Charge::Diagnostics => "diagnostics", Charge::Products => "products" };
    missing.iter().copied().find(|id| *id == own).or_else(|| missing.first().copied())
}

pub(crate) fn read_repository_charge<R>(budget_root: &Path, backend: GraphStoreBackend, deadline: Instant,
    cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str), settled_boot: bool, charge:Charge, journal:JournalCustody,
    body: impl FnOnce(&GraphStoreRead<'_>) -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
    use GraphReservationError::{Cancelled, Changed, Invalid, Unavailable};
    let cancelled = || cancelled() || Instant::now() >= deadline;
    if cancelled() { return Err(Cancelled); }
    let directory = Workspace::new(budget_root).map_err(observation_error)?;
    let root = directory.root_identity().map_err(observation_error)?;
    let mut capacities = BTreeMap::new();
    let mut records = Vec::new();
    let mut missing = Vec::new();
    for (id, partition) in RepositoryBudget::partition_directories() {
        let path = format!("{}/image.json", partition.strip_prefix(".cache/b/").ok_or(Invalid)?);
        progress(&path);
        let Some(facts) = directory.entry_facts(&path, &cancelled).map_err(observation_error)? else {
            if needs_image(id, charge) { missing.push(id); }
            continue;
        };
        if facts.directory || facts.link_count() != 1 || facts.byte_length() > 4096 { return Err(Unavailable(semio_framework_repo_cache_store::UnavailableCheck::ImageReceiptShape)); }
        let bytes = read_charge_record(&directory, &path, 4096, &facts, &cancelled)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| Invalid)?;
        let receipt = parse_bounded_buffer(text, JsonBufferBounds::for_bytes(4096), &cancelled)
            .map_err(|_| if cancelled() { Cancelled } else { Invalid })?;
        capacities.insert(id.to_owned(), receipt["maximumPhysicalBytes"].as_u64().ok_or(Invalid)?);
        records.push((path, facts));
    }
    if let Some(id) = blamed_image(&missing, charge) { return Err(GraphReservationError::ImageMissing(id)); }
    let budget = RepositoryBudget::for_existing_partitions(&capacities, &cancelled)
        .map_err(|error| match error { BudgetError::Invalid => Invalid, BudgetError::Cancelled => Cancelled })?;
    let result = crate::request::read_budgeted_repository_charge(&budget, charge, journal, budget_root, backend, deadline, &cancelled, progress, settled_boot, body)?;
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

#[cfg(test)]
mod image_need_tests {
    use super::*;

    #[test]
    fn a_read_needs_its_own_and_the_essential_images_but_never_an_unrelated_one() {
        assert!(needs_image("graph", Charge::Graph) && needs_image("rust", Charge::Graph) && needs_image("leases", Charge::Graph));
        assert!(!needs_image("products", Charge::Graph) && !needs_image("diagnostics", Charge::Graph));
        assert!(needs_image("products", Charge::Products) && !needs_image("graph", Charge::Products));
    }

    #[test]
    fn a_refusal_blames_the_partition_of_the_read_before_an_unrelated_essential_one() {
        assert_eq!(blamed_image(&["rust", "graph"], Charge::Graph), Some("graph"));
        assert_eq!(blamed_image(&["rust", "leases"], Charge::Graph), Some("rust"));
        assert_eq!(blamed_image(&["rust", "products"], Charge::Products), Some("products"));
        assert_eq!(blamed_image(&[], Charge::Graph), None);
    }
}
