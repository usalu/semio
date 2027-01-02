//! 🪪️ Genuine arena slot and epoch issuance for an original mesh writer.
use super::*;
use semio_framework_value::{RetainedAllocationEffect, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::OriginalSourceTurnIdentity;
use std::mem::size_of;

fn invalid(reason: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, reason) }
fn demand(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
fn pay(effect: &mut RetainedAllocationEffect<'_>, bytes: usize) -> Result<bool, ValueError> {
    if !effect.funds(demand(bytes), 1)? { return Ok(false); }
    if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "mesh resource issuer exceeded original work")); }
    Ok(true)
}
fn progress(bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }

/// 🪪️ Retains the exact issuing Source and actual arena slot/epoch until claim or paid cancellation.
pub struct Mesh3dIssuedResourceIdentity { source: OriginalSourceTurnIdentity, token: Mesh3dWriteToken, identity: Mesh3dResourceIdentity, claimed: bool, closed: bool }
impl Mesh3dIssuedResourceIdentity {
    /// 📏️ Quotes the actual arena directory and the two inline birth slots.
    pub fn begin_demand() -> RetirementDemand { let mut quote = demand(size_of::<Option<Self>>() + size_of::<Option<Mesh3dWriteToken>>()); quote.capacity_bytes = mesh3d_begin_capacity_byte_demand(); quote }
    /// 📏️ Quotes the exact lease-to-resource and issuer-state transfer.
    pub fn claim_demand() -> RetirementDemand { demand(size_of::<Option<Mesh3dResourceOwner>>() + size_of::<Option<Mesh3dLease>>() + size_of::<bool>()) }
    /// 📏️ Quotes the final inline issuer return.
    pub fn close_demand() -> RetirementDemand { demand(size_of::<Self>()) }
    /// 🌱️ Allocates the actual arena writer and identity in the same original Source effect.
    pub fn begin(operation: u64, generation: u64, revision: u64, schema: Mesh3dSchema, token: &mut Option<Mesh3dWriteToken>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let source = effect.work_source_turn().ok_or_else(|| invalid("mesh resource issuer requires original source"))?;
        if output.is_some() || token.is_some() || operation == 0 || generation == 0 || effect.actual().is_some() { return Err(invalid("mesh resource issuer context changed")); }
        let quote = Self::begin_demand(); let bytes = quote.copy_bytes;
        if !effect.funds(quote, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "mesh resource issuer exceeded original work")); }
        let (writer, mut receipt) = match mesh3d_begin(generation, revision, schema, effect.grant()) { Ok(value) => value, Err(Mesh3dFault::Busy) => return Ok(None), Err(_) => return Err(invalid("mesh resource issuer arena refused")) };
        *effect.actual() = Some(receipt.retained_capacity_bytes);
        let identity = Mesh3dResourceIdentity { operation, generation: writer.generation, revision: writer.revision, cache_epoch: writer.epoch, source_slot: usize::from(writer.slot) };
        receipt.copied_bytes = bytes; *token = Some(writer); *output = Some(Self { source, token: writer, identity, claimed: false, closed: false }); Ok(Some(receipt))
    }
    /// 🔎️ Borrows nonsecret identifiers derived from the genuine arena token.
    pub fn identity(&self) -> Mesh3dResourceIdentity { self.identity }
    /// 🤝️ Claims only the same sealed lease under the same original Source, leaving all slots unchanged on refusal.
    pub fn claim(&mut self, lease: &mut Option<Mesh3dLease>, output: &mut Option<Mesh3dResourceOwner>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if effect.work_source_turn() != Some(self.source) || self.claimed || self.closed || output.is_some() { return Err(invalid("mesh resource issuer source or slot changed")); }
        let value = lease.as_ref().ok_or_else(|| invalid("mesh resource issuer lease missing"))?;
        if value.slot != self.token.slot || value.epoch != self.token.epoch || value.generation != self.token.generation || value.revision != self.token.revision { return Err(invalid("mesh resource issuer lease changed")); }
        let bytes = Self::claim_demand().copy_bytes;
        if !pay(effect, bytes)? { return Ok(None); }
        let claimed = match Mesh3dResourceOwner::admit(lease, self.identity, effect.grant()) { Ok(claimed) => claimed, Err(Mesh3dFault::Busy) => return Ok(None), Err(_) => return Err(invalid("mesh resource issuer claim refused")) };
        let Some((owner, mut receipt)) = claimed else { return Ok(None); };
        receipt.copied_bytes = bytes;
        *output = Some(owner); self.claimed = true; Ok(Some(receipt))
    }
    /// ♻️ Returns the inline issuer to its original Source without closing the writer or claimed resource.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if effect.work_source_turn() != Some(self.source) { return Err(invalid("mesh resource issuer source changed")); }
        if self.closed { return Ok(Some(Default::default())); }
        let bytes = Self::close_demand().copy_bytes; if !pay(effect, bytes)? { return Ok(None); } self.closed = true; Ok(Some(progress(bytes)))
    }
    /// ✅️ The issuer has been returned through its exact Source.
    pub fn terminal_is_empty(&self) -> bool { self.closed }
}
impl Drop for Mesh3dIssuedResourceIdentity { fn drop(&mut self) { assert!(std::thread::panicking() || self.closed, "mesh resource issuer requires original paid close"); } }

#[cfg(test)]
#[path = "issued-tests.rs"]
mod tests;
