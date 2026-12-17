//! 🧳️ Original-source admission of a real worksheet candidate slot for a native paste batch.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::{candidate_slot::{WorksheetCandidateAllocation, WorksheetCandidateSlot}, authored_insertion::BoundWorksheetEdit, indexed_insertion::WorksheetIndexedEdit};
use semio_framework_value_edit::IndexedEditKind;
use semio_s_artifact_stdio_xml::schema::diff::retained_children_clone::RetainedXmlChildrenClone;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);
/// 🛤️ Identifies only the four forward aggregate commands, without reading their variable payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchKind { Clear, Numeric, Insert, Replace }
/// 📏️ Reads the original command's real member count without cloning its values or revision.
pub fn batch_shape(mutation: &XlsxMutation) -> Option<(BatchKind, usize)> {
 let (kind, count) = match mutation {
  XlsxMutation::ClearCells(m) if m.restore.is_none() => (BatchKind::Clear, m.cells.len()),
  XlsxMutation::SetNumericCells(m) => (BatchKind::Numeric, m.cells.len()),
  XlsxMutation::InsertCells(m) if m.restore.is_none() => (BatchKind::Insert, m.cells.len()),
  XlsxMutation::ReplaceCells(m) if m.restore.is_none() => (BatchKind::Replace, m.cells.len()),
  _ => return None,
 };
 (1..=4096).contains(&count).then_some((kind, count))
}

