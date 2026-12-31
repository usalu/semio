//! 🧾️ Compares a staged operation claim with the actor-owned source roster in bounded turns.

use super::{CatalogSourceCustody, CatalogSourceScope};
use semio_framework_blob_folder::{BlobError, BlobFolder, BlobProgress, BlobRead, OwnedBlobSource};
use semio_framework_replication_mutation::{byte_link, byte_links, ByteReference, ByteTreeReader, StoredReference, BYTE_CHUNK_BYTES, BYTE_NODE_CHILDREN};
use std::{collections::HashSet, mem::size_of};

/// 🪪️ A host adapter supplies values from its immutable, authenticated group claim and port.
pub trait CatalogClaim: Copy {
    fn document(&self) -> &str;
    fn port_document(&self) -> &str;
    fn actor_generation(&self) -> u64;
    fn port_actor_generation(&self) -> u64;
    fn plugin(&self) -> &str;
    fn port_plugin(&self) -> &str;
    fn instance(&self) -> u32;
    fn port_instance(&self) -> u32;
    fn pick(&self) -> &str;
    fn operation(&self) -> u64;
    fn operation_generation(&self) -> u64;
    fn reference(&self) -> StoredReference;
}

/// 🪪️ A borrowed host claim view. Only the actor adapter authenticates its source.
#[derive(Clone, Copy)]
pub struct CatalogClaimView<'a> {
    pub document: &'a str, pub port_document: &'a str,
    pub actor_generation: u64, pub port_actor_generation: u64,
    pub plugin: &'a str, pub port_plugin: &'a str,
    pub instance: u32, pub port_instance: u32, pub pick: &'a str,
    pub operation: u64, pub operation_generation: u64,
    pub mutation_id: &'a str, pub edit_id: &'a [u8], pub reference: StoredReference,
    pub source_address: usize, pub source_extent: usize, pub source_range_start: usize, pub source_generation: usize, pub binding: [u8; 32],
}
impl CatalogClaim for CatalogClaimView<'_> {
    fn document(&self) -> &str { self.document }
    fn port_document(&self) -> &str { self.port_document }
    fn actor_generation(&self) -> u64 { self.actor_generation }
    fn port_actor_generation(&self) -> u64 { self.port_actor_generation }
    fn plugin(&self) -> &str { self.plugin }
    fn port_plugin(&self) -> &str { self.port_plugin }
    fn instance(&self) -> u32 { self.instance }
    fn port_instance(&self) -> u32 { self.port_instance }
    fn pick(&self) -> &str { self.pick }
    fn operation(&self) -> u64 { self.operation }
    fn operation_generation(&self) -> u64 { self.operation_generation }
    fn reference(&self) -> StoredReference { self.reference }
}

/// 🧷️ Implements roster access for a host-owned opaque newtype around a claim view.
#[macro_export]
macro_rules! catalog_claim_view {
    ($name:ident) => {
        /// 🧾️ A claim whose private constructor is held by the native actor adapter.
        #[derive(Clone, Copy)]
        pub struct $name<'a>($crate::CatalogClaimView<'a>);
        impl $name<'_> { pub fn view(&self) -> $crate::CatalogClaimView<'_> { self.0 } }
        impl $crate::CatalogClaim for $name<'_> {
            fn document(&self) -> &str { self.0.document }
            fn port_document(&self) -> &str { self.0.port_document }
            fn actor_generation(&self) -> u64 { self.0.actor_generation }
            fn port_actor_generation(&self) -> u64 { self.0.port_actor_generation }
            fn plugin(&self) -> &str { self.0.plugin }
            fn port_plugin(&self) -> &str { self.0.port_plugin }
            fn instance(&self) -> u32 { self.0.instance }
            fn port_instance(&self) -> u32 { self.0.port_instance }
            fn pick(&self) -> &str { self.0.pick }
            fn operation(&self) -> u64 { self.0.operation }
            fn operation_generation(&self) -> u64 { self.0.operation_generation }
            fn reference(&self) -> $crate::CatalogStoredReference { self.0.reference }
        }
    };
}

/// 🧮️ One next physical roster comparison and its upper-bound charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogRosterDemand { pub copy_bytes: usize, pub work: u64 }

/// 🔎️ Borrows custody and the exact claim while scanning one scope or roster part per turn.
pub struct CatalogRosterSearch<'a, C: CatalogClaim> {
    custody: &'a CatalogSourceCustody,
    scope: &'a CatalogSourceScope,
    claim: C,
    entry: usize,
    field: u8,
    offset: usize,
    allowed: usize,
    complete: bool,
}

