//! 🤝️ Bounded independent receiving from a retained, pinned mesh resource.

use crate::math::{Mesh3dFault, Mesh3dOwnershipStep, Mesh3dResourceIdentity, Mesh3dResourceLoan, Mesh3dResourceOwner, Mesh3dResourceReceiving, Mesh3dSchema, MESH3D_PAGE_BYTES};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand};

/// 📥️ Copies an unlabeled mesh under a source loan into a distinct render owner.
pub struct World3dMeshReceiving {
    loan: Option<Mesh3dResourceLoan>,
    receiver: Option<Mesh3dResourceReceiving>,
    destination: Option<Mesh3dResourceOwner>,
    bytes: [u8; 64],
    length: usize,
    offset: usize,
    extent: usize,
    schema: Mesh3dSchema,
    target: Mesh3dResourceIdentity,
    closing: bool,
    finished: bool,
}

impl World3dMeshReceiving {
    /// 📌️ Pins the exact cached source before allocating the destination.
    pub fn admit(source: &Mesh3dResourceOwner, target: Mesh3dResourceIdentity, grant: RetainedCloneGrant) -> Result<Option<(Self, RetainedCloneProgress)>, Mesh3dFault> {
        let identity = source.identity();
        if identity.revision != target.revision || identity.cache_epoch != target.cache_epoch || identity.source_slot != target.source_slot || target.operation == 0 || target.generation == 0 {
            return Err(Mesh3dFault::Stale);
        }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok(None);
        }
        let lease = source.lease().ok_or(Mesh3dFault::Closing)?;
        if lease.original_component_counts()? != [0; 3] {
            return Err(Mesh3dFault::Schema);
        }
        let schema = lease.schema()?;
        let extent = lease.original_geometry_bytes()?;
        let Some((loan, progress)) = source.loan(grant)? else { return Ok(None) };
        Ok(Some((Self { loan: Some(loan), receiver: None, destination: None, bytes: [0; 64], length: 0, offset: 0, extent, schema, target, closing: false, finished: false }, progress)))
    }

    /// 🎟️ Quotes the next advance without touching either owner.
    pub fn advance_demands(&self) -> Result<RetirementDemand, Mesh3dFault> {
        if self.closing {
            return Err(Mesh3dFault::Closing);
        }
        if self.finished {
            return Ok(Default::default());
        }
        if self.destination.is_some() {
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        match self.receiver.as_ref() {
            None => Ok(RetirementDemand { depth: 1, ..Default::default() }),
            Some(receiver) if receiver.is_ready() => Ok(RetirementDemand { depth: 1, ..Default::default() }),
            Some(receiver) => receiver.unlabeled_advance_demands(),
        }
    }
    /// ⏭️ Advances one allocation, page read, field write, or ownership transfer.
    pub fn advance(&mut self, grant: RetainedCloneGrant) -> Result<Mesh3dOwnershipStep, Mesh3dFault> {
        if self.closing {
            return Err(Mesh3dFault::Closing);
        }
        if self.finished {
            return Ok(Mesh3dOwnershipStep { complete: true, ..Default::default() });
        }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok(Default::default());
        }
        if self.destination.is_some() {
            self.receiver.take();
            self.finished = true;
            return Ok(Mesh3dOwnershipStep { complete: true, progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } });
        }
        if self.receiver.is_none() {
            let Some((receiver, progress)) = Mesh3dResourceReceiving::admit(self.target, self.schema, [0; 3], self.extent, grant)? else { return Ok(Default::default()) };
            self.receiver = Some(receiver);
            return Ok(Mesh3dOwnershipStep { progress, ..Default::default() });
        }
        let receiver = self.receiver.as_mut().ok_or(Mesh3dFault::Order)?;
        if receiver.is_ready() {
            let Some((owner, progress)) = receiver.take_ready(grant) else { return Ok(Default::default()) };
            self.destination = Some(owner);
            return Ok(Mesh3dOwnershipStep { progress, ..Default::default() });
        }
        let demand = receiver.unlabeled_advance_demands()?;
        if grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth {
            return Ok(Default::default());
        }
        let progress = receiver.advance(grant)?;
        if progress != RetainedCloneProgress::default() { return Ok(Mesh3dOwnershipStep { progress, ..Default::default() }); }
        if receiver.geometry_write_pending() || self.length != 0 {
            let start = self.offset - self.length;
            let result = receiver.receive_geometry(start, &self.bytes[..self.length], grant)?;
            self.bytes.copy_within(result.consumed_bytes..self.length, 0);
            self.length -= result.consumed_bytes;
            return Ok(Mesh3dOwnershipStep { progress: result.progress, ..Default::default() });
        }
        if self.offset >= self.extent { return Ok(Default::default()); }
        let count = (self.extent - self.offset).min(64).min(MESH3D_PAGE_BYTES - self.offset % MESH3D_PAGE_BYTES).min(grant.maximum_copy_bytes);
        if count == 0 { return Ok(Default::default()); }
        let lease = self.loan.as_ref().and_then(Mesh3dResourceLoan::lease).ok_or(Mesh3dFault::Closing)?;
        let start = self.offset % MESH3D_PAGE_BYTES;
        lease.with_original_page(self.offset / MESH3D_PAGE_BYTES, |page| self.bytes[..count].copy_from_slice(&page[start..start + count]))?;
        self.offset += count;
        self.length = count;
        Ok(Mesh3dOwnershipStep { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() }, ..Default::default() })
    }
    pub fn take_destination(&mut self, grant: RetainedCloneGrant) -> Option<(Mesh3dResourceOwner, RetainedCloneProgress)> {
        if !self.finished || self.closing || grant.maximum_items == 0 || grant.maximum_depth == 0 { return None; }
        self.destination.take().map(|owner| (owner, RetainedCloneProgress { copied_items: 1, ..Default::default() }))
    }
    pub fn close_demands(&self, work: usize) -> Result<RetirementDemand, Mesh3dFault> {
        if let Some(owner) = self.destination.as_ref() { return owner.close_demands(work); }
        if let Some(receiver) = self.receiver.as_ref() { return receiver.close_demands(work); }
        Ok(if self.loan.is_some() { RetirementDemand { depth: 1, ..Default::default() } } else { Default::default() })
    }
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Result<Mesh3dOwnershipStep, Mesh3dFault> {
        if self.terminal_is_empty() { return Ok(Mesh3dOwnershipStep { complete: true, ..Default::default() }); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(Default::default()); }
        self.closing = true;
        if let Some(owner) = self.destination.as_mut() {
            let mut step = owner.close_step(grant)?;
            if step.complete { self.destination.take(); }
            step.complete = false;
            return Ok(step);
        }
        if let Some(receiver) = self.receiver.as_mut() {
            let mut step = receiver.close_step(grant)?;
            if step.complete { self.receiver.take(); }
            step.complete = false;
            return Ok(step);
        }
        if let Some(loan) = self.loan.as_mut() {
            let mut step = loan.return_step(grant)?;
            if step.complete { self.loan.take(); }
            step.complete = self.loan.is_none();
            return Ok(step);
        }
        Ok(Mesh3dOwnershipStep { complete: true, ..Default::default() })
    }
    pub fn terminal_is_empty(&self) -> bool { self.loan.is_none() && self.receiver.is_none() && self.destination.is_none() }
}
impl Drop for World3dMeshReceiving {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "mesh receiver dropped before paid close"); }
}
impl semio_framework_value::retirement::RetireOwned for World3dMeshReceiving {
    type RetirementCursor = Self;
    fn retirement_seed(self) -> Self {
        self
    }
    fn retirement_birth_bytes(&self) -> Option<usize> {
        Some(std::mem::size_of::<Self>())
    }
    fn controlled_retirement_supported() -> bool {
        true
    }
    fn retirement_element_copy_bytes() -> usize {
        std::mem::size_of::<Self>()
    }
}

