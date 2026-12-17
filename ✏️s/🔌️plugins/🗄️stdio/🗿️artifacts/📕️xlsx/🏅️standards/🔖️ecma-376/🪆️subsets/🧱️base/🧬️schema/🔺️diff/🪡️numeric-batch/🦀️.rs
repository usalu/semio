//! 🔢️ Funded text swaps for a private worksheet candidate.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml_snapshot_document::snapshot::XmlNode;
use semio_s_artifact_stdio_xlsx_base_worksheet_root::WorksheetChildrenStorage;
use std::mem::{ManuallyDrop, size_of};

#[path = "receipt.rs"]
pub mod receipt;
#[path = "displacement.rs"]
mod displacement;
#[path = "lexeme.rs"]
pub mod lexeme;

/// 📍️ An exact physical text-node location under a selected XML part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NumericTextLocation { pub part: usize, pub path: [usize; 5] }

fn node<'a>(mut root: &'a XmlNode, path: &[usize; 5]) -> Option<&'a XmlNode> {
    for &index in path { let XmlNode::Element { children, .. } = root else { return None }; root = children.get(index)?; }
    Some(root)
}

fn text_mut<'a, S: WorksheetChildrenStorage>(post: &'a mut S, location: NumericTextLocation) -> Option<&'a mut String> {
    let mut node = post.worksheet_root_mut(location.part)?;
    for index in location.path { let XmlNode::Element { children, .. } = node else { return None }; node = children.get_mut(index)?; }
    let XmlNode::Text { text } = node else { return None };
    Some(text)
}

fn fixed(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }

/// 🧷️ Owns one staged or displaced text while the enclosing private post is unpublished.
pub struct NumericTextSwap {
    issuer: OriginalSourceTurnIssuerIdentity,
    original: (u64, usize, usize, usize),
    source: (u64, usize, usize, usize),
    post: usize,
    location: NumericTextLocation,
    slot: usize,
    backing: usize,
    len: usize,
    capacity: usize,
    applied: bool,
    held: ManuallyDrop<Option<String>>,
}

impl Drop for NumericTextSwap {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.held.is_none(), "numeric text swap requires paid handback");
        if self.held.is_none() { unsafe { ManuallyDrop::drop(&mut self.held); } }
    }
}

impl NumericTextSwap {
    /// 📏️ Quotes the fixed metadata and transfer of the staged string header.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>() + size_of::<Option<String>>()) }

    /// ⛽️ Quotes the bounded original and private text comparison.
    pub fn receive_work_demand(source: RetainedCloneRef<'_, XmlNode>) -> Result<u64, ValueError> {
        let XmlNode::Text { text } = source.get() else { return Err(ValueError::invariant("numeric original is not text")) };
        if text.len() > 384 { return Err(ValueError::invariant("numeric original text exceeds bound")); }
        Ok(14 + text.len() as u64)
    }

