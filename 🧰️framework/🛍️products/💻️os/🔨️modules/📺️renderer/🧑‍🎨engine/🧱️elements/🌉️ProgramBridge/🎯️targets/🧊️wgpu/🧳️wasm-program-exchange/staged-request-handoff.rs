//! 📦️ Paid contiguous handoff for an original staged request and its encoded Pack pages.
use super::{NativeStagedSeed, StagedRequestPack};
use semio_framework::action_staging::{StagedFormLimits, StagedFormRequest};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_os_kernel::os_pack::record::OwnedProjectedPackWireReady;
use semio_os_kernel::os_store::ArtifactPreparedOperationOutput;
use std::mem::size_of;

/// 🎫️ The exact original request and its paid contiguous Pack, held together until transport.
#[derive(semio_framework_value::RetireOwned)]
pub struct NativeStagedWire { request: StagedFormRequest, bytes: Vec<u8> }
impl NativeStagedWire {
    /// 📖️ Borrows the original request whose Pack will be transported.
    pub fn request(&self) -> &StagedFormRequest { &self.request }
    /// 📤️ Transfers the original request and encoded bytes together.
    pub fn into_parts(self) -> (StagedFormRequest, Vec<u8>) { (self.request, self.bytes) }
}

/// 🧳️ Keeps the original request and paid Pack pages until handoff or cancellation.
pub struct NativeStagedHandoff {
    source: Option<StagedRequestPack>,
    output: ArtifactPreparedOperationOutput,
    length: usize,
    closing: bool,
}
fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
impl NativeStagedHandoff {
    /// 📏️ Quotes the fixed source and page-owner move before either donor changes.
    pub fn admission_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<OwnedProjectedPackWireReady<StagedRequestPack>>() + size_of::<Self>(), depth: 1, ..Default::default() }
    }

    /// 📥️ Moves only the exact returned Pack owner after both extent and work are admitted.
    pub fn admit(donor: &mut Option<OwnedProjectedPackWireReady<StagedRequestPack>>, output: &mut Option<Self>, maximum_payload: usize, maximum_capacity: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if output.is_some() { return Err(invalid("staging.handoff-slot")); }
        let ready = donor.as_ref().ok_or_else(|| invalid("staging.handoff-donor"))?;
        let length = ready.wire.len();
        let allocated = ready.wire.retained_bytes().allocated_bytes();
        if length == 0 || maximum_payload > StagedFormLimits::FRAMEWORK.wire_bytes()? || maximum_capacity > isize::MAX as usize || length > maximum_payload || allocated.checked_add(length).is_none_or(|total| total > maximum_capacity) {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "staging.handoff-capacity"));
        }
        let demand = Self::admission_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        let mut target = ArtifactPreparedOperationOutput::empty(maximum_payload, maximum_capacity)?;
        let ready = donor.take().expect("admitted donor remains present");
        *target.bytes = ready.wire.into_retained_bytes();
        *output = Some(Self { source: Some(ready.source), output: target, length, closing: false });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 📐️ Quotes the next allocation, bounded copy or original page retirement.
    pub fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.output.contiguous_demands(body.min(64)) }

    /// 📦️ The paid contiguous buffer is ready only after its original pages retire.
    pub fn ready_to_take(&self) -> bool {
        !self.closing && self.source.is_some() && self.output.bytes.terminal_is_empty() && self.output.contiguous.as_ref().is_some_and(|bytes| bytes.len() == self.length)
    }

    /// 📥️ Whether cancellation still owes the original request to its caller.
    pub fn source_pending(&self) -> bool { self.source.is_some() }

    /// 📏️ Quotes the final request and buffer owner transfer.
    pub fn take_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<NativeStagedWire>() + size_of::<Vec<u8>>(), depth: 1, ..Default::default() } }

    /// 📏️ Quotes the source return independently of the payload's cleanup.
    pub fn source_return_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<StagedFormRequest>(), depth: 1, ..Default::default() } }

    /// 📏️ Quotes the next paid payload cleanup step.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> { self.output.retirement_demands() }

    /// 👣️ Advances one paid contiguous handoff step without releasing the original request.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing { return Err(invalid("staging.handoff-closing")); }
        let demand = self.demand(64)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let mut grant = effect.grant();
        grant.maximum_copy_bytes = grant.maximum_copy_bytes.min(demand.copy_bytes);
        self.output.prepare_contiguous(&mut effect.nested(grant))
    }

    /// 🤝️ Returns the request and its exact finished buffer only after all pages retire.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(NativeStagedWire, RetainedCloneProgress)>, ValueError> {
        if self.closing || self.source.is_none() { return Err(invalid("staging.handoff-source")); }
        if !self.ready_to_take() { return Ok(None); }
        let demand = Self::take_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        let (bytes, _) = self.output.take_contiguous(effect.grant())?.ok_or_else(|| invalid("staging.handoff-buffer"))?;
        let request = self.source.take().expect("source checked above").into_request();
        Ok(Some((NativeStagedWire { request, bytes }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 🛑️ Prevents a handoff while preserving the original source for its caller.
    pub fn begin_close(&mut self) { self.closing = true; self.output.begin_close(); }
    /// ↩️ Returns the original request rather than dropping it on cancellation.
    pub fn return_source(&mut self, target: &mut Option<StagedFormRequest>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.closing || target.is_some() { return Err(invalid("staging.handoff-return")); }
        if self.source.is_none() { return Ok(None); }
        let demand = Self::source_return_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        *target = Some(self.source.take().expect("source checked above").into_request());
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// ♻️ Returns the paid buffer and its original page backing under the caller's cleanup grant.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { self.output.close_step(body, effect) }
    /// ✅️ The caller has recovered the source and all physical backing has retired.
    pub fn terminal_is_empty(&self) -> bool { self.source.is_none() && self.output.terminal_is_empty() }
}
impl Drop for NativeStagedHandoff {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "staged handoff requires source return and paid retirement"); }
}

/// 🎫️ The exact seed and contiguous canonical Pack remain coupled through transport.
#[derive(semio_framework_value::RetireOwned)]
pub struct NativeStagedSeedWire { source: NativeStagedSeed, bytes: Vec<u8> }
impl NativeStagedSeedWire {
    /// 🪪️ Borrows the exact seed whose projection produced the wire.
    pub fn source(&self) -> &NativeStagedSeed { &self.source }
    /// 📨️ Borrows the contiguous canonical Pack payload.
    pub fn bytes(&self) -> &[u8] { &self.bytes }
    /// 📤️ Returns the same source and its encoded bytes together.
    pub fn into_parts(self) -> (NativeStagedSeed, Vec<u8>) { (self.source, self.bytes) }
}

/// 🧳️ Keeps the seed and original paid pages until contiguous transfer or cancellation.
pub struct NativeStagedSeedHandoff { source: Option<NativeStagedSeed>, output: ArtifactPreparedOperationOutput, length: usize, closing: bool }
impl NativeStagedSeedHandoff {
    /// 📏️ Quotes the original source and page-owner transfer.
    pub fn admission_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<OwnedProjectedPackWireReady<NativeStagedSeed>>() + size_of::<Self>(), depth: 1, ..Default::default() } }
    /// 📥️ Admits the exact Pack donor after its complete extent and transfer are funded.
    pub fn admit(donor: &mut Option<OwnedProjectedPackWireReady<NativeStagedSeed>>, output: &mut Option<Self>, maximum_payload: usize, maximum_capacity: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if output.is_some() { return Err(invalid("staging.seed-handoff-slot")); }
        let ready = donor.as_ref().ok_or_else(|| invalid("staging.seed-handoff-donor"))?;
        let length = ready.wire.len(); let allocated = ready.wire.retained_bytes().allocated_bytes();
        if length == 0 || maximum_payload > StagedFormLimits::FRAMEWORK.wire_bytes()? || maximum_capacity > isize::MAX as usize || length > maximum_payload || allocated.checked_add(length).is_none_or(|total| total > maximum_capacity) { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "staging.seed-handoff-capacity")); }
        let demand = Self::admission_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        let mut target = ArtifactPreparedOperationOutput::empty(maximum_payload, maximum_capacity)?;
        let ready = donor.take().expect("admitted donor"); *target.bytes = ready.wire.into_retained_bytes();
        *output = Some(Self { source: Some(ready.source), output: target, length, closing: false });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📐️ Quotes the next allocation, bounded copy or original page retirement.
    pub fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.output.contiguous_demands(body.min(64)) }
    /// 📦️ Reports a fully contiguous wire after its original pages retire.
    pub fn ready_to_take(&self) -> bool { !self.closing && self.source.is_some() && self.output.bytes.terminal_is_empty() && self.output.contiguous.as_ref().is_some_and(|bytes| bytes.len() == self.length) }
    /// 👣️ Advances one paid output step.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing { return Err(invalid("staging.seed-handoff-closing")); }
        let demand = self.demand(64)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let mut grant = effect.grant(); grant.maximum_copy_bytes = grant.maximum_copy_bytes.min(demand.copy_bytes); self.output.prepare_contiguous(&mut effect.nested(grant))
    }
    /// 📏️ Quotes the final seed and contiguous wire transfer.
    pub fn take_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<NativeStagedSeedWire>() + size_of::<Vec<u8>>(), depth: 1, ..Default::default() } }
    /// 🤝️ Transfers the original seed with its finished buffer.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(NativeStagedSeedWire, RetainedCloneProgress)>, ValueError> {
        if self.closing || self.source.is_none() { return Err(invalid("staging.seed-handoff-source")); }
        if !self.ready_to_take() { return Ok(None); }
        let demand = Self::take_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        let (bytes, _) = self.output.take_contiguous(effect.grant())?.ok_or_else(|| invalid("staging.seed-handoff-buffer"))?;
        Ok(Some((NativeStagedSeedWire { source: self.source.take().expect("source checked"), bytes }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }
    /// 🛑️ Stops publication while retaining the source and partial buffer.
    pub fn begin_close(&mut self) { self.closing = true; self.output.begin_close(); }
    /// 📖️ Borrows the exact seed while the handoff retains it.
    pub fn original(&self) -> Option<&NativeStagedSeed> { self.source.as_ref() }
    /// 🔎️ Reports whether the original seed still requires return.
    pub fn source_pending(&self) -> bool { self.source.is_some() }
    /// 📏️ Quotes return of the exact source independently of buffer retirement.
    pub fn source_return_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<NativeStagedSeed>(), depth: 1, ..Default::default() } }
    /// ↩️ Returns the original seed during cancellation.
    pub fn return_source(&mut self, target: &mut Option<NativeStagedSeed>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.closing || target.is_some() { return Err(invalid("staging.seed-handoff-return")); }
        if self.source.is_none() { return Ok(None); }
        let demand = Self::source_return_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        *target = self.source.take(); Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📏️ Quotes the next original buffer cleanup.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> { self.output.retirement_demands() }
    /// ♻️ Retires the partial buffer and its original page backing.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { self.output.close_step(body, effect) }
    /// ✅️ The source has returned and all buffer backing has retired.
    pub fn terminal_is_empty(&self) -> bool { self.source.is_none() && self.output.terminal_is_empty() }
}
impl Drop for NativeStagedSeedHandoff { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "staged seed handoff requires source return and paid retirement"); } }

#[cfg(test)]
#[path = "staged-request-handoff-tests.rs"]
mod tests;