impl semio_framework_value::retirement::RetirementCursor for World3dMeshReceiving {
    fn next_demand(&self, body: usize) -> Result<RetirementDemand, semio_framework_value::ValueError> {
        self.close_demands(body).map_err(|_| semio_framework_value::ValueError::invariant("mesh receiver cannot quote retirement"))
    }
    fn close_into<'r>(
        &mut self,
        _body: usize,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
        reply: semio_framework_value::retained_clone::OriginalEffectReply<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>,
    ) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>, semio_framework_value::ValueError> {
        use semio_framework_value::retirement::RetirementStep;
        let grant = effect.grant();
        let demand = self.close_demands(grant.maximum_copy_bytes).map_err(|_| semio_framework_value::ValueError::invariant("mesh receiver cannot quote retirement"))?;
        if self.terminal_is_empty() {
            return Ok(reply.complete(Ok(RetirementStep::Complete(0))));
        }
        if grant.maximum_items == 0
            || grant.maximum_copy_bytes < demand.copy_bytes
            || grant.maximum_capacity_bytes < demand.capacity_bytes
            || grant.maximum_release_bytes < demand.release_bytes
            || grant.maximum_depth < demand.depth
            || effect.maximum_work_units() == 0
        {
            return Ok(reply.complete(Ok(RetirementStep::BudgetExhausted)));
        }
        let step = match effect.performed(1) {
            Ok(true) => match self.close_step(grant) {
                Ok(step) if step.progress != RetainedCloneProgress::default() => RetirementStep::Progress(step.progress, 1),
                Ok(step) if step.complete => RetirementStep::Complete(1),
                Ok(_) | Err(Mesh3dFault::Busy) => RetirementStep::Pending(1),
                Err(_) => RetirementStep::Failure(semio_framework_value::ValueError::invariant("mesh receiver retirement failed").into(), 1),
            },
            Ok(false) => RetirementStep::Failure(semio_framework_value::ValueError::invariant("mesh receiver retirement exceeded its work grant").into(), 1),
            Err(error) => RetirementStep::Failure(error.into(), 1),
        };
        Ok(reply.complete(Ok(step)))
    }
    fn recover_close_into<'r>(
        &mut self,
        _body: usize,
        _: &mut semio_framework_value::RetainedAllocationEffect<'_>,
        _: semio_framework_value::retained_clone::OriginalEffectReply<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>,
    ) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>, semio_framework_value::ValueError> {
        Err(semio_framework_value::ValueError::invariant("mesh receiver close has no unrecorded callback"))
    }
    fn terminal_is_empty(&self) -> bool {
        World3dMeshReceiving::terminal_is_empty(self)
    }
    fn terminal_release_bytes(&self) -> Option<usize> {
        self.terminal_is_empty().then_some(std::mem::size_of::<Self>())
    }
}
