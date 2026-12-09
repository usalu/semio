//! ✍️ Opens the existing graph store for the native generation writer: the three original read grants stay held while exclusive resource leases are taken under the machine lease namespace.

use crate::{GraphStoreBackend, GraphStoreRead, JournalCustody};
use semio_framework_repo_cache_store::{Charge, GraphMarker, GraphReservationError};
use semio_framework_process_lease_transaction::{LeaseTransactionError, LeaseWriteTransaction};
use std::path::Path;
use std::time::Instant;

/// 🔑️ An exclusive resource lease of the original lease namespace; dropping it gives the resource back.
pub struct GraphLeaseHold(LeaseWriteTransaction);

impl GraphLeaseHold {
    /// 🧷️ Whether the lease still covers the original named resource.
    pub fn original(&self) -> bool { self.0.original() }
}

/// ✍️ The admitted graph store of one native writer.
pub struct GraphGenerationWriter<'a> { store: &'a GraphStoreRead<'a> }

impl GraphGenerationWriter<'_> {
    /// 💽️ The mounted root of the graph store.
    pub fn root(&self) -> &Path { self.store.admitted_root() }

    /// 🔁️ Rechecks the physical image, the receipt and the original journal.
    pub fn recheck(&self, cancelled: &dyn Fn() -> bool) -> Result<(), GraphReservationError> { self.store.recheck(cancelled) }

    /// 🔑️ Takes the exclusive lease of a resource now, or answers `None` while another holder has it.
    pub fn try_hold(&self, resource: &str, cancelled: &dyn Fn() -> bool) -> Result<Option<GraphLeaseHold>, GraphReservationError> {
        self.store.recheck(cancelled)?;
        match LeaseWriteTransaction::try_acquire(self.store.lease_namespace(), resource, cancelled) {
            Ok(transaction) => Ok(Some(GraphLeaseHold(transaction))),
            Err(LeaseTransactionError::Busy) => Ok(None),
            Err(LeaseTransactionError::Cancelled) => Err(GraphReservationError::Cancelled),
            Err(LeaseTransactionError::Invalid) => Err(GraphReservationError::Invalid),
            Err(LeaseTransactionError::Unavailable) => Err(GraphReservationError::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::LeaseTransaction)),
        }
    }
}

/// ✍️ Runs a writer body over the existing current-format graph store after boot maintenance settled; the grants stay held until it returns.
pub fn write_existing_repository_graph<R>(budget_root: &Path, backend: GraphStoreBackend, deadline: Instant, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str),
    body: impl FnOnce(&GraphGenerationWriter<'_>) -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
    crate::budget::read_repository_charge(budget_root, backend, deadline, cancelled, progress, true, Charge::Graph, JournalCustody::Held, |store| {
        if store.read_graph_marker(cancelled)? != GraphMarker::Current { return Err(GraphReservationError::Unsupported); }
        body(&GraphGenerationWriter { store })
    })
}
