//! ♻️ Paid retirement of a caller-authorized displaced text allocation.

use super::*;
use super::receipt::{ExactPublishedAction, NumericTextActionReceipt};
use semio_framework_value::native_decoding::OriginalConstructionPublishedProof;

/// 🧳️ Holds one displaced string until its original Source funds release.
pub struct DisplacedTextRetirement {
    issuer: OriginalSourceTurnIssuerIdentity,
    text: ManuallyDrop<Option<String>>,
}

impl Drop for DisplacedTextRetirement {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.text.is_none(), "displaced text requires paid retirement");
        if self.text.is_none() { unsafe { ManuallyDrop::drop(&mut self.text); } }
    }
}

impl DisplacedTextRetirement {
    /// 📏️ Quotes the fixed transfer into a retirement owner.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>() + size_of::<Option<String>>()) }

    /// 📥️ Takes a displaced string after the exact final action is accepted and published.
    pub(crate) fn receive_published<S: WorksheetChildrenStorage>(text: &mut Option<String>, output: &mut Option<Self>, expected: &ExactPublishedAction, receipt: &NumericTextActionReceipt, swap: &NumericTextSwap, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S, proof: &OriginalConstructionPublishedProof<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if text.is_none() || output.is_some() { return Err(ValueError::invariant("displaced text retirement inputs unavailable")); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("displaced text requires original Source"))?.issuer();
            let demand = Self::receive_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 16 { return Ok(None); }
            if !effect.performed(16)? { return Ok(None); }
            if !expected.accepts(receipt, swap, original, source, post, proof, effect)? { return Err(ValueError::invariant("displaced text publication changed")); }
            *output = Some(Self { issuer, text: ManuallyDrop::new(text.take()) });
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏️ Quotes the actual retained string allocation before releasing it.
    pub fn close_demand(&self) -> RetirementDemand {
        RetirementDemand { release_bytes: self.text.as_ref().map_or(0, String::capacity), ..fixed(size_of::<Option<String>>()) }
    }

    /// ♻️ Releases the displaced allocation only on its original Source.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if self.text.is_none() { return Ok(None); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("displaced text requires original Source"))?.issuer();
            if issuer != self.issuer { return Err(ValueError::invariant("displaced text Source changed")); }
            let demand = self.close_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Ok(None); }
            drop(self.text.take());
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}
