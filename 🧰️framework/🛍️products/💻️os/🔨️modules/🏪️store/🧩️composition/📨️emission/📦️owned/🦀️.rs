//! 📦️ Exact typed mutation batches retained across erased member admission and bounded close.

use semio_framework_value::{RetainedAllocationEffect, RetainedWorkPoll, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}, retirement::{RetireOwned, controlled::ControlledRetirement}};
use std::{any::Any, mem::{ManuallyDrop, size_of}};
pub use semio_os_store_one_item_publication::lifted_member_owned_batch::{BatchRetirement, SourceRetirementIssuer};
use semio_os_store_one_item_publication::lifted_member_owned_batch::{BatchAdmission};




fn admit_batch_retirement<T: RetireOwned>(values: &mut Option<T>, effect: &mut RetainedAllocationEffect<'_>) -> BatchAdmission {
    let outcome = semio_framework_value::retirement::controlled::admit_typed_controlled_retirement(values, effect);
    semio_framework_value::RetainedWorkOutcome { work: outcome.work, result: outcome.result.map(|admitted| admitted.map(|(owner, progress)| (owner as Box<dyn BatchRetirement>, progress))) }
}

trait BatchOwner: Send {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn pending_empty(&self) -> Option<bool>;
    fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>;
    fn terminal_is_empty(&self) -> bool;
    fn demands(&self, maximum_body_bytes: usize) -> Result<semio_framework_value::RetirementDemand, ValueError>;
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError>;
    fn work(&self, maximum_body_bytes: usize) -> Result<u64, ValueError>;
}
struct TypedBatch<M: Send + 'static> {
    pub values: ManuallyDrop<Option<Vec<M>>>,
    pub retirement: ManuallyDrop<Option<Box<dyn BatchRetirement>>>,
    pub birth_bytes: usize,
    pub retire: fn(&mut Option<Vec<M>>, &mut RetainedAllocationEffect<'_>) -> BatchAdmission,
    retire_source: fn(&mut Option<std::collections::VecDeque<M>>, &mut RetainedAllocationEffect<'_>) -> BatchAdmission,
    source_birth_bytes: usize,
    source_work: fn(&std::collections::VecDeque<M>) -> Result<u64, ValueError>,
    pub closing: bool,
}
impl<M: Send + 'static> TypedBatch<M> {
    /// 📐️ Names every byte the typed frame birth copies: the resident vector slot plus the controlled retirement it constructs.
    fn birth_copy_bytes(&self) -> usize { size_of::<Option<Vec<M>>>() + self.birth_bytes }
}
impl<M: Send + 'static> BatchOwner for TypedBatch<M> {
    fn as_any(&self) -> &dyn Any { self }
    fn as_any_mut(&mut self) -> &mut dyn Any { self }
    fn pending_empty(&self) -> Option<bool> { if self.closing { None } else { self.values.as_ref().map(|values| values.is_empty()) } }
    fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if grant.maximum_depth < self.demands(grant.maximum_copy_bytes)?.depth { return Err(ValueError::literal(ValueRefusalKind::DepthLimit, "owned batch retirement exceeds admitted depth")); }
        self.closing = true;
        if self.values.is_some() {
            if self.birth_bytes > grant.maximum_capacity_bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let child = RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant };
            let outcome=(self.retire)(&mut *self.values, &mut effect.nested(child));
            return match outcome.result? {
                Some((owner, progress)) => { *self.retirement = Some(owner); Ok(RetainedCloneStep::Progress(progress)) },
                None => Ok(RetainedCloneStep::Progress(Default::default())),
            };
        }
        if let Some(retirement) = self.retirement.as_mut() {
            if !retirement.terminal_is_empty() {
                let child = RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant };
                let step=match retirement.step(child.maximum_copy_bytes,&mut effect.nested(child)){RetainedWorkPoll::Pending{..}=>RetainedCloneStep::Progress(Default::default()),RetainedWorkPoll::Complete(turn)=>turn.result.map_err(|failure|failure.into_value_error())?};
                return semio_framework_value::retained_clone::admit_retained_clone_close(child, step, retirement.terminal_is_empty(), "owned batch child").map(|step| RetainedCloneStep::Progress(step.progress()));
            }
            let bytes = size_of_val(retirement.as_ref());
            if bytes > grant.maximum_release_bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
            semio_os_store_one_item_publication::native_source::pay(effect,1)?;
            self.retirement.take();
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() }));
        }
        Ok(RetainedCloneStep::Complete(Default::default()))
    }
    fn terminal_is_empty(&self) -> bool { self.values.is_none() && self.retirement.is_none() }
    fn work(&self, maximum_body_bytes: usize) -> Result<u64, ValueError> {
        if self.values.is_some() { return Ok(semio_framework_value::retirement::retirement_cursor_birth_work()); }
        match self.retirement.as_ref() { Some(retirement) if retirement.terminal_is_empty() => Ok(1), Some(retirement) => retirement.work(maximum_body_bytes), None => Ok(0) }
    }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { if self.values.is_some() { return Ok(self.birth_copy_bytes()); } self.retirement.as_ref().map_or(Ok(0), |retirement| retirement.next_copy_byte_demand()) }
    fn demands(&self, maximum_body_bytes: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        use semio_framework_value::RetirementDemand;
        if self.values.is_some() { return Ok(RetirementDemand { copy_bytes: self.birth_copy_bytes(), capacity_bytes: self.birth_bytes, depth: 2, ..Default::default() }); }
        match self.retirement.as_ref() {
            Some(retirement) if retirement.terminal_is_empty() => Ok(RetirementDemand { release_bytes: size_of_val(retirement.as_ref()), depth: 1, ..Default::default() }),
            Some(retirement) => { let mut demand = retirement.demands(maximum_body_bytes)?; demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::DepthLimit, "owned batch depth overflow"))?; Ok(demand) },
            None => Ok(RetirementDemand::default()),
        }
    }
}
impl<M: Send + 'static> Drop for TypedBatch<M> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "owned member batch abandoned before exact typed retirement or transfer");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.values); ManuallyDrop::drop(&mut self.retirement); } }
    }
}

