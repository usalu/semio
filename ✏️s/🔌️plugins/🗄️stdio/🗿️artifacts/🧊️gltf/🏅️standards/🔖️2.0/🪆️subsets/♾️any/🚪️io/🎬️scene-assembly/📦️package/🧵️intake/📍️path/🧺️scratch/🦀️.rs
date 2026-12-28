//! 🧺️ Funded paged bytes for an incrementally rewound package path.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::paged::PagedBytes;

/// 📍️ Holds original pages and a logical prefix; rewound bytes remain owned until paid retirement.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct PackagePathScratch { bytes: PagedBytes<{isize::MAX as usize}>, len: usize, closed: bool }
impl PackagePathScratch {
    /// 📐️ Quotes creation of the fixed scratch frame before its first retained turn.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    pub fn needs_backing(&self) -> bool { !self.closed && self.len == self.bytes.len() && self.bytes.reserved_byte_slots() == 0 }
    /// 📐️ Quotes one original page reservation or one append/overwrite action.
    pub fn append_demand(&self) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.closed { return Err(ValueError::invariant("path scratch is closed")); }
        if self.needs_backing() { return Ok(Some((self.bytes.byte_backing_demand()?, self.bytes.byte_backing_work()?))); }
        if self.len < self.bytes.len() {
            let pages = self.bytes.retained_bytes();
            let depth = pages.next_get_depth_demand(self.len).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| ValueError::invariant("scratch depth overflow"))?;
            let work = pages.get_source_work_demand(self.len).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| ValueError::invariant("scratch work overflow"))?;
            return Ok(Some((RetirementDemand { copy_bytes: std::mem::size_of::<usize>() + 2, depth, ..Default::default() }, work)));
        }
        let pages = self.bytes.retained_bytes(); let mut demand = pages.push_reserved_source_demand().map_err(ValueError::from)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<usize>() + 1).ok_or_else(|| ValueError::invariant("scratch copy overflow"))?;
        Ok(Some((demand, pages.push_reserved_source_work_demand().map_err(ValueError::from)?.checked_add(1).ok_or_else(|| ValueError::invariant("scratch work overflow"))?)))
    }
    /// 🧱️ Admits one original backing page without consuming an octet.
    pub fn reserve(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if !self.needs_backing() { return Ok(Default::default()); }
        self.bytes.reserve_byte_backing_funded(effect)
    }
    /// 🫳️ Consumes one octet into an admitted page or an existing rewound slot.
    pub fn append(&mut self, input: &mut Option<u8>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if input.is_none() { return Ok(Default::default()); }
        if self.needs_backing() { return Err(ValueError::invariant("scratch needs admitted backing")); }
        let (demand, work) = self.append_demand()?.ok_or_else(|| ValueError::invariant("scratch has no append demand"))?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(Default::default()); }
        if self.len < self.bytes.len() {
            let pages = self.bytes.retained_bytes_mut(); let quote = pages.get_source_work_demand(self.len).map_err(ValueError::from)?;
            let turn = pages.get_mut_source_step(self.len, quote);
            let actual = u64::try_from(turn.work).map_err(|_| ValueError::invariant("scratch work overflow"))?;
            if !effect.performed(actual)? { return Err(ValueError::invariant("scratch lookup exceeded Work")); }
            let target = turn.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("scratch slot disappeared"))?;
            if !effect.performed(1)? { return Err(ValueError::invariant("scratch overwrite exceeded Work")); }
            *target = input.take().expect("funded scratch byte"); self.len += 1;
            return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() });
        }
        if !effect.performed(1)? { return Err(ValueError::invariant("scratch append exceeded Work")); }
        let turn = self.bytes.retained_bytes_mut().push_reserved_effect(input, effect); let mut progress = turn.result?.progress();
        if input.is_none() { self.len += 1; progress.copied_bytes += std::mem::size_of::<usize>() + 1; }
        Ok(progress)
    }
    /// 📐️ Quotes one original page lookup and copied scratch byte.
    pub fn read_demand(&self, offset: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closed || offset >= self.len { return Err(ValueError::invariant("scratch read exceeds its logical prefix")); }
        let pages = self.bytes.retained_bytes();
        let depth = pages.next_get_depth_demand(offset).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| ValueError::invariant("scratch depth overflow"))?;
        let work = pages.get_source_work_demand(offset).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| ValueError::invariant("scratch work overflow"))?;
        Ok((RetirementDemand { copy_bytes: 1, depth, ..Default::default() }, work))
    }
    /// 👁️ Copies one byte only after the actual root-to-page traversal has been paid.
    pub fn read(&self, offset: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, u8)>, ValueError> {
        let (demand, work) = self.read_demand(offset)?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        let pages = self.bytes.retained_bytes(); let quote = pages.get_source_work_demand(offset).map_err(ValueError::from)?; let turn = pages.get_source_step(offset, quote);
        let actual = u64::try_from(turn.work).map_err(|_| ValueError::invariant("scratch work overflow"))?;
        if !effect.performed(actual)? { return Err(ValueError::invariant("scratch read exceeded Work")); }
        let byte = *turn.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("scratch byte disappeared"))?;
        if !effect.performed(1)? { return Err(ValueError::invariant("scratch byte exceeded Work")); }
        Ok(Some((RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() }, byte)))
    }
    /// 📐️ Quotes rewinding the logical prefix by one byte.
    pub fn rewind_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<usize>(), depth: 1, ..Default::default() } }
    /// ↩️ Rewinds one byte while preserving backing for later overwrite or controlled retirement.
    pub fn rewind(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.closed || self.len == 0 { return Err(ValueError::invariant("scratch cannot rewind")); }
        let demand = Self::rewind_demand(); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scratch rewind exceeded Work")); }
        self.len -= 1; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📐️ Quotes transfer of the fixed scratch owner to controlled retirement.
    pub fn handoff_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Self>() + std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
    /// ♻️ Moves all original pages to a vacant retirement receiver, including rewound bytes.
    pub fn handoff(&mut self, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.closed || output.is_some() { return Err(ValueError::invariant("scratch retirement receiver is unavailable")); }
        let demand = Self::handoff_demand(); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scratch handoff exceeded Work")); }
        let mut retired = std::mem::take(self); retired.closed = true; *output = Some(retired); self.closed = true;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}
