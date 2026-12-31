//! 🧷️ Joins one authenticated port/group claim to the private catalog source roster.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::retained_clone_grant_admits};
use semio_os_store_backbone::atomic_transport::{document_binding, AtomicPortScope, atomic_accumulator::AtomicGroupReference};
use semio_os_store_sync::CatalogSourceScope;
pub use semio_os_store_sync_folder::{CatalogClaimView, CatalogRosterSearch, CatalogRosterStep, CatalogSourceCustody};

semio_os_store_sync_folder::catalog_claim_view!(ScopedCatalogClaim);

/// 🔎️ A paid actor-side search tied to one immutable authenticated group claim.
pub struct ScopedCatalogRoster<'a> { search: CatalogRosterSearch<'a, ScopedCatalogClaim<'a>> }
impl<'a> ScopedCatalogRoster<'a> {
    /// 🎟️ Requires the exact live actor generation and port binding before borrowing custody.
    pub fn begin(custody: &'a CatalogSourceCustody, scope: &'a CatalogSourceScope, port: &'a AtomicPortScope, claim: &'a AtomicGroupReference<'a>, actor_generation: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() }; if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }; let origin = claim.origin().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "atomic claim has no catalog origin").with_retained_progress(receipt))?;
        if actor_generation != port.actor_generation || port.actor_generation != origin.actor_generation || port.instance != origin.instance || document_binding(port.binding_generation, port.instance) != claim.binding() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "atomic catalog port differs").with_retained_progress(receipt)); }
        let view = CatalogClaimView { document: claim.document(), port_document: &port.document, actor_generation: origin.actor_generation, port_actor_generation: port.actor_generation, plugin: &origin.plugin, port_plugin: &port.plugin, instance: origin.instance, port_instance: port.instance, pick: &origin.pick, operation: origin.operation, operation_generation: origin.operation_generation, mutation_id: claim.mutation_id(), edit_id: claim.edit_id(), reference: claim.reference(), source_address: claim.source_identity().source.address, source_extent: claim.source_identity().source.extent, source_range_start: claim.source_identity().source.range_start, source_generation: claim.source_identity().generation, binding: claim.binding() };
        Ok(Some((Self { search: custody.search_reference(scope, ScopedCatalogClaim(view)) }, receipt)))
    }
    /// ⏭️ Pays one bounded scope or authorized-root comparison.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(CatalogRosterStep<'a, ScopedCatalogClaim<'a>>, RetainedCloneProgress)>, ValueError> {
        let quote = self.search.next_demand(); let copy_bytes = quote.copy_bytes + std::mem::size_of::<CatalogRosterStep<'a, ScopedCatalogClaim<'a>>>();
        let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < quote.work || !effect.performed(quote.work)? { return Ok(None); }
        Ok(Some((self.search.step(), RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }
}