    /// 📥️ Binds a caller-authorized staged string to the original leaf and an equal private leaf.
    pub fn receive<S: WorksheetChildrenStorage>(original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S, location: NumericTextLocation, staged: &mut Option<String>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if staged.is_none() || output.is_some() { return Err(ValueError::invariant("numeric text swap inputs unavailable")); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric text swap requires original Source"))?.issuer();
            let work = Self::receive_work_demand(source)?;
            let demand = Self::receive_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(None); }
            if !effect.performed(work)? { return Ok(None); }
            let Some(expected) = original.get().worksheet_root(location.part).and_then(|root| node(root, &location.path)) else { return Err(ValueError::invariant("numeric original text missing")) };
            if original.source_identity() != source.source_identity() || !std::ptr::eq(expected, source.get()) { return Err(ValueError::invariant("numeric original text changed")); }
            let XmlNode::Text { text: original_text } = expected else { return Err(ValueError::invariant("numeric original is not text")) };
            let post_id = std::ptr::from_ref(&*post) as usize;
            let target = text_mut(post, location).ok_or_else(|| ValueError::invariant("numeric private text missing"))?;
            if target != original_text { return Err(ValueError::invariant("numeric private text differs from original")); }
            *output = Some(Self { issuer, original: original.reference_identity(), source: source.reference_identity(), post: post_id, location, slot: std::ptr::from_ref(&*target) as usize, backing: target.as_ptr() as usize, len: target.len(), capacity: target.capacity(), applied: false, held: ManuallyDrop::new(staged.take()) });
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn check<S: WorksheetChildrenStorage>(&self, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric text swap requires original Source"))?.issuer();
        if issuer != self.issuer || original.reference_identity() != self.original || source.reference_identity() != self.source || std::ptr::from_ref(&*post) as usize != self.post || !original.get().worksheet_root(self.location.part).and_then(|root| node(root, &self.location.path)).is_some_and(|expected| std::ptr::eq(expected, source.get())) { return Err(ValueError::invariant("numeric text source changed")); }
        let text = text_mut(post, self.location).ok_or_else(|| ValueError::invariant("numeric private text missing"))?;
        if std::ptr::from_ref(&*text) as usize != self.slot || text.as_ptr() as usize != self.backing || text.len() != self.len || text.capacity() != self.capacity { return Err(ValueError::invariant("numeric private text changed")); }
        Ok(())
    }

    /// 📏️ Quotes a bounded text-header exchange and journal state update.
    pub fn swap_demand() -> RetirementDemand { fixed(3 * size_of::<String>() + 3 * size_of::<usize>() + size_of::<bool>()) }

    /// ⏭️ Applies or rolls back this entry in an unpublished candidate.
    pub fn set_applied<S: WorksheetChildrenStorage>(&mut self, applied: bool, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = if self.applied == applied { fixed(0) } else { Self::swap_demand() };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 15 { return Ok(None); }
            if !effect.performed(15)? { return Ok(None); }
            self.check(original, source, post, effect)?;
            if self.applied == applied { return Ok(Some(Default::default())); }
            let text = text_mut(post, self.location).expect("checked private numeric text");
            std::mem::swap(text, self.held.as_mut().expect("retained numeric text"));
            self.backing = text.as_ptr() as usize; self.len = text.len(); self.capacity = text.capacity(); self.applied = applied;
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📤️ Returns the staged string only after this entry has been rolled back.
    pub fn handback<S: WorksheetChildrenStorage>(owner: &mut Option<Self>, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>, post: &mut S, held: &mut Option<String>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let Some(current) = owner.as_ref() else { return Ok(None) };
            if current.applied || held.is_some() { return Err(ValueError::invariant("numeric text handback requires rollback")); }
            let demand = Self::receive_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 15 { return Ok(None); }
            if !effect.performed(15)? { return Ok(None); }
            current.check(original, source, post, effect)?;
            let mut current = owner.take().expect("checked numeric text swap");
            *held = current.held.take();
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}

/// 📚️ Owns paid, bounded swap backing until every entry has been rolled back and returned.
pub struct NumericJournal {
    entries: Vec<NumericTextSwap>,
    limit: usize,
    failed: bool,
    issuer: Option<OriginalSourceTurnIssuerIdentity>,
}

impl NumericJournal {
    /// 🌱️ Selects the maximum number of changed physical text nodes.
    pub fn new(limit: usize) -> Result<Self, ValueError> {
        if limit == 0 || limit > 4096 { return Err(ValueError::invariant("numeric journal size is invalid")); }
        Ok(Self { entries: Vec::new(), limit, failed: false, issuer: None })
    }

    /// 📏️ Quotes the journal's one retained allocation.
    pub fn reserve_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.failed || self.entries.capacity() != 0 { return Err(ValueError::invariant("numeric journal cannot reserve")); }
        let capacity_bytes = self.limit.checked_mul(size_of::<NumericTextSwap>()).ok_or_else(|| ValueError::invariant("numeric journal capacity overflow"))?;
        Ok(RetirementDemand { capacity_bytes, ..fixed(size_of::<Vec<NumericTextSwap>>() + size_of::<bool>() + size_of::<Option<OriginalSourceTurnIssuerIdentity>>()) })
    }

    /// 💾️ Admits the actual journal backing from its original allocation effect.
    pub fn reserve(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = self.reserve_demand()?;
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric journal requires original Source"))?.issuer();
            if effect.actual().is_some() { return Err(ValueError::invariant("numeric journal allocation marker occupied")); }
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 { return Ok(None); }
            if !effect.performed(2)? { return Ok(None); }
            self.issuer = Some(issuer);
            *effect.actual() = Some(0);
            let allocated = self.entries.try_reserve_exact(self.limit);
            let actual = self.entries.capacity().checked_mul(size_of::<NumericTextSwap>()).ok_or_else(|| ValueError::invariant("numeric journal capacity overflow"))?;
            *effect.actual() = Some(actual);
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
            if allocated.is_err() || actual < demand.capacity_bytes || actual > effect.grant().maximum_capacity_bytes { self.failed = true; return Err(ValueError::invariant("numeric journal allocation failed").with_retained_progress(receipt)); }
            Ok(Some(receipt))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏️ Quotes a move into the already admitted journal.
    pub fn push_demand() -> RetirementDemand { fixed(size_of::<Option<NumericTextSwap>>() + size_of::<NumericTextSwap>() + size_of::<usize>()) }

    /// 📥️ Moves one original-bound entry into physical path order without reallocating.
    pub fn push(&mut self, entry: &mut Option<NumericTextSwap>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let value = entry.as_ref().ok_or_else(|| ValueError::invariant("numeric journal entry missing"))?;
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric journal requires original Source"))?.issuer();
            if self.failed || self.entries.capacity() < self.limit || self.entries.len() >= self.limit || value.applied || value.issuer != issuer || self.issuer != Some(issuer) { return Err(ValueError::invariant("numeric journal cannot accept entry")); }
            if let Some(last) = self.entries.last() {
                if last.original != value.original || last.post != value.post || (last.location.part, last.location.path) >= (value.location.part, value.location.path) { return Err(ValueError::invariant("numeric journal entry authority or order changed")); }
            }
            let demand = Self::push_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Ok(None); }
            self.entries.push(entry.take().expect("checked numeric journal entry"));
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🔎️ Borrows one retained entry while its enclosing candidate remains private.
    pub fn entry_mut(&mut self, index: usize) -> Option<&mut NumericTextSwap> { self.entries.get_mut(index) }
    /// 📏️ Quotes one reverse-order journal transfer.
    pub fn pop_demand() -> RetirementDemand { Self::push_demand() }

    /// 📤️ Returns the last entry only after it has been rolled back.
    pub fn pop(&mut self, output: &mut Option<NumericTextSwap>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let last = self.entries.last().ok_or_else(|| ValueError::invariant("numeric journal is empty"))?;
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric journal requires original Source"))?.issuer();
            if output.is_some() || last.applied || last.issuer != issuer || self.issuer != Some(issuer) { return Err(ValueError::invariant("numeric journal entry requires rollback")); }
            let demand = Self::pop_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Ok(None); }
            *output = self.entries.pop();
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏️ Quotes release of the now-empty journal allocation.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if !self.entries.is_empty() { return Err(ValueError::invariant("numeric journal still owns entries")); }
        Ok(RetirementDemand { release_bytes: self.entries.capacity().checked_mul(size_of::<NumericTextSwap>()).ok_or_else(|| ValueError::invariant("numeric journal capacity overflow"))?, ..fixed(size_of::<Vec<NumericTextSwap>>() + size_of::<Option<OriginalSourceTurnIssuerIdentity>>()) })
    }

    /// ♻️ Releases empty journal backing under the original allocation effect.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = self.close_demand()?;
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric journal requires original Source"))?.issuer();
            if self.issuer != Some(issuer) { return Err(ValueError::invariant("numeric journal source changed")); }
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Ok(None); }
            drop(std::mem::take(&mut self.entries));
            self.issuer = None;
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📐️ Reports currently retained entry slots.
    pub fn capacity(&self) -> usize { self.entries.capacity() }
}

impl Drop for NumericJournal {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.entries.capacity() == 0, "numeric journal requires paid retirement"); }
}
