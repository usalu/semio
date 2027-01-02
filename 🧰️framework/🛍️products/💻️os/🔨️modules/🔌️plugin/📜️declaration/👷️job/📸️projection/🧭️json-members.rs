//! 🧭️ Bounded selection of top-level JSON members from one retained value.
use semio_framework_value::{DslValue, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{OriginalEffectReplyComplete, OriginalProjectionReply, OriginalSourceProjection};
use std::{mem::size_of, ptr::NonNull};

const MAX_MEMBERS: usize = 8;
const MAX_NAME: usize = 32;
const SCAN_WORK: u64 = 1 + (MAX_MEMBERS * (MAX_NAME + 1)) as u64;

/// 🗂️ Owns one parsed object and indexes named members without copying their values.
#[derive(semio_framework_value::RetireOwned)]
pub struct JsonMemberProjection {
    root: DslValue,
    names: [[u8; MAX_NAME]; MAX_MEMBERS],
    lengths: [u8; MAX_MEMBERS],
    found: [Option<usize>; MAX_MEMBERS],
    count: usize,
    next: usize,
    selected: Option<usize>,
    complete: bool,
}
impl JsonMemberProjection {
    /// 📏️ Quotes the inline owner move and bounded name table initialization.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() } }
    /// ⏱️ Quotes the complete bounded initialization work.
    pub fn birth_work() -> u64 { (MAX_MEMBERS * MAX_MEMBERS * (MAX_NAME + 1) + 1) as u64 }
    /// 🎟️ Moves the original only after validating names and funding the entire fixed-size owner.
    pub fn admit(root: &mut Option<DslValue>, names: &[&str], selected: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if root.is_none() || names.is_empty() || names.len() > MAX_MEMBERS || selected >= names.len() { return Err(ValueError::invariant("invalid JSON member projection")); }
            let demand = Self::birth_demand(); let work = Self::birth_work();
            if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? || effect.remaining_work_units()? < work { return Ok(None); }
            if !effect.performed(work)? { return Err(ValueError::invariant("JSON projection birth exceeded its work")); }
            if names.iter().any(|name| name.is_empty() || name.len() > MAX_NAME) { return Err(ValueError::invariant("invalid JSON projection name")); }
            for i in 0..names.len() { if names[..i].contains(&names[i]) { return Err(ValueError::invariant("duplicate JSON projection name")); } }
            let mut keys = [[0; MAX_NAME]; MAX_MEMBERS]; let mut lengths = [0; MAX_MEMBERS];
            for (i, name) in names.iter().enumerate() { keys[i][..name.len()].copy_from_slice(name.as_bytes()); lengths[i] = name.len() as u8; }
            let owner = Self { root: root.take().expect("checked root"), names: keys, lengths, found: [None; MAX_MEMBERS], count: names.len(), next: 0, selected: Some(selected), complete: false };
            Ok(Some((owner, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 } }
    }
    /// 📏️ Quotes the mutable metadata for one field scan.
    pub fn scan_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<usize>() + size_of::<Option<usize>>() + size_of::<bool>(), depth: 1, ..Default::default() } }
    /// ⏱️ Quotes one bounded field scan, including all name comparisons.
    pub fn scan_work() -> u64 { SCAN_WORK }
    /// ➡️ Scans at most one member after its metadata and work are funded.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if self.complete { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let DslValue::Object(fields) = &self.root else { return Err(ValueError::invariant("JSON projection root is not an object")); };
            let demand = Self::scan_demand();
            if effect.grant().maximum_items == 0 || effect.remaining_work_units()? < SCAN_WORK || !effect.funds(demand, SCAN_WORK)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(SCAN_WORK)? { return Err(ValueError::invariant("JSON projection scan exceeded its work")); }
            let mut copied = size_of::<bool>();
            if let Some((name, _)) = fields.get(self.next) {
                for i in 0..self.count { if name.as_bytes() == &self.names[i][..usize::from(self.lengths[i])] { if self.found[i].is_some() { return Err(ValueError::invariant("duplicate selected JSON member")); } self.found[i] = Some(self.next); copied += size_of::<Option<usize>>(); } }
                self.next += 1; copied += size_of::<usize>();
            }
            self.complete = self.next == fields.len();
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() };
            Ok(if self.complete { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 } }
    }
    /// 🔎️ Borrows a named member only once the complete object has been scanned.
    pub fn member(&self, slot: usize) -> Option<&DslValue> {
        if !self.complete || slot >= self.count { return None; }
        let DslValue::Object(fields) = &self.root else { return None; };
        fields.get(self.found[slot]?).map(|(_, value)| value)
    }
}
impl OriginalSourceProjection<DslValue> for JsonMemberProjection {
    fn projection_work_demand(&self) -> Result<u64, ValueError> { Ok(1) }
    fn project_source<'reply, 'source>(&'source self, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalProjectionReply<'reply, 'source, DslValue>) -> Result<OriginalEffectReplyComplete<'reply, NonNull<DslValue>, ValueError>, ValueError> {
        if !effect.performed(1)? { return Ok(reply.complete(Err(ValueError::invariant("JSON member projection work is unfunded")))); }
        Ok(reply.complete(self.selected.and_then(|slot| self.member(slot)).ok_or_else(|| ValueError::invariant("JSON member projection is not selected"))))
    }
    fn recover_source_projection<'reply, 'source>(&'source self, _: &mut RetainedAllocationEffect<'_>, reply: OriginalProjectionReply<'reply, 'source, DslValue>) -> Result<OriginalEffectReplyComplete<'reply, NonNull<DslValue>, ValueError>, ValueError> { Ok(reply.pending()) }
}