/// 📦️ First-party erased owner whose exact mutation type survives every refused admission.
pub struct MemberStoreOwnedBatch { pub owner: Option<Box<dyn BatchOwner>>, owner_bytes: usize }
impl MemberStoreOwnedBatch {
    /// 📐️ Names the exact erased typed scaffold allocation before ownership is transferred.
    pub fn scaffold_byte_demand<M: RetireOwned>() -> usize { size_of::<TypedBatch<M>>() }
    /// 🪪️ Borrows admission authority before moving the original parent mutation source.
    pub fn admit<M:RetireOwned>(values:&mut Option<Vec<M>>,grant:RetainedCloneGrant)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
        if values.is_none()||grant.maximum_items==0||grant.maximum_capacity_bytes<Self::scaffold_byte_demand::<M>(){return Ok(None);}
        if !Vec::<M>::controlled_retirement_supported(){return Err(ValueError::new(ValueRefusalKind::UnsupportedOwner,"member batch has no controlled typed retirement authority"));}
        match Self::try_new(values.take().unwrap(),grant){
            Ok(admitted)=>Ok(Some(admitted)),
            Err((error,original))=>{*values=Some(original);Err(error)},
        }
    }
    /// 🎟️ Admits only the complete typed scaffold allocation and returns the original vector on refusal.
    pub fn try_new<M: RetireOwned>(values: Vec<M>, grant: RetainedCloneGrant) -> Result<(Self, RetainedCloneProgress), (ValueError, Vec<M>)> {
        if !Vec::<M>::controlled_retirement_supported() { return Err((ValueError::literal(ValueRefusalKind::UnsupportedOwner, "member batch has no controlled typed retirement authority"), values)); }
        if grant.maximum_items == 0 { return Err((ValueError::literal(ValueRefusalKind::WorkLimit, "member batch constructor requires an admitted item"), values)); }
        if grant.maximum_depth == 0 { return Err((ValueError::literal(ValueRefusalKind::DepthLimit, "member batch constructor requires admitted depth"), values)); }
        let owner_bytes = size_of::<TypedBatch<M>>();
        let progress = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: owner_bytes, ..Default::default() };
        if !progress.fits(grant) { return Err((ValueError::literal(ValueRefusalKind::AllocationFailed, "member batch scaffold exceeds its admitted allocation grant"), values)); }
        let owner = TypedBatch { values: ManuallyDrop::new(Some(values)), retirement: ManuallyDrop::new(None), birth_bytes: size_of::<ControlledRetirement<Vec<M>>>(), retire: admit_batch_retirement::<Vec<M>>, retire_source: admit_batch_retirement::<std::collections::VecDeque<M>>, source_birth_bytes: size_of::<ControlledRetirement<std::collections::VecDeque<M>>>(), source_work: |_| Ok(1), closing: false };
        Ok((Self { owner: Some(Box::new(owner)), owner_bytes }, progress))
    }
    /// 🪪️ Admits a decoded native vocabulary using the exact issuer installed with its receiver.
    pub fn admit_with_issuer<M: Send + 'static>(values: &mut Option<Vec<M>>, issuer: semio_os_store_one_item_publication::lifted_member_owned_batch::BatchRetirementIssuer<M>, grant: RetainedCloneGrant) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let owner_bytes = size_of::<TypedBatch<M>>();
        let progress = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: owner_bytes, ..Default::default() };
        if values.is_none() || !progress.fits(grant) || grant.maximum_depth == 0 { return Ok(None); }
        let owner = TypedBatch { values: ManuallyDrop::new(values.take()), retirement: ManuallyDrop::new(None), birth_bytes: issuer.birth_bytes, retire: issuer.begin, retire_source: issuer.source.begin, source_birth_bytes: issuer.source.birth_bytes, source_work: issuer.source.work, closing: false };
        Ok(Some((Self { owner: Some(Box::new(owner)), owner_bytes }, progress)))
    }
    /// 📐️ Prices only the concrete native batch shell before its original vector transfers.
    pub fn issuer_scaffold_byte_demand<M: Send + 'static>() -> usize { size_of::<TypedBatch<M>>() }
    /// 🔎️ Borrows the original typed source without cloning or removing any owner.
    pub fn mutations<M: Send + 'static>(&self) -> Option<&[M]> { self.owner.as_ref()?.as_any().downcast_ref::<TypedBatch<M>>()?.values.as_deref() }
    /// 🔎️ Borrows whether the original pending vector has no mutations without erasing its owner.
    pub fn pending_empty(&self) -> Option<bool> { self.owner.as_ref()?.pending_empty() }
    pub fn source_retirement_issuer<M: Send + 'static>(&self) -> Option<SourceRetirementIssuer<M>> {
        let owner = self.owner.as_ref()?.as_any().downcast_ref::<TypedBatch<M>>()?;
        Some(SourceRetirementIssuer { birth_bytes: owner.source_birth_bytes, work: owner.source_work, begin: owner.retire_source })
    }
    pub fn take_mutations<M: Send + 'static>(&mut self) -> Option<Vec<M>> {
        let owner = self.owner.as_mut()?.as_any_mut().downcast_mut::<TypedBatch<M>>()?;
        if owner.closing { return None; }
        owner.values.take()
    }
    pub fn restore_mutations<M: Send + 'static>(&mut self, values: Vec<M>) {
        let owner = self.owner.as_mut().unwrap().as_any_mut().downcast_mut::<TypedBatch<M>>().expect("restoration uses the exact admitted mutation owner");
        assert!(owner.values.is_none() && owner.retirement.is_none() && !owner.closing);
        *owner.values = Some(values);
    }
    /// 📐️ Returns separate next constructor and indivisible physical release extents.
    pub fn next_demands(&self, maximum_body_bytes: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        match self.owner.as_ref() {
            Some(owner) if owner.terminal_is_empty() => Ok(semio_framework_value::RetirementDemand { release_bytes: self.owner_bytes, depth: 1, ..Default::default() }),
            Some(owner) => owner.demands(maximum_body_bytes),
            None => Ok(Default::default()),
        }
    }
    /// 🧮️ Borrows logical payload work separately from constructor capacity and physical release.
    pub fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { self.owner.as_ref().map_or(Ok(0), |owner| owner.next_copy_byte_demand()) }
    /// ♻️ Returns each owned allocation under its own capacity or release axis.
    pub fn close_granted(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        let Some(owner) = self.owner.as_mut() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if grant.maximum_depth == 0 { return Err(ValueError::literal(ValueRefusalKind::DepthLimit, "member batch shell requires admitted depth")); }
        if !owner.terminal_is_empty() { return owner.close(effect); }
        let progress = RetainedCloneProgress { copied_items: 1, released_bytes: self.owner_bytes, ..Default::default() };
        if !progress.fits(grant) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        semio_os_store_one_item_publication::native_source::pay(effect,1)?;
        self.owner.take();
        Ok(RetainedCloneStep::Complete(progress))
    }
    /// ⛽️ Quotes the original computational work of the next close action.
    pub fn next_work(&self, maximum_body_bytes: usize) -> Result<u64, ValueError> {
        match self.owner.as_ref() { Some(owner) if owner.terminal_is_empty() => Ok(1), Some(owner) => owner.work(maximum_body_bytes), None => Ok(0) }
    }
    pub fn terminal_is_empty(&self) -> bool { self.owner.is_none() }
}
impl Drop for MemberStoreOwnedBatch {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "erased member batch dropped before terminal owner release"); }
}

/// 🪪️ Exact member authority paired with the still-owned typed mutation batch.
pub struct MemberStoreOwnedBatchRequest {
    pub operation: semio_framework_job::OperationId,
    pub expected_generation: u64,
    pub expected_revision: [u8; 32],
    pub actor: semio_framework_value::SharedUtf8,
    pub group_id: Option<String>,
    pub transaction: Option<semio_os_spr::TransactionRef>,
    pub mutations: MemberStoreOwnedBatch,
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[path="../🧳️receiving/🦀️.rs"]
pub mod original_receiving;
pub use original_receiving::{MemberOriginalBatchReceiving,OriginalMemberBatchReceiving};