/// 🚦️ Reports a still-running scan, a private-source probe, or an exact miss.
pub enum CatalogRosterStep<'a, C: CatalogClaim> { Progress, Match(CatalogRootProbe<'a, C>), Missing }

impl CatalogSourceCustody {
    /// 🔎️ Starts a borrow-scoped roster search; only the host adapter can authenticate its claim.
    pub fn search_reference<'a, C: CatalogClaim>(&'a self, scope: &'a CatalogSourceScope, claim: C) -> CatalogRosterSearch<'a, C> {
        CatalogRosterSearch { custody: self, scope, claim, entry: 0, field: 0, offset: 0, allowed: 0, complete: false }
    }
}

impl<'a, C: CatalogClaim> CatalogRosterSearch<'a, C> {
    /// 📏️ Bounds one turn before its caller authorizes the operation.
    pub fn next_demand(&self) -> CatalogRosterDemand {
        CatalogRosterDemand { copy_bytes: size_of::<Self>() + 4 * 64, work: 1 + 4 * 64 }
    }

    /// ⏭️ Advances one comparison after the caller has paid the quoted demand.
    pub fn step(&mut self) -> CatalogRosterStep<'a, C> {
        if self.complete { return CatalogRosterStep::Missing; }
        let custody: &'a CatalogSourceCustody = self.custody;
        let Some(entry) = custody.entries.get(self.entry) else { self.complete = true; return CatalogRosterStep::Missing; };
        let scope = self.scope;
        if self.field == 0 {
            let same = scope.generation == entry.scope.generation && scope.generation == self.claim.actor_generation() &&
                scope.generation == self.claim.port_actor_generation() && scope.instance == entry.scope.instance &&
                scope.instance == self.claim.instance() && scope.instance == self.claim.port_instance() &&
                scope.operation == entry.scope.operation && scope.operation == self.claim.operation() &&
                scope.operation_generation == entry.scope.operation_generation && scope.operation_generation == self.claim.operation_generation();
            if !same { self.next_entry(); } else { self.field = 1; }
            return CatalogRosterStep::Progress;
        }
        if self.field <= 3 {
            let parts = match self.field {
                1 => [scope.document.as_str(), entry.scope.document.as_str(), self.claim.document(), self.claim.port_document()],
                2 => [scope.plugin.as_str(), entry.scope.plugin.as_str(), self.claim.plugin(), self.claim.port_plugin()],
                _ => [scope.pick.as_str(), entry.scope.pick.as_str(), self.claim.pick(), self.claim.pick()],
            };
            let length = parts[0].len();
            if parts.iter().any(|part| part.len() != length) || self.offset > length { self.next_entry(); return CatalogRosterStep::Progress; }
            let end = length.min(self.offset + 64);
            let equal = parts[1..].iter().all(|part| part.as_bytes()[self.offset..end] == parts[0].as_bytes()[self.offset..end]);
            if !equal { self.next_entry(); } else if end == length { self.field += 1; self.offset = 0; } else { self.offset = end; }
            return CatalogRosterStep::Progress;
        }
        let Some(reference) = entry.allowed_roster.get(self.allowed).copied() else { self.next_entry(); return CatalogRosterStep::Progress; };
        self.allowed += 1;
        if reference == self.claim.reference() {
            if let StoredReference::Bytes(file) = reference {
                self.complete = true;
                return CatalogRosterStep::Match(CatalogRootProbe { scope, claim: self.claim, source: &entry.source, file });
            }
        }
        CatalogRosterStep::Progress
    }

    fn next_entry(&mut self) { self.entry += 1; self.field = 0; self.offset = 0; self.allowed = 0; }
}

/// 🧪️ Retains the exact private source and claim while a worker verifies one root.
pub struct CatalogRootProbe<'a, C: CatalogClaim> {
    scope: &'a CatalogSourceScope,
    claim: C,
    source: &'a OwnedBlobSource,
    file: ByteReference,
}

impl<'a, C: CatalogClaim> CatalogRootProbe<'a, C> {
    /// 📥️ Verifies root presence on an I/O worker; absence and errors retain this probe for retry.
    pub fn check_on_worker(&self) -> Result<Option<CatalogRootPresent<'a, C>>, BlobError> {
        Ok(self.source.contains(&self.file.root)?.then_some(CatalogRootPresent { scope: self.scope, claim: self.claim, _source: self.source, file: self.file }))
    }
}

/// 📍️ Proves one scoped root was present; it does not prove a secured tree or archive.
pub struct CatalogRootPresent<'a, C: CatalogClaim> {
    scope: &'a CatalogSourceScope,
    claim: C,
    _source: &'a OwnedBlobSource,
    file: ByteReference,
}

