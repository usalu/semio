//! 📦️ Paid destination ownership for one verified thumbnail leaf.

use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ByteBuffer;

/// 🧱️ One destination leaf, retained until transfer or controlled close.
#[derive(semio_framework_value::RetireOwned)]
pub struct ThumbnailOwnedLeaf {
    index: u32,
    count: u32,
    source_pointer: usize,
    source_digest: RemodelingContentDigest,
    length: usize,
    bytes: Vec<u8>,
    complete: bool,
    failed: bool,
    transferred: bool,
}

impl ThumbnailPixelJob {
    /// 📏️ Quotes the fixed metadata birth of one destination leaf.
    pub fn owned_leaf_birth_demand(&self) -> Option<(RetirementDemand, u64)> {
        let (_, _, bytes) = self.verified_parts()?;
        (!self.leaf_lent && self.leaf_offset < bytes.len()).then_some((RetirementDemand { copy_bytes: std::mem::size_of::<ThumbnailOwnedLeaf>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📥️ Starts one destination owner without allocating or moving the source backing.
    pub fn begin_owned_leaf_with_effect(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ThumbnailOwnedLeaf, RetainedCloneProgress)>, ValueError> {
        let Some((demand, units)) = self.owned_leaf_birth_demand() else { return Ok(None) };
        if !effect.funds(demand, units)? { return Ok(None); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "verified leaf birth refused")); }
        self.leaf_lent = true;
        let bytes = self.decoder.source();
        let end = self.leaf_offset.saturating_add(REMODELING_DURABLE_CHUNK_RAW_BYTES).min(bytes.len());
        let leaf = ThumbnailOwnedLeaf { index: (self.leaf_offset / REMODELING_DURABLE_CHUNK_RAW_BYTES) as u32, count: bytes.len().div_ceil(REMODELING_DURABLE_CHUNK_RAW_BYTES) as u32, source_pointer: bytes.as_ptr() as usize, source_digest: self.digest, length: end - self.leaf_offset, bytes: Vec::new(), complete: false, failed: false, transferred: false };
        Ok(Some((leaf, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }
}

impl ThumbnailOwnedLeaf {
    /// 🔢️ The destination index and total number of leaves.
    pub fn position(&self) -> (u32, u32) { (self.index, self.count) }

    /// 📏️ Quotes one bounded allocation and copy from the still-owned verified source.
    pub fn copy_demand(&self, source: &ThumbnailPixelJob) -> Option<(RetirementDemand, u64)> {
        let (_, digest, bytes) = source.verified_parts()?;
        let valid = !self.complete && !self.failed && !self.transferred && self.bytes.capacity() == 0 && source.leaf_lent && source.leaf_offset / REMODELING_DURABLE_CHUNK_RAW_BYTES == self.index as usize && bytes.as_ptr() as usize == self.source_pointer && digest == self.source_digest && self.length > 0 && self.length <= REMODELING_DURABLE_CHUNK_RAW_BYTES && source.leaf_offset.checked_add(self.length).is_some_and(|end| end <= bytes.len());
        valid.then_some((RetirementDemand { copy_bytes: self.length, capacity_bytes: self.length, depth: 1, ..Default::default() }, self.length as u64))
    }

    /// 🧾️ Funds the destination allocation and copies only the current verified leaf.
    pub fn copy_with_effect(&mut self, source: &ThumbnailPixelJob, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneStep>, ValueError> {
        let Some((demand, units)) = self.copy_demand(source) else { return Ok(None) };
        if !effect.funds(demand, units)? { return Ok(Some(RetainedCloneStep::Progress(Default::default()))); }
        if effect.actual().is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "leaf allocation marker is occupied")); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "verified leaf copy refused")); }
        *effect.actual() = Some(0);
        let result = self.bytes.try_reserve_exact(self.length);
        let actual = self.bytes.capacity();
        *effect.actual() = Some(actual);
        let allocated = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: actual, ..Default::default() };
        if result.is_err() || actual < self.length || actual > effect.grant().maximum_capacity_bytes {
            self.failed = true;
            return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "verified leaf allocation refused").with_retained_progress(allocated));
        }
        let start = source.leaf_offset;
        self.bytes.extend_from_slice(&source.decoder.source()[start..start + self.length]);
        self.complete = true;
        Ok(Some(RetainedCloneStep::Complete(RetainedCloneProgress { copied_bytes: self.length, ..allocated })))
    }

    /// 📏️ Quotes the fixed ownership move into an append-content byte buffer.
    pub fn transfer_demand(&self) -> Option<(RetirementDemand, u64)> {
        (self.complete && !self.failed && !self.transferred).then_some((RetirementDemand { copy_bytes: std::mem::size_of::<ByteBuffer>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📤️ Transfers a complete exact leaf; the caller acknowledges the source only after custody accepts it.
    pub fn take_with_effect(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ByteBuffer, RetainedCloneProgress)>, ValueError> {
        let Some((demand, units)) = self.transfer_demand() else { return Ok(None) };
        if !effect.funds(demand, units)? { return Ok(None); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "verified leaf transfer refused")); }
        self.transferred = true;
        Ok(Some((ByteBuffer(std::mem::take(&mut self.bytes)), RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// ♻️ Returns a denied, failed or untransferred destination to controlled retirement.
    pub fn into_retirement(self) -> Result<ControlledRetirement<Self>, (ValueError, Self)> { ControlledRetirement::new(self) }
}
