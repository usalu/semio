//! 📬 Settles a tracked physical OPC write through its original Store receipt.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, native_decoding::{OriginalConstructionPostIdentity, OriginalConstructionPostProof}, retained_clone::{OriginalConstructionAcceptStatus, retained_clone_grant_admits}};
use std::mem::size_of;

#[derive(Clone, Copy)]
enum Receipt {
    Pending(OriginalConstructionPostIdentity),
    Settled(OriginalConstructionPostIdentity, OriginalConstructionAcceptStatus),
}

#[derive(Default)]
pub struct TrackedPost(Option<Receipt>);

impl TrackedPost {
    pub fn empty(&self) -> bool { self.0.is_none() }
    pub fn pending(&self) -> bool { matches!(self.0, Some(Receipt::Pending(_))) }

    pub fn demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() }
    }

    pub fn reserve(&self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<OriginalConstructionPostIdentity>, ValueError> {
        if !self.empty() { return Err(changed()); }
        let identity = OriginalConstructionPostIdentity::from_effect(effect)?;
        Ok(effect.performed(1)?.then_some(identity))
    }

    pub fn record(&mut self, identity: OriginalConstructionPostIdentity) { self.0 = Some(Receipt::Pending(identity)); }

    pub fn acknowledge(
        &mut self, proof: &OriginalConstructionPostProof<'_>, effect: &mut RetainedAllocationEffect<'_>, recover: bool,
        authenticate: impl FnOnce(&RetainedAllocationEffect<'_>) -> Result<(), ValueError>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let (identity, status) = match self.0.ok_or_else(changed)? {
            Receipt::Pending(identity) => (identity, None),
            Receipt::Settled(identity, status) if recover => (identity, Some(status)),
            _ => return Err(changed()),
        };
        let demand = Self::demand();
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(Default::default()); }
        if !identity.accepts(proof) { return Err(changed()); }
        authenticate(effect)?;
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if let Some(status) = status {
            return if status == proof.status() { Ok(progress) } else { Err(changed()) };
        }
        if effect.remaining_work_units()? < 2 || !effect.performed(2)? { return Ok(Default::default()); }
        self.0 = Some(Receipt::Settled(identity, proof.status()));
        Ok(progress)
    }
}

fn changed() -> ValueError { ValueError::invariant("OPC tracked Post changed its original construction receipt") }
