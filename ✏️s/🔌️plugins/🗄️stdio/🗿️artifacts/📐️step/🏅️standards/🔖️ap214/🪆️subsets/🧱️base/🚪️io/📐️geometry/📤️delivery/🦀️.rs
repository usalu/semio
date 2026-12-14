//! 📤️ Retained STEP output admission, transfer, and retirement.
use super::{StepLengthUnit, StepWrite, StepWriteSource};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::retained_clone_grant_admits};

/// 🪜 Outcome of one original writer turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepDeliveryStep { Pending(RetainedCloneProgress), Progress(RetainedCloneProgress), Ready(RetainedCloneProgress), Refused(RetainedCloneProgress) }
impl StepDeliveryStep {
    /// 📊 Returns the exact original retained receipt.
    pub fn progress(self) -> RetainedCloneProgress { match self { Self::Pending(p) | Self::Progress(p) | Self::Ready(p) | Self::Refused(p) => p } }
}

/// 🧺 Owns a writer until its bounded output is transferred or retired.
pub struct StepDelivery { writer: StepWrite, limit: usize, closing: bool, transferred: bool, refused: bool }
impl StepDelivery {
    /// 🧷 Binds the original solid and the recipient's maximum releasable output capacity.
    pub fn new(source: StepWriteSource<'_>, unit: StepLengthUnit, release_limit: usize) -> Self { Self { writer: StepWrite::new(source, unit), limit: release_limit, closing: false, transferred: false, refused: false } }
    /// 📏 Quotes work including the release loan needed before output allocation.
    pub fn demand(&self, source: StepWriteSource<'_>) -> Result<RetirementDemand, ValueError> {
        if self.closing { return Ok(self.writer.close_demand()); }
        let mut demand = self.writer.demand(source)?;
        if demand.capacity_bytes > self.limit { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        demand.release_bytes = demand.capacity_bytes;
        Ok(demand)
    }
    /// 📤 Reports whether the original output can be transferred.
    pub fn ready(&self) -> bool { !self.closing && !self.transferred && self.writer.ready() }
    /// 🧮 Returns the allocator-reported capacity still owned here.
    pub fn output_capacity(&self) -> usize { self.writer.output_capacity() }
    /// ⏭️ Advances one paid writer turn and refuses an output beyond its original release limit.
    pub fn step(&mut self, source: StepWriteSource<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<StepDeliveryStep, ValueError> {
        if self.refused { return Ok(StepDeliveryStep::Refused(Default::default())); }
        if self.closing || self.transferred { return Err(ValueError::invariant("STEP delivery is closing or transferred")); }
        if self.writer.ready() { self.writer.demand(source)?; return Ok(StepDeliveryStep::Ready(Default::default())); }
        let measured = self.writer.demand(source)?;
        if measured.capacity_bytes > self.limit {
            if !retained_clone_grant_admits(effect.grant(), RetirementDemand { depth: 1, ..Default::default() }) || !effect.performed(1)? { return Ok(StepDeliveryStep::Pending(Default::default())); }
            self.refused = true; self.begin_close();
            return Ok(StepDeliveryStep::Refused(RetainedCloneProgress { copied_items: 1, ..Default::default() }));
        }
        let demand = self.demand(source)?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(StepDeliveryStep::Pending(Default::default())); }
        let progress = self.writer.step(source, effect)?;
        if demand.capacity_bytes > 0 && (self.writer.output_capacity() > self.limit || self.writer.output_capacity() > effect.grant().maximum_release_bytes) {
            self.refused = true; self.begin_close(); return Ok(StepDeliveryStep::Refused(progress));
        }
        Ok(if self.writer.ready() { StepDeliveryStep::Ready(progress) } else if progress == RetainedCloneProgress::default() { StepDeliveryStep::Pending(progress) } else { StepDeliveryStep::Progress(progress) })
    }
    /// 📦 Transfers the completed original allocation into an empty recipient slot.
    pub fn transfer(&mut self, source: StepWriteSource<'_>, output: &mut Option<String>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if !self.ready() || output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "STEP delivery requires a ready output and empty recipient")); }
        self.writer.demand(source)?;
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<String>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
        *output = Some(self.writer.take_output(source)?); self.transferred = true;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
    /// 🛑 Begins original writer retirement.
    pub fn begin_close(&mut self) { self.closing = true; self.writer.begin_close(); }
    /// 📏 Quotes retirement of the exact allocator-reported capacity.
    pub fn close_demand(&self) -> RetirementDemand { self.writer.close_demand() }
    /// 🧹 Releases retained output once under the original effect.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> { self.begin_close(); self.writer.close_step(effect) }
    /// ✅ Reports completed writer retirement.
    pub fn terminal_is_empty(&self) -> bool { self.writer.terminal_is_empty() }
}
impl Drop for StepDelivery { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "STEP delivery requires original retirement"); } }
