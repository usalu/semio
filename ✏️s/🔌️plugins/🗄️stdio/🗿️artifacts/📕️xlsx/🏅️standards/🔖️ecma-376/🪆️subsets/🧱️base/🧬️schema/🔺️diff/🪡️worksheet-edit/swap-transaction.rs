//! 🧾 Original Store receipts for private worksheet vector exchanges.
use crate::sparse_swap::{WorksheetChildrenStorage, WorksheetChildrenSwap, WorksheetChildrenTarget};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{
    OriginalConstructionAcceptStatus, RetainedCloneRef, retained_clone_grant_admits,
}, native_decoding::{OriginalConstructionPostIdentity, OriginalConstructionPostProof}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

#[derive(Clone, Copy)]
enum SwapPost {
    Unissued,
    Pending(OriginalConstructionPostIdentity),
    Settled(OriginalConstructionPostIdentity, OriginalConstructionAcceptStatus),
}

/// 🛡️ Keeps the displaced vector private until its exact construction receipt has settled.
pub struct WorksheetSwapTransaction {
    swap: Option<WorksheetChildrenSwap>,
    receipt: SwapPost,
}

impl WorksheetSwapTransaction {
    /// 📦 Quotes binding the staged vector and its receipt state.
    pub fn birth_demand() -> RetirementDemand {
        let mut demand = WorksheetChildrenSwap::birth_demand();
        demand.copy_bytes += size_of::<Option<Self>>();
        demand
    }

    /// 📥 Admits the staged vector into the transaction at its exact private post.
    pub fn receive<S: WorksheetChildrenStorage>(
        original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S,
        target: WorksheetChildrenTarget, staged: &mut Option<Vec<XmlNode>>, output: &mut Option<Self>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        Self::stage(output, 2, effect, |swap, effect| {
            WorksheetChildrenSwap::receive(original, source, post, target, staged, swap, effect)
        })
    }