/// 🔐️ Keeps the real source identities and the native vacant child allocation through cancellation.
pub struct BatchCandidate { snapshot: Identity, mutation: Identity, issuer: OriginalSourceTurnIssuerIdentity, shape: (BatchKind, usize), slot: WorksheetCandidateSlot, allocation: Option<WorksheetCandidateAllocation>, edit_owner: Option<usize>, closing: bool, closed: bool }
impl Drop for BatchCandidate { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "clipboard native candidate requires paid slot handback"); } }
impl BatchCandidate {
 /// 📏️ Quotes the fixed source binding and native empty slot owner.
 pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
 /// 📥️ Binds the exact immutable mutation and worksheet snapshot under the original Store issuer.
 pub fn receive(snapshot: RetainedCloneRef<'_, XlsxSnapshot>, mutation: RetainedCloneRef<'_, XlsxMutation>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let before = effect.performed_work(); let result = (|| {
   if output.is_some() { return Err(ValueError::invariant("clipboard candidate recipient is occupied")); }
   let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("clipboard candidate needs its original Store turn"))?.issuer();
   let d = Self::birth_demand(); if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 2 { return Ok(None); }
   if !effect.performed(2)? { return Err(ValueError::invariant("clipboard candidate birth exceeded Work")); }
   let shape = batch_shape(mutation.get()).ok_or_else(|| ValueError::invariant("clipboard candidate requires one forward native batch"))?;
   *output = Some(Self { snapshot: snapshot.reference_identity(), mutation: mutation.reference_identity(), issuer, shape, slot: WorksheetCandidateSlot::new(), allocation: None, edit_owner: None, closing: false, closed: false });
   Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() }))
  })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 fn validate(&self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, mutation: RetainedCloneRef<'_, XlsxMutation>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
  if self.closed || self.snapshot != snapshot.reference_identity() || self.mutation != mutation.reference_identity() || effect.work_source_turn().map(|t| t.issuer()) != Some(self.issuer) || batch_shape(mutation.get()) != Some(self.shape) { return Err(ValueError::invariant("clipboard candidate original source changed")); } Ok(())
 }
 /// 📏️ Quotes one authentic native storage allocation, seed or handoff.
 pub fn advance_demand(&self) -> Result<(RetirementDemand, u64), ValueError> { if self.closing || self.allocation.is_some() || self.edit_owner.is_some() { return Err(ValueError::invariant("clipboard candidate is not admitting a slot")); } Ok((self.slot.birth_demand(), self.slot.birth_work_demand().checked_add(2).ok_or_else(|| ValueError::invariant("clipboard candidate work overflow"))?)) }
 /// 🪙️ Advances the original worksheet candidate slot, without claiming a completed diff.
 pub fn advance(&mut self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, mutation: RetainedCloneRef<'_, XlsxMutation>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
  let before = effect.performed_work(); let result = (|| {
   let (d, work) = self.advance_demand()?;
   if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
   if !effect.performed(2)? { return Err(ValueError::invariant("clipboard candidate validation exceeded Work")); }
   self.validate(snapshot, mutation, effect)?; self.slot.advance(&mut self.allocation, effect).result
  })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 /// 📏️ Quotes the real indexed-edit admission and this gate's retained edit identity.
 pub fn indexed_demand() -> RetirementDemand { let mut d = WorksheetIndexedEdit::birth_demand(); d.copy_bytes += size_of::<Option<usize>>(); d }
 /// ⛽️ Two native items plus the gate's paid identity transition.
 pub fn indexed_items() -> usize { WorksheetIndexedEdit::birth_item_demand() + 1 }
 pub fn indexed_work() -> u64 { WorksheetIndexedEdit::birth_work() + 3 }
 /// 🪡️ Transfers the original vacant slot into a real indexed XML edit, without claiming semantic mutation admission.
 pub fn admit_physical_edit(&mut self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, mutation: RetainedCloneRef<'_, XlsxMutation>, bound: &BoundWorksheetEdit<'_, '_>, capture: &mut RetainedXmlChildrenClone, output: &mut Option<WorksheetIndexedEdit>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let before = effect.performed_work(); let result = (|| {
   let d = Self::indexed_demand(); let work = Self::indexed_work(); let g = effect.grant();
   if g.maximum_items < Self::indexed_items() || !retained_clone_grant_admits(g, d) || effect.remaining_work_units()? < work { return Ok(None); }
   if !effect.performed(2)? { return Err(ValueError::invariant("clipboard indexed admission validation exceeded Work")); }
   self.validate(snapshot, mutation, effect)?;
   if self.closing || self.edit_owner.is_some() || self.allocation.is_none() || output.is_some() || bound.parent.source_identity() != snapshot.source_identity() { return Err(ValueError::invariant("clipboard indexed admission source or recipient changed")); }
   let context = bound.capture_context(effect)?; drop(context);
   let meta = size_of::<Option<usize>>(); let nested = semio_framework_value::RetainedCloneGrant { maximum_items: g.maximum_items - 1, maximum_copy_bytes: g.maximum_copy_bytes - meta, ..g };
   let mut child = effect.reborrow(nested, WorksheetIndexedEdit::birth_work())?;
   let turn = match bound.kind {
    IndexedEditKind::Added => WorksheetIndexedEdit::receive(bound.parent, bound.node, capture, &mut self.allocation, bound.index, output, &mut child),
    IndexedEditKind::Removed => WorksheetIndexedEdit::receive_removal(bound.parent, bound.node, capture, &mut self.allocation, bound.index, output, &mut child),
    IndexedEditKind::Modified => WorksheetIndexedEdit::receive_replacement(bound.parent, bound.node, capture, &mut self.allocation, bound.index, output, &mut child),
   };
   let Some(mut progress) = turn.result? else { return Ok(None); }; drop(child);
   if !effect.performed(1)? { return Err(ValueError::invariant("clipboard indexed identity exceeded Work")); }
   let edit = output.as_ref().ok_or_else(|| ValueError::invariant("clipboard indexed output was not retained"))?; self.edit_owner = Some(std::ptr::from_ref(edit) as usize);
   progress.copied_items += 1; progress.copied_bytes += meta; Ok(Some(progress))
  })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 /// 🔐️ The exact lent edit must be fully retired and remain at its issued address.
 pub fn edit_returned(&self, edit: Option<&WorksheetIndexedEdit>) -> bool { match self.edit_owner { None => true, Some(identity) => edit.is_some_and(|edit| std::ptr::from_ref(edit) as usize == identity && edit.terminal_is_empty()) } }
 /// 👁️ A slot is not an admitted mutation or a successfully previewed worksheet diff.
 pub fn slot_ready(&self) -> bool { self.allocation.is_some() && !self.closing }
 /// 📏️ Quotes changing only the cancellation phase.
 pub fn begin_close_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() } }
 /// 🛑️ Enters closure while both original source leases remain with the caller.
 pub fn begin_close(&mut self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, mutation: RetainedCloneRef<'_, XlsxMutation>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let before = effect.performed_work(); let result = (|| {
   if self.closing { return Err(ValueError::invariant("clipboard candidate close already started")); }
   let d = Self::begin_close_demand(); if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 3 { return Ok(None); }
   if !effect.performed(3)? { return Err(ValueError::invariant("clipboard candidate close exceeded Work")); } self.validate(snapshot, mutation, effect)?; self.closing = true;
   Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() }))
  })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 /// 📏️ Quotes native handback, original slot cleanup or the final empty-header transition.
 pub fn close_demand(&self, edit: Option<&WorksheetIndexedEdit>) -> Result<(RetirementDemand, u64), ValueError> {
  if !self.edit_returned(edit) { return Err(ValueError::invariant("clipboard indexed edit still retains its original candidate")); }
  if !self.closing || self.closed { return Err(ValueError::invariant("clipboard candidate is not closing")); }
  if self.allocation.is_some() { return Ok((WorksheetCandidateAllocation::handback_demand(), 4)); }
  if !self.slot.terminal_is_empty() { return Ok((self.slot.close_demand(), self.slot.close_work_demand().checked_add(2).ok_or_else(|| ValueError::invariant("clipboard candidate close work overflow"))?)); }
  Ok((RetirementDemand { copy_bytes: size_of::<bool>() + size_of::<Option<usize>>(), depth: 1, ..Default::default() }, 3))
 }
 /// ♻️ Returns the original vacant box for caller-owned retirement and settles any incomplete slot.
 pub fn close_step(&mut self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, mutation: RetainedCloneRef<'_, XlsxMutation>, edit: Option<&WorksheetIndexedEdit>, handback: &mut Option<Box<Option<Vec<XmlNode>>>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
  let before = effect.performed_work();
  let result = (|| {
   let (d, work) = self.close_demand(edit)?; if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
   if !effect.performed(2)? { return Err(ValueError::invariant("clipboard candidate close validation exceeded Work")); } self.validate(snapshot, mutation, effect)?;
   if self.allocation.is_some() { let turn = WorksheetCandidateAllocation::handback(&mut self.allocation, handback, effect); return turn.result.map(|p| RetainedCloneStep::Progress(p.unwrap_or_default())); }
   if !self.slot.terminal_is_empty() { return self.slot.close(effect).result.map(|step| RetainedCloneStep::Progress(step.progress())); }
   if !effect.performed(1)? { return Err(ValueError::invariant("clipboard candidate final close exceeded Work")); } self.edit_owner = None; self.closed = true;
   Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() }))
  })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 /// 🧺️ The caller must separately retire any box returned by close_step.
 pub fn terminal_is_empty(&self) -> bool { self.closed && self.allocation.is_none() && self.slot.terminal_is_empty() }
}

#[cfg(test)]
#[path = "clipboard-native-candidate-law.rs"]
mod tests;
