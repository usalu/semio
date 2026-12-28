//! 🗃️ Paid paged custody for a provisional package member.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::paged::PagedBytes;

/// 📦️ A member remains provisional until its archive decoder verifies the complete body.
#[derive(semio_framework_value::RetireOwned)]
pub struct PackageMemberBytes { expected: usize, bytes: PagedBytes<{1 << 30}>, moved: bool }
impl PackageMemberBytes {
    /// 📏️ Creates an empty owner with an already admitted uncompressed extent.
    pub fn new(expected: usize) -> Result<Self, super::PackageIntakeError> {
        if expected > super::MAX_PACKAGE_BYTES { return Err(super::PackageIntakeError::TooLarge); }
        Ok(Self { expected, bytes: PagedBytes::default(), moved: false })
    }
    pub fn expected_len(&self) -> usize { self.expected }
    pub fn len(&self) -> usize { self.bytes.len() }
    pub fn is_complete(&self) -> bool { !self.moved && self.len() == self.expected }
    pub fn bytes(&self) -> &PagedBytes<{1 << 30}> { &self.bytes }
    /// ⛽️ Quotes the next allocation or individual byte placement and its actual work.
    pub fn next_append_demand(&self) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.moved || self.is_complete() { return Ok(None); }
        if self.bytes.reserved_byte_slots() == 0 { return Ok(Some((self.bytes.byte_backing_demand()?, self.bytes.byte_backing_work()?))); }
        let pages = self.bytes.retained_bytes();
        Ok(Some((pages.push_reserved_source_demand().map_err(ValueError::from)?, pages.push_reserved_source_work_demand().map_err(ValueError::from)?)))
    }
    /// 🧱️ Allocates at most one funded page without consuming an input octet.
    pub fn reserve(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.moved || self.is_complete() || self.bytes.reserved_byte_slots() != 0 { return Ok(Default::default()); }
        self.bytes.reserve_byte_backing_funded(effect)
    }
    /// 🫳️ Consumes one octet only after page, copy and original Work admission.
    pub fn append(&mut self, byte: &mut Option<u8>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedWorkOutcome, super::PackageIntakeError> {
        if self.moved { return Err(super::PackageIntakeError::WrongStage); }
        if self.is_complete() { return Err(super::PackageIntakeError::TooLarge); }
        if self.bytes.reserved_byte_slots() == 0 { return Err(super::PackageIntakeError::WrongStage); }
        Ok(self.bytes.retained_bytes_mut().push_reserved_effect(byte, effect))
    }
    /// 📐️ Quotes transfer of the fixed page header; its retained allocations stay with the receiver.
    pub fn handoff_demand(&self) -> Option<RetirementDemand> {
        (!self.moved).then_some(RetirementDemand { copy_bytes: 2 * std::mem::size_of::<PagedBytes<{1 << 30}>>() + std::mem::size_of::<Option<PagedBytes<{1 << 30}>>>(), depth: 1, ..Default::default() })
    }
    /// 📐️ Quotes one bounded same-leaf span within the admitted member extent.
    pub fn next_span_demand(&self, maximum: usize) -> Result<Option<(usize, RetirementDemand, u64)>, ValueError> {
        if self.moved { return Err(ValueError::invariant("member pages were already handed off")); }
        let remaining = self.expected - self.bytes.len();
        let (count, demand, work) = self.bytes.retained_bytes().reserved_byte_span_quote(maximum.min(remaining)).map_err(ValueError::from)?;
        Ok((count != 0).then_some((count, demand, work)))
    }
    /// 🫗️ Copies one funded span into the reserved original leaf without flattening the member.
    pub fn append_span(&mut self, source: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedWorkOutcome<Option<(usize, RetainedCloneProgress)>>, super::PackageIntakeError> {
        if self.moved { return Err(super::PackageIntakeError::WrongStage); }
        let remaining = self.expected - self.bytes.len();
        if remaining == 0 && !source.is_empty() { return Err(super::PackageIntakeError::TooLarge); }
        if remaining != 0 && self.bytes.reserved_byte_slots() == 0 { return Err(super::PackageIntakeError::WrongStage); }
        Ok(self.bytes.retained_bytes_mut().append_reserved_byte_span_effect(&source[..source.len().min(remaining)], effect))
    }
    /// 🫴️ Hands the original pages to a vacant receiver for controlled publication or retirement.
    pub fn handoff(&mut self, output: &mut Option<PagedBytes<{1 << 30}>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let Some(demand) = self.handoff_demand() else { return Err(ValueError::invariant("member pages were already handed off")); };
        if output.is_some() { return Err(ValueError::invariant("member page receiver is occupied")); }
        if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("member page handoff exceeded Work")); }
        *output = Some(std::mem::take(&mut self.bytes)); self.moved = true;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}