    pub fn stage(
        output: &mut Option<Self>, staging_work: u64, effect: &mut RetainedAllocationEffect<'_>,
        stage_swap: impl FnOnce(&mut Option<WorksheetChildrenSwap>, &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(ValueError::invariant("worksheet transaction output occupied")); }
            let demand = Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < staging_work + 1 || !effect.performed(1)? {
                return Ok(None);
            }
            let mut swap = None;
            let Some(mut progress) = stage_swap(&mut swap, effect).result? else {
                return Ok(None);
            };
            *output = Some(Self { swap, receipt: SwapPost::Unissued });
            progress.copied_bytes = demand.copy_bytes;
            Ok(Some(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes the physical transition and its receipt stamp.
    pub fn application_demand(&self, applied: bool) -> (RetirementDemand, u64) {
        let swap = self.swap.as_ref().expect("active worksheet swap");
        let mut demand = swap.application_demand(applied);
        if swap.applied() == applied { return (demand, 1); }
        demand.copy_bytes += size_of::<SwapPost>();
        (demand, 3)
    }

    /// ⏭️ Applies or rolls back once, then waits for that action's original receipt.
    pub fn set_applied<S: WorksheetChildrenStorage>(
        &mut self, applied: bool, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>,
        post: &mut S, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if self.post_pending() { return Ok(None); }
            let (demand, work) = self.application_demand(applied);
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(None); }
            let swap = self.swap.as_mut().expect("active worksheet swap");
            if swap.applied() == applied { return swap.set_applied(applied, original, source, post, effect).result; }
            if !effect.performed(1)? { return Ok(None); }
            let receipt = OriginalConstructionPostIdentity::from_effect(effect)?;
            let Some(mut progress) = swap.set_applied(applied, original, source, post, effect).result? else { return Ok(None); };
            self.receipt = SwapPost::Pending(receipt);
            progress.copied_bytes = demand.copy_bytes;
            Ok(Some(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    pub fn post_is_unissued(&self)->bool{matches!(self.receipt,SwapPost::Unissued)}

    /// 📬 Reports the exact outstanding physical receipt before it can be acknowledged.
    pub fn post_demand(&self) -> Option<(RetirementDemand,u64)> { self.post_pending().then_some((Self::settle_demand(), 2)) }
    /// ✅ Reports an applied exchange with accepted original Post and Work receipts.
    pub fn is_accepted(&self) -> bool { matches!(self.receipt, SwapPost::Settled(_, OriginalConstructionAcceptStatus::Accepted)) && self.swap.as_ref().is_some_and(WorksheetChildrenSwap::applied) }

    /// ⏳ Reports whether the private exchange still awaits its exact original Post.
    pub fn post_pending(&self) -> bool { matches!(self.receipt, SwapPost::Pending(_)) }

    /// 📋 Quotes clearing the exact receipt and recording acceptance.
    pub fn settle_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<SwapPost>(), depth: 1, ..Default::default() }
    }

    /// ✅ Checks the authenticated original Post and finished Work against the recorded exchange.
    pub fn settle<S: WorksheetChildrenStorage>(
        &mut self, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S,
        proof: &OriginalConstructionPostProof<'_>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let SwapPost::Pending(pending) = self.receipt else { return Ok(None); };
            let demand = Self::settle_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            let swap = self.swap.as_ref().expect("active worksheet swap");
            swap.check(original, source, post, effect)?;
            if !pending.accepts(proof) {
                return Err(ValueError::invariant("worksheet swap receipt changed"));
            }
            if !effect.performed(1)? { return Ok(None); }
            self.receipt = SwapPost::Settled(pending, proof.status());
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🔁 Returns the exact acknowledgement during recovery without charging the original Work twice.
    pub fn recover_post<S: WorksheetChildrenStorage>(
        &mut self, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S,
        proof: &OriginalConstructionPostProof<'_>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        if self.post_pending() { return self.settle(original, source, post, proof, effect); }
        let result = (|| {
            let SwapPost::Settled(receipt, status) = self.receipt else { return Ok(None); };
            let demand = Self::settle_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(None); }
            self.swap.as_ref().expect("active worksheet swap").check(original, source, post, effect)?;
            if !receipt.accepts(proof) || status != proof.status() { return Err(ValueError::invariant("worksheet swap receipt changed")); }
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: 0 }
    }

    /// 📏 Quotes returning the held vector and clearing its transaction owner.
    pub fn handback_demand() -> RetirementDemand {
        let mut demand = WorksheetChildrenSwap::handback_demand();
        demand.copy_bytes += size_of::<Option<Self>>();
        demand
    }

    /// 📤 Releases the displaced vector after acceptance, or the candidate after rollback.
    pub fn handback<S: WorksheetChildrenStorage>(
        owner: &mut Option<Self>, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>,
        post: &mut S, held: &mut Option<Vec<XmlNode>>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        Self::handback_checked(owner, held, effect, false, |swap, held, effect| {
            WorksheetChildrenSwap::handback(swap, original, source, post, held, effect)
        })
    }

    /// ♻️ Returns the transaction's vector for controlled retirement while Store holds the private post.
    pub fn handback_for_close(
        owner: &mut Option<Self>, held: &mut Option<Vec<XmlNode>>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        Self::handback_checked(owner, held, effect, true, WorksheetChildrenSwap::handback_for_close)
    }

    fn handback_checked(
        owner: &mut Option<Self>, held: &mut Option<Vec<XmlNode>>, effect: &mut RetainedAllocationEffect<'_>, closing: bool,
        handback: impl FnOnce(&mut Option<WorksheetChildrenSwap>, &mut Option<Vec<XmlNode>>, &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let Some(current) = owner.as_mut() else { return Ok(None); };
            if current.post_pending() || (!closing && !current.is_accepted() && current.swap.as_ref().expect("active worksheet swap").applied()) {
                return Err(ValueError::invariant("worksheet swap handback requires an acknowledged receipt and settled ownership"));
            }
            let demand = Self::handback_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 3 || !effect.performed(1)? {
                return Ok(None);
            }
            let Some(mut progress) = handback(&mut current.swap, held, effect).result? else {
                return Ok(None);
            };
            *owner = None;
            progress.copied_bytes = demand.copy_bytes;
            Ok(Some(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}
