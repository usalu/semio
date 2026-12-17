//! 🧵️ Candidate funded handoff from a stable tape preview to the field classifier.
use super::clipboard_field_candidate::{FieldClassifier, FieldKind};
use super::funded_rows::{ClipboardTapeEvent, ClipboardTapePreview};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

/// 🧾️ A classified field retained until its paid output handoff.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct ClassifiedField { pub row: usize, pub column: usize, pub kind: FieldKind }
/// ⏳️ A refused preview can be retried without advancing the source or driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverStep { Pending, Advanced, FieldReady }

/// 🔐️ Owns one field classifier and its completed output beside the tape owner.
#[derive(semio_framework_value::RetireOwned)]
pub struct FieldDriver { source: u64, german: bool, active: Option<FieldClassifier>, row: usize, column: usize, next: usize, end: usize, output: Option<ClassifiedField> }
impl FieldDriver {
 /// 🌱️ The caller places this fixed header under its construction grant.
 pub fn new(source: u64, german: bool) -> Self { Self { source, german, active: None, row: 0, column: 0, next: 0, end: 0, output: None } }
 /// 🎟️ The destination requires two items beside the source quote.
 pub const PREVIEW_ITEMS: usize = 2;
 /// ⏱️ Quotes fixed-buffer initialization or one byte and its driver update.
 pub fn preview_work_demand(&self) -> u64 { if self.active.is_some() { FieldClassifier::STEP_WORK + 1 } else { FieldClassifier::BIRTH_WORK + 1 } }
 fn metadata_bytes() -> usize { size_of::<(usize, usize, usize, usize)>() }
 /// 📏️ Quotes the next destination: a full field header only at field birth.
 pub fn preview_demand(&self) -> RetirementDemand { let copy_bytes = if self.active.is_some() { FieldClassifier::demand().copy_bytes + size_of::<usize>() } else { size_of::<Option<FieldClassifier>>() + size_of::<FieldClassifier>() + Self::metadata_bytes() }; RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
 /// 📏️ Quotes numeric finalization and the output descriptor without moving the parser.
 pub fn finish_demand(&self) -> Result<RetirementDemand, ValueError> { let field = self.active.as_ref().ok_or_else(|| ValueError::invariant("clipboard field is absent"))?; let mut demand = field.finish_demand(); demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<ClassifiedField>>()).ok_or_else(|| ValueError::invariant("clipboard finish quote overflow"))?; Ok(demand) }
 fn take_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<FieldClassifier>>() + size_of::<Option<ClassifiedField>>(), depth: 1, ..Default::default() } }
 fn admits(effect: &RetainedAllocationEffect<'_>, source: RetainedCloneProgress, dest: RetirementDemand, items: usize, work: u64) -> Result<bool, ValueError> {
  let g = effect.grant(); let copy = source.copied_bytes.checked_add(dest.copy_bytes).ok_or_else(|| ValueError::invariant("clipboard driver quote overflow"))?;
  Ok(g.maximum_items >= source.copied_items.saturating_add(items) && g.maximum_copy_bytes >= copy && g.maximum_depth >= dest.depth && effect.remaining_work_units()? >= work)
 }
 fn pay(effect: &mut RetainedAllocationEffect<'_>) -> Result<(), ValueError> { if effect.performed(1)? { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard driver exceeded its work grant")) } }
 fn combined(mut source: RetainedCloneProgress, dest: RetainedCloneProgress) -> Result<RetainedCloneProgress, ValueError> {
  source.copied_items = source.copied_items.checked_add(dest.copied_items).ok_or_else(|| ValueError::invariant("clipboard driver item receipt overflow"))?;
  source.copied_bytes = source.copied_bytes.checked_add(dest.copied_bytes).ok_or_else(|| ValueError::invariant("clipboard driver copy receipt overflow"))?;
  Ok(source)
 }
 /// 🪙️ Accepts only after the classifier and the source acknowledgement are both funded.
 pub fn preview(&mut self, preview: ClipboardTapePreview<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(DriverStep, RetainedCloneProgress), ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   let source = preview.progress(); let demand = self.preview_demand(); let work = self.preview_work_demand();
   if self.output.is_some() || self.active.is_some() && self.next == self.end { return Ok((DriverStep::FieldReady, source)); }
   if !Self::admits(effect, source, demand, Self::PREVIEW_ITEMS, work)? { return Ok((DriverStep::Pending, source)); }
   let grant = effect.grant();
   let remainder = RetainedCloneGrant { maximum_items: grant.maximum_items - source.copied_items, maximum_copy_bytes: grant.maximum_copy_bytes - source.copied_bytes, maximum_capacity_bytes: grant.maximum_capacity_bytes.saturating_sub(source.retained_capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(source.released_bytes), maximum_depth: grant.maximum_depth };
   let mut destination = effect.reborrow(remainder, work)?;
   let (count, dest) = match preview.event() {
    ClipboardTapeEvent::Row { .. } => {
     if self.active.is_some() { return Err(ValueError::invariant("clipboard row crossed an active field")); }
     Self::pay(&mut destination)?; (0, RetainedCloneProgress { copied_items: 1, copied_bytes: Self::metadata_bytes(), ..Default::default() })
    },
    ClipboardTapeEvent::Field { row, column, offset, bytes } => {
     if self.active.is_some() { return Err(ValueError::invariant("clipboard field crossed an active field")); }
     let end = offset.checked_add(*bytes).ok_or_else(|| ValueError::invariant("clipboard field extent overflow"))?;
     if !destination.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard field birth exceeded its work grant")); }
     self.active = Some(FieldClassifier::new(self.source, *offset, self.german)); self.row = *row; self.column = *column; self.next = *offset; self.end = end;
     (0, RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<FieldClassifier>>() + size_of::<FieldClassifier>() + Self::metadata_bytes(), ..Default::default() })
    },
    ClipboardTapeEvent::Bytes { offset, data } => {
     if *offset != self.next || data.is_empty() || data.len() > self.end.saturating_sub(self.next) { return Err(ValueError::invariant("clipboard byte preview changed")); }
     let field = self.active.as_mut().ok_or_else(|| ValueError::invariant("clipboard bytes require a field"))?;
     let turn = field.step(self.source, *offset, data, &mut destination); let (count, mut progress) = turn.result?;
     if count == 0 { return Ok((DriverStep::Pending, source)); }
     Self::pay(&mut destination)?; self.next += count; progress.copied_items += 1; progress.copied_bytes += size_of::<usize>(); (count, progress)
    },
   };
   drop(destination);
   preview.accept(count)?; Ok((DriverStep::Advanced, Self::combined(source, dest)?))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard driver work receipt") }
 }
 /// 🧭️ A field must finish before the next tape preview is requested.
 pub fn field_due(&self) -> bool { self.active.is_some() && self.next == self.end && self.output.is_none() }
 /// ⏱️ The caller reserves this work before opening the numeric result turn.
 pub fn finish_work_demand(&self) -> Result<u64, ValueError> { self.active.as_ref().map(|field| field.finish_work_demand() + 1).ok_or_else(|| ValueError::invariant("clipboard field is absent")) }
 /// 🏁️ Finishes the current field without advancing the tape to its next preview.
 pub fn finish(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(DriverStep, RetainedCloneProgress), ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   if self.output.is_some() { return Ok((DriverStep::FieldReady, Default::default())); }
   if self.active.is_none() || self.next != self.end { return Err(ValueError::invariant("clipboard field is not complete")); }
   let demand = self.finish_demand()?; let work = self.finish_work_demand()?;
   if !Self::admits(effect, Default::default(), demand, 2, work)? { return Ok((DriverStep::Pending, Default::default())); }
   let field = self.active.as_mut().unwrap(); let quote = field.finish_demand(); let child_work = field.finish_work_demand();
   let child_grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: quote.copy_bytes, maximum_capacity_bytes: quote.capacity_bytes, maximum_release_bytes: quote.release_bytes, maximum_depth: quote.depth };
   let mut child = effect.reborrow(child_grant, child_work)?;
   let turn = field.finish(self.source, self.next, &mut child); let Some((kind, mut progress)) = turn.result? else { return Ok((DriverStep::Pending, Default::default())); };
   drop(child); Self::pay(effect)?; self.output = Some(ClassifiedField { row: self.row, column: self.column, kind }); progress.copied_items += 1; progress.copied_bytes += size_of::<Option<ClassifiedField>>();
   Ok((DriverStep::FieldReady, progress))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard finish work receipt") }
 }
 /// 📤️ Transfers a complete field after funding both destination and classifier headers.
 pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(ClassifiedField, RetainedCloneProgress)>, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   if self.output.is_none() { return Err(ValueError::invariant("clipboard field output is not ready")); }
   let d = Self::take_demand(); if !Self::admits(effect, Default::default(), d, 1, 1)? { return Ok(None); } Self::pay(effect)?; self.active = None;
   Ok(self.output.take().map(|field| (field, RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard output work receipt") }
 }
}
