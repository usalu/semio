//! 🧾️ Original-source committed-identity bytes retained until commit or funded retirement.
use crate::mounted_child_group_receipt::{MountedCausalPayload, MountedReceiptPayload};
use semio_plugin_commit_witness::commit_witness_preflight::WitnessPreflight;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};

pub const COMMIT_WITNESS_MAXIMUM_BYTES: usize = 1_024_000;

/// 🧺️ Owns provisional group witness bytes.
pub struct ProvisionalCommitWitness {
    payload: MountedReceiptPayload,
    source: Option<[(usize, usize); 3]>,
    offset: usize,
    count: u64,
    unavailable: bool,
    committed: bool,
    closing: bool,
    preflight: Option<Box<WitnessPreflight>>,
}

impl ProvisionalCommitWitness {
    /// 🌱️ Starts without backing.
    pub fn new() -> Self { Self { payload: MountedReceiptPayload::new(), source: None, offset: 0, count: 0, unavailable: false, committed: false, closing: false, preflight: None } }

    /// 📏️ Reports byte and record counts.
    pub fn extent(&self) -> (usize, u64) { (self.payload.bytes.len(), self.count) }

    /// ✅️ Confirms the original group decision.
    pub fn is_committed(&self) -> bool { self.committed && !self.closing }

    /// 🛑️ Reports incomplete coverage.
    pub fn unavailable(&self) -> bool { self.unavailable || self.preflight.as_ref().is_some_and(|owner| owner.unavailable()) }

    /// 🪟️ Lends complete committed bytes.
    pub fn committed_bytes(&self) -> Option<&MountedCausalPayload> { if self.committed && !self.unavailable() && !self.closing { Some(&*self.payload.bytes) } else { None } }

    /// 📃️ Lends the committed immutable page plan.
    pub fn committed_pages(&self) -> Option<&[u16]> { if self.committed && !self.closing && !self.unavailable() { self.preflight.as_ref()?.pages() } else { None } }
    /// 🔏️ Lends the committed full-coverage digest.
    pub fn committed_digest(&self) -> Option<[u8; 32]> { if self.committed && !self.closing && !self.unavailable() { self.preflight.as_ref()?.digest() } else { None } }

    /// 🏁️ Lends the immutable committed preparation state.
    pub fn committed_preflight(&self) -> Option<&WitnessPreflight> { if self.committed && !self.closing { self.preflight.as_deref() } else { None } }

    /// 🎟️ Lends delivery authority only after the group decision.
    pub fn committed_preflight_mut(&mut self) -> Option<&mut WitnessPreflight> { if self.committed && !self.closing { self.preflight.as_deref_mut() } else { None } }

    /// ✅️ Admits only the exact reserved typed-page acknowledgement.
    pub fn acknowledge_delivery(&mut self, receiver:u32, operation:u64, generation:u64, sequence:u32, attempt:u8) -> bool { self.committed_preflight_mut().is_some_and(|owner| owner.acknowledge_delivery(semio_plugin_commit_witness::commit_witness_delivery::WitnessPageToken { receiver, operation, generation, sequence, attempt })) }

    /// 🔤️ Lends the committed canonical digest text.
    pub fn committed_digest_hex(&self) -> Option<&str> { if self.committed && !self.closing && !self.unavailable() { self.preflight.as_ref()?.digest_hex() } else { None } }