/// 📏️ Schema-derived maximum live frontier and distinct nodes for a full byte-tree walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogTreeBounds { pub frontier_links: usize, pub distinct_links: usize, pub blob_bytes: usize }

impl<C: CatalogClaim> CatalogRootPresent<'_, C> {
    pub fn scope(&self) -> &CatalogSourceScope { self.scope }
    pub fn claim(&self) -> C { self.claim }
    pub fn reference(&self) -> ByteReference { self.file }

    /// 📏️ Quotes schema-bounded tree work before scheduling the I/O worker.
    pub fn tree_bounds(&self) -> Result<CatalogTreeBounds, BlobError> {
        let frontier_links = ByteTreeReader::range_demand(&self.file, 0, self.file.byte_size).map_err(|_| BlobError::Malformed(self.file.root))?.frontier_links.max(1);
        let mut level = self.file.byte_size.div_ceil(BYTE_CHUNK_BYTES as u64) as usize;
        let mut distinct_links = level;
        while level > 1 { level = level.div_ceil(BYTE_NODE_CHILDREN); distinct_links += level; }
        Ok(CatalogTreeBounds { frontier_links, distinct_links, blob_bytes: BYTE_CHUNK_BYTES })
    }

    /// 🌳️ Checks and durably copies the exact private byte tree on a cancellable I/O worker.
    pub fn secure_on_worker<'d>(&self, destination: &'d BlobFolder, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(BlobProgress)) -> Result<CatalogSecuredTree<'_, 'd, C>, BlobError> {
        if cancelled() { return Err(BlobError::Cancelled); }
        let root = byte_link(&self.file).map_err(|_| BlobError::Malformed(self.file.root))?;
        let bounds = self.tree_bounds()?;
        let frontier_limit = bounds.frontier_links;
        let node_limit = bounds.distinct_links;
        let mut pending = Vec::new();
        pending.try_reserve_exact(frontier_limit).map_err(|_| BlobError::from(std::io::Error::other("byte tree frontier allocation refused")))?;
        let mut visited = HashSet::new();
        visited.try_reserve(node_limit).map_err(|_| BlobError::from(std::io::Error::other("byte tree index allocation refused")))?;
        pending.push(root);
        let mut batch = destination.batch();
        let mut bytes_written = 0u64;
        while let Some(link) = pending.pop() {
            if cancelled() { return Err(BlobError::Cancelled); }
            if visited.contains(&link) { continue; }
            if visited.len() == node_limit { return Err(BlobError::Malformed(link.hash)); }
            visited.insert(link);
            let bytes = match self._source.read(&link.hash)? { BlobRead::Present(bytes) => bytes, BlobRead::Pending => return Err(BlobError::Missing(link.hash)) };
            let children = byte_links(&link, &bytes).map_err(|_| BlobError::Malformed(link.hash))?;
            if children.len() > frontier_limit.saturating_sub(pending.len()) { return Err(BlobError::Malformed(link.hash)); }
            pending.extend(children.into_iter().rev());
            batch.put(&link.hash, &bytes)?;
            bytes_written += bytes.len() as u64;
            progress(BlobProgress { completed: visited.len(), total: visited.len() + pending.len() + 1, bytes: bytes_written });
        }
        if cancelled() { return Err(BlobError::Cancelled); }
        batch.commit()?;
        if cancelled() { return Err(BlobError::Cancelled); }
        progress(BlobProgress { completed: visited.len() + 1, total: visited.len() + 1, bytes: bytes_written });
        Ok(CatalogSecuredTree { scope: self.scope, claim: self.claim, _source: self._source, destination, file: self.file })
    }
}

/// 🔐️ A full typed byte tree durably copied to one exact folder; archive admission remains separate.
pub struct CatalogSecuredTree<'a, 'd, C: CatalogClaim> {
    scope: &'a CatalogSourceScope, claim: C, _source: &'a OwnedBlobSource, destination: &'d BlobFolder, file: ByteReference,
}
impl<C: CatalogClaim> CatalogSecuredTree<'_, '_, C> {
    pub fn scope(&self) -> &CatalogSourceScope { self.scope }
    pub fn claim(&self) -> C { self.claim }
    pub fn reference(&self) -> ByteReference { self.file }
    pub fn matches_destination(&self, destination: &BlobFolder) -> bool { std::ptr::eq(self.destination, destination) }
}

#[cfg(test)]
#[path = "🧪️membership.rs"]
mod tests;
