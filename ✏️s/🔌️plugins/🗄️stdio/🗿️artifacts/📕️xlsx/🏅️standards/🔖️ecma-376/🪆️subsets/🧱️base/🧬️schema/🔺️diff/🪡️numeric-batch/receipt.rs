//! 🧾️ Exact physical-action receipts for a private numeric text swap.

use super::*;
use semio_framework_value::{native_decoding::{OriginalConstructionPostIdentity, OriginalConstructionPostProof, OriginalConstructionPublishedProof}, retained_clone::OriginalConstructionAcceptStatus};

/// 🪪️ Names one physical action for later matching against a published accepted proof.
pub struct ExactPublishedAction { identity: OriginalConstructionPostIdentity, owner: usize }

impl ExactPublishedAction {
    pub(crate) fn accepts<S: WorksheetChildrenStorage>(&self, receipt: &NumericTextActionReceipt, swap: &NumericTextSwap, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S, proof: &OriginalConstructionPublishedProof<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        if !swap.applied || std::ptr::from_ref(swap) as usize != self.owner { return Err(ValueError::invariant("numeric published action owner changed")); }
        swap.check(original, source, post, effect)?;
        let ActionPost::Settled(current, OriginalConstructionAcceptStatus::Accepted, owner) = receipt.state else { return Ok(false) };
        Ok(owner == self.owner && current.accepts(proof.post()) && proof.status() == OriginalConstructionAcceptStatus::Accepted && self.identity.accepts(proof.post()))
    }
}

#[derive(Clone, Copy)]
enum ActionPost {
    Unissued,
    Pending(OriginalConstructionPostIdentity, usize),
    Settled(OriginalConstructionPostIdentity, OriginalConstructionAcceptStatus, usize),
}

/// 🧾️ Keeps one private text exchange bound to its exact construction receipt.
pub struct NumericTextActionReceipt { state: ActionPost }

impl Default for NumericTextActionReceipt {
    fn default() -> Self { Self { state: ActionPost::Unissued } }
}

impl NumericTextActionReceipt {
    /// 📏️ Quotes the text exchange and its original-action receipt stamp.
    pub fn application_demand() -> RetirementDemand {
        let mut demand = NumericTextSwap::swap_demand();
        demand.copy_bytes += size_of::<ActionPost>();
        demand
    }

    /// ⏭️ Performs a private exchange and records that exact original Post identity.
    pub fn apply<S: WorksheetChildrenStorage>(&mut self, swap: &mut NumericTextSwap, applied: bool, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if matches!(self.state, ActionPost::Pending(..)) { return Ok(None); }
            if swap.applied == applied { return swap.set_applied(applied, original, source, post, effect).result; }
            let demand = Self::application_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 16 { return Ok(None); }
            if !effect.performed(1)? { return Ok(None); }
            let receipt = OriginalConstructionPostIdentity::from_effect(effect)?;
            let identity = std::ptr::from_ref(&*swap) as usize;
            let Some(mut progress) = swap.set_applied(applied, original, source, post, effect).result? else { return Ok(None) };
            self.state = ActionPost::Pending(receipt, identity);
            progress.copied_bytes = demand.copy_bytes;
            Ok(Some(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏️ Quotes settlement of the exact construction receipt.
    pub fn settle_demand() -> RetirementDemand { fixed(size_of::<ActionPost>()) }

    /// ✅ Authenticates the action receipt and its status against the same source and private post.
    pub fn settle<S: WorksheetChildrenStorage>(&mut self, swap: &NumericTextSwap, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S, proof: &OriginalConstructionPostProof<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let ActionPost::Pending(pending, identity) = self.state else { return Ok(None) };
            let demand = Self::settle_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 16 { return Ok(None); }
            if !effect.performed(15)? { return Ok(None); }
            if std::ptr::from_ref(swap) as usize != identity { return Err(ValueError::invariant("numeric text action owner changed")); }
            swap.check(original, source, post, effect)?;
            if !pending.accepts(proof) { return Err(ValueError::invariant("numeric text action receipt changed")); }
            if !effect.performed(1)? { return Ok(None); }
            self.state = ActionPost::Settled(pending, proof.status(), identity);
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🔁️ Rechecks the same acknowledgement during recovery without repeating Work.
    pub fn recover<S: WorksheetChildrenStorage>(&self, swap: &NumericTextSwap, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S, proof: &OriginalConstructionPostProof<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        let ActionPost::Settled(receipt, status, identity) = self.state else { return Ok(false) };
        if std::ptr::from_ref(swap) as usize != identity { return Err(ValueError::invariant("numeric text action owner changed")); }
        swap.check(original, source, post, effect)?;
        if !receipt.accepts(proof) || status != proof.status() { return Err(ValueError::invariant("numeric text action receipt changed")); }
        Ok(true)
    }

    /// ⏳️ Reports whether a physical action has an unresolved Post.
    pub fn pending(&self) -> bool { matches!(self.state, ActionPost::Pending(..)) }

    /// 📏️ Quotes the fixed accepted-action witness transfer.
    pub fn accepted_action_demand() -> RetirementDemand { fixed(size_of::<Option<ExactPublishedAction>>()) }

    /// 🪪️ Transfers a witness only for the same accepted applied swap and original Source.
    pub fn accepted_action_into<S: WorksheetChildrenStorage>(&self, swap: &NumericTextSwap, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S, output: &mut Option<ExactPublishedAction>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(ValueError::invariant("numeric accepted action output occupied")); }
            let ActionPost::Settled(identity, OriginalConstructionAcceptStatus::Accepted, owner) = self.state else { return Ok(None) };
            let demand = Self::accepted_action_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 15 { return Ok(None); }
            if !effect.performed(15)? { return Ok(None); }
            if !swap.applied || std::ptr::from_ref(swap) as usize != owner { return Err(ValueError::invariant("numeric accepted action owner changed")); }
            swap.check(original, source, post, effect)?;
            *output = Some(ExactPublishedAction { identity, owner });
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}
