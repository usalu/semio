//! ♻️ Controlled render custody for a clean native resource bundle.

use super::*;
use semio_framework_value::{
    retained_clone::{OriginalEffectReply, OriginalEffectReplyComplete},
    retirement::{RetireOwned, RetirementCursor, RetirementStep},
    OriginalRetirementFailure, RetainedAllocationEffect, ValueError, ValueRefusalKind,
};

fn refusal(error: UiNativeResourceFailure) -> OriginalRetirementFailure {
    let progress = error.retained_progress();
    let (kind, detail) = match error {
        UiNativeResourceFailure::Mesh(fault) => (ValueRefusalKind::InvariantViolated, mesh_fault_name(fault)),
        UiNativeResourceFailure::Storage(fault) => (ValueRefusalKind::from_wire(fault.kind.as_str()).unwrap_or(ValueRefusalKind::InvariantViolated), fault.reason),
        UiNativeResourceFailure::Allocation(fault) => (ValueRefusalKind::from_wire(fault.kind.as_str()).unwrap_or(ValueRefusalKind::InvariantViolated), fault.reason),
    };
    OriginalRetirementFailure::from(ValueError::literal(kind, detail)).with_retained_progress(progress)
}

/// 📦️ Owns a clean multi-mesh bundle until tree donation or paid cancellation.
pub struct UiNativeRenderBundle {
    resources: Option<UiNativeResources>,
    closing: bool,
    identity: Option<Mesh3dResourceIdentity>,
}
impl Default for UiNativeRenderBundle {
    fn default() -> Self {
        Self { resources: Some(UiNativeResources::default()), closing: false, identity: None }
    }
}
impl UiNativeRenderBundle {
    pub fn identity(&self) -> Option<Mesh3dResourceIdentity> {
        self.identity
    }
    /// 📌️ Borrows one retained master so a render can admit its own independent loan.
    pub fn row(&self, index: usize) -> Option<&UiNativeMeshResource> {
        self.resources.as_ref()?.row(index)
    }
    pub fn len(&self) -> usize {
        self.resources.as_ref().map_or(0, UiNativeResources::len)
    }
    pub fn admission_demands(&self) -> Result<RetirementDemand, UiNativeResourceFailure> {
        if self.closing {
            return Err(UiNativeResourceFailure::Mesh(Mesh3dFault::Closing));
        }
        let mut demand = self.resources.as_ref().ok_or(UiNativeResourceFailure::Mesh(Mesh3dFault::Order))?.admission_demands()?;
        if self.identity.is_none() && demand.copy_bytes != 0 {
            demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<Mesh3dResourceIdentity>>()).ok_or(UiNativeResourceFailure::Mesh(Mesh3dFault::ByteCapacity))?;
        }
        Ok(demand)
    }
    pub fn admit_row(&mut self, source: &mut Option<UiNativeMeshResource>, expected: Mesh3dResourceIdentity, grant: RetainedCloneGrant) -> Result<Mesh3dOwnershipStep, UiNativeResourceFailure> {
        if self.closing {
            return Err(UiNativeResourceFailure::Mesh(Mesh3dFault::Closing));
        }
        if source.is_none() {
            return Ok(Mesh3dOwnershipStep { complete: true, ..Default::default() });
        }
        if let Some(row) = source.as_ref() {
            if !row.owner.is_available() {
                return Err(UiNativeResourceFailure::Mesh(Mesh3dFault::Closing));
            }
            if row.owner.identity() != expected
                || self.identity.is_some_and(|identity| identity.operation != expected.operation || identity.generation != expected.generation || identity.revision != expected.revision || identity.cache_epoch != expected.cache_epoch)
            {
                return Err(UiNativeResourceFailure::Mesh(Mesh3dFault::Stale));
            }
        }
        let demand = self.admission_demands()?;
        if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes {
            return Ok(Default::default());
        }
        let first = self.identity.is_none() && demand.copy_bytes != 0;
        let mut row_grant = grant;
        if first {
            row_grant.maximum_copy_bytes -= size_of::<Option<Mesh3dResourceIdentity>>();
        }
        let mut step = self.resources.as_mut().ok_or(UiNativeResourceFailure::Mesh(Mesh3dFault::Order))?.admit_row(source, row_grant)?;
        if step.complete && first {
            self.identity = Some(expected);
            step.progress.copied_bytes += size_of::<Option<Mesh3dResourceIdentity>>();
        }
        Ok(step)
    }
    /// 🎟️ Quotes the whole-bundle transfer without moving the resources.
    pub fn donation_demands(&self) -> Result<RetirementDemand, UiNativeResourceFailure> {
        if self.closing {
            return Err(UiNativeResourceFailure::Mesh(Mesh3dFault::Closing));
        }
        Ok(if self.resources.is_some() { RetirementDemand { copy_bytes: size_of::<UiNativeResources>(), depth: 1, ..Default::default() } } else { Default::default() })
    }
    /// 📤️ Donates the whole bundle after the recipient can pay its inline transfer.
    pub fn take_ready(&mut self, grant: RetainedCloneGrant) -> Option<(UiNativeResources, RetainedCloneProgress)> {
        if self.closing || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < size_of::<UiNativeResources>() {
            return None;
        }
        self.resources.take().map(|resources| (resources, RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<UiNativeResources>(), ..Default::default() }))
    }
    pub fn close_demands(&self, work: usize) -> Result<RetirementDemand, UiNativeResourceFailure> {
        match self.resources.as_ref() {
            None => Ok(Default::default()),
            Some(resources) if resources.terminal_is_empty() => Ok(RetirementDemand { copy_bytes: size_of::<UiNativeResources>(), depth: 1, ..Default::default() }),
            Some(resources) => resources.close_demands(work),
        }
    }
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Result<Mesh3dOwnershipStep, UiNativeResourceFailure> {
        if self.resources.is_none() {
            return Ok(Mesh3dOwnershipStep { complete: true, ..Default::default() });
        }
        let demand = self.close_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes {
            return Ok(Default::default());
        }
        let resources = self.resources.as_mut().expect("checked resource bundle");
        if resources.terminal_is_empty() {
            self.closing = true;
            self.resources.take();
            return Ok(Mesh3dOwnershipStep { complete: true, progress: RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<UiNativeResources>(), ..Default::default() } });
        }
        let mut step = resources.close_step(grant)?;
        if step.progress != RetainedCloneProgress::default() {
            self.closing = true;
        }
        step.complete = false;
        Ok(step)
    }
    pub fn terminal_is_empty(&self) -> bool {
        self.resources.is_none()
    }
}
impl Drop for UiNativeRenderBundle {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "native render bundle dropped before paid donation or close");
    }
}
impl RetireOwned for UiNativeRenderBundle {
    type RetirementCursor = Self;
    fn retirement_seed(self) -> Self {
        self
    }
    fn retirement_birth_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }
    fn controlled_retirement_supported() -> bool {
        true
    }
    fn retirement_element_copy_bytes() -> usize {
        size_of::<Self>()
    }
}
impl RetirementCursor for UiNativeRenderBundle {
    fn next_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.close_demands(body).map_err(|_| ValueError::invariant("native render bundle cannot quote retirement"))
    }
    fn close_into<'r>(&mut self, _body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetirementStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetirementStep, OriginalRetirementFailure>, ValueError> {
        let grant = effect.grant();
        let demand = self.close_demands(grant.maximum_copy_bytes).map_err(|_| ValueError::invariant("native render bundle cannot quote retirement"))?;
        if self.terminal_is_empty() { return Ok(reply.complete(Ok(RetirementStep::Complete(0)))); }
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth || effect.maximum_work_units() == 0 { return Ok(reply.complete(Ok(RetirementStep::BudgetExhausted))); }
        let step = match effect.performed(1) {
            Ok(true) => match self.close_step(grant) {
                Ok(step) if step.progress != RetainedCloneProgress::default() => RetirementStep::Progress(step.progress, 1),
                Ok(step) if step.complete => RetirementStep::Complete(1),
                Ok(_) | Err(UiNativeResourceFailure::Mesh(Mesh3dFault::Busy)) => RetirementStep::Pending(1),
                Err(error) => RetirementStep::Failure(refusal(error), 1),
            },
            Ok(false) => RetirementStep::Failure(ValueError::invariant("native render bundle retirement exceeded its work grant").into(), 1),
            Err(error) => RetirementStep::Failure(error.into(), 1),
        };
        Ok(reply.complete(Ok(step)))
    }
    fn recover_close_into<'r>(&mut self, _body: usize, _: &mut RetainedAllocationEffect<'_>, _: OriginalEffectReply<'r, RetirementStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetirementStep, OriginalRetirementFailure>, ValueError> {
        Err(ValueError::invariant("native render bundle close has no unrecorded callback"))
    }
    fn terminal_is_empty(&self) -> bool { UiNativeRenderBundle::terminal_is_empty(self) }
    fn terminal_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
}