    /// 🧱️ Copies one bounded identity turn.
    pub fn capture_step(&mut self, document: &str, actor: &str, mutation: &str, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> {
        let none = || RetainedCloneStep::Progress(Default::default());
        if self.committed || self.closing { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "committed or closing witness cannot accept another record")); }
        if self.unavailable { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let fields = [document.as_bytes(), actor.as_bytes(), mutation.as_bytes()];
        let identity = fields.map(|field| (field.as_ptr() as usize, field.len()));
        let length = fields.iter().try_fold(12usize, |total, field| total.checked_add(field.len()));
        let valid = fields.iter().all(|field| !field.is_empty() && field.len() <= u32::MAX as usize)
            && length.and_then(|length| self.payload.bytes.len().checked_add(length)).is_some_and(|total| total <= COMMIT_WITNESS_MAXIMUM_BYTES);
        if self.source.is_none() {
            let copy = std::mem::size_of::<Option<[(usize, usize); 3]>>() + std::mem::size_of::<bool>() + std::mem::size_of::<usize>();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy { return Ok(none()); }
            if !valid { self.unavailable = true; return Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })); }
            self.source = Some(identity);
            self.offset = 0;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }));
        }
        if self.source != Some(identity) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "provisional witness source changed before its record completed")); }
        let total = length.ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "witness record extent overflow"))?;
        let scalar = 2 * std::mem::size_of::<usize>() + std::mem::size_of::<u64>() + std::mem::size_of::<Option<[(usize, usize); 3]>>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < scalar { return Ok(none()); }
        if self.offset == total {
            self.count = self.count.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "witness record count overflow"))?;
            self.source = None;
            self.offset = 0;
            return Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: scalar, ..Default::default() }));
        }
        let mut start = 0usize;
        for field in fields {
            let header = (field.len() as u32).to_be_bytes();
            for segment in [&header[..], field] {
                let end = start + segment.len();
                if self.offset < end {
                    let source = &segment[self.offset - start..];
                    let count = source.len().min(64).min(grant.maximum_copy_bytes - scalar);
                    if count == 0 { return Ok(none()); }
                    let capacity = self.payload.next_capacity_byte_demand(count)?;
                    if grant.maximum_capacity_bytes < capacity { return Ok(none()); }
                    if !self.payload.ready_for(count) {
                        let demand = self.payload.bytes.byte_backing_demand()?;
                        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(none()); }
                        return self.payload.reserve_step(count, grant);
                    }
                    let body = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - scalar, ..grant };
                    let step = self.payload.append_step(&source[..count], body)?;
                    let progress = step.progress();
                    if progress.copied_bytes == 0 { return Ok(none()); }
                    self.offset += progress.copied_bytes;
                    return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_bytes: progress.copied_bytes + scalar, ..progress }));
                }
                start = end;
            }
        }
        Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "witness cursor exceeded its original record"))
    }

    /// 🧮️ Prepares frozen boundaries and digest after all source identities have been captured.
    pub fn prepare_step(&mut self, operation: u64, generation: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        if self.committed || self.closing || self.source.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "witness preflight requires a frozen provisional source")); }
        if self.preflight.is_none() {
            let birth = std::mem::size_of::<WitnessPreflight>();
            let copy = birth + std::mem::size_of::<Option<Box<WitnessPreflight>>>();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || grant.maximum_capacity_bytes < birth || effect.remaining_work_units()? == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let owner = WitnessPreflight::new(&self.payload.bytes, operation, generation, self.unavailable).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "witness preflight source exceeds its bound"))?;
            semio_plugin_ownership::bounded_ownership::plugin_pay_unit(effect)?;
            self.preflight = Some(Box::new(owner));
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: birth, ..Default::default() }));
        }
        let fuel = effect.remaining_work_units()?;
        semio_plugin_ownership::bounded_ownership::plugin_grant_step(effect, |grant| self.preflight.as_mut().unwrap().advance(&self.payload.bytes, grant, fuel))
    }
    /// 🚦️ Checks readiness to commit.
    pub fn ready_to_commit(&self) -> bool { !self.committed && !self.closing && self.source.is_none() && self.preflight.as_ref().is_some_and(|owner| owner.ready()) }

    /// ✅️ Publishes after the group commits.
    pub fn commit_step(&mut self, grant: RetainedCloneGrant) -> RetainedCloneStep {
        if self.committed { return RetainedCloneStep::Complete(Default::default()); }
        if !self.ready_to_commit() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < std::mem::size_of::<bool>() { return RetainedCloneStep::Progress(Default::default()); }
        self.committed = true;
        RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<bool>(), ..Default::default() })
    }

    /// ♻️ Quotes retirement.
    pub fn retirement_demands(&self) -> Result<RetirementDemand, ValueError> { if !self.closing { Ok(RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() }) } else if let Some(owner)=self.preflight.as_ref() { if owner.terminal_is_empty() { Ok(RetirementDemand { release_bytes: std::mem::size_of::<WitnessPreflight>(), copy_bytes: std::mem::size_of::<Option<Box<WitnessPreflight>>>(), depth: 1, ..Default::default() }) } else { Ok(owner.retirement_demands()) } } else { self.payload.retirement_demands() } }
    /// 🍂️ Retires one paid turn.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.closing {
            let demand = self.retirement_demands()?;
            if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(demand, effect.grant()) || effect.remaining_work_units()? == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            semio_plugin_ownership::bounded_ownership::plugin_pay_unit(effect)?;
            self.closing = true;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        if let Some(owner) = self.preflight.as_mut() {
            if owner.terminal_is_empty() {
                let demand = RetirementDemand { release_bytes: std::mem::size_of::<WitnessPreflight>(), copy_bytes: std::mem::size_of::<Option<Box<WitnessPreflight>>>(), depth: 1, ..Default::default() };
                if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(demand, effect.grant()) || effect.remaining_work_units()? == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
                semio_plugin_ownership::bounded_ownership::plugin_pay_unit(effect)?;
                drop(self.preflight.take());
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }));
            }
            let fuel = effect.remaining_work_units()?;
            return semio_plugin_ownership::bounded_ownership::plugin_grant_step(effect, |grant| owner.close_step(grant, fuel));
        }
        self.payload.close_step(effect)
    }
    /// 🏁️ Confirms terminal retirement.
    pub fn terminal_is_empty(&self) -> bool { self.preflight.is_none() && self.payload.terminal_is_empty() }
}

