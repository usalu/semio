//! 🧵️ Candidate handoff between a stable clipboard tape preview and field classifier.
use super::clipboard_field_candidate::{FieldClassifier, FieldKind};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

/// 📼️ One stable preview; its source keeps the event available until commit.
pub enum Preview<'a> { Row, Field { row: usize, column: usize, offset: usize, bytes: usize }, Bytes { offset: usize, data: &'a [u8] }, Complete }
/// 🧾️ One classified field, still owned by the driver until its paid handoff.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClassifiedField { pub row: usize, pub column: usize, pub kind: FieldKind }
/// ⏳️ The tape commits a descriptor or exactly the reported bytes before the next preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverStep { Pending, Commit(usize), FieldReady, Complete }

/// 🔐️ Retains the active field and any uncommitted tape cursor advance.
pub struct FieldDriver { source: u64, german: bool, active: Option<FieldClassifier>, row: usize, column: usize, next: usize, end: usize, pending: Option<usize>, output: Option<ClassifiedField> }
impl FieldDriver {
 /// 🌱️ The caller funds this header before placing it in the reserved job.
 pub fn new(source: u64, german: bool) -> Self { Self { source, german, active: None, row: 0, column: 0, next: 0, end: 0, pending: None, output: None } }
 fn header() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() } }
 fn admits(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { let g = effect.grant(); Ok(g.maximum_items > 0 && g.maximum_copy_bytes >= demand.copy_bytes && g.maximum_capacity_bytes >= demand.capacity_bytes && g.maximum_release_bytes >= demand.release_bytes && g.maximum_depth >= demand.depth && effect.remaining_work_units()? >= work) }
 fn pay(effect: &mut RetainedAllocationEffect<'_>) -> Result<(), ValueError> { if effect.performed(1)? { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard driver exceeded its work grant")) } }
 fn progress(d: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() } }
 /// 🪙️ Consumes only a stable preview and retains the exact advance until its paid commit.
 pub fn offer(&mut self, preview: Preview<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(DriverStep, RetainedCloneProgress), ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   if let Some(count) = self.pending { return Ok((DriverStep::Commit(count), Default::default())); }
   if self.output.is_some() { return Ok((DriverStep::FieldReady, Default::default())); }
   if self.active.is_some() && self.next == self.end {
    let field = self.active.as_mut().unwrap(); let mut demand = FieldClassifier::demand(); demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<ClassifiedField>>()).ok_or_else(|| ValueError::invariant("clipboard driver quote overflow"))?;
    if !Self::admits(effect, demand, field.finish_work_demand())? { return Ok((DriverStep::Pending, Default::default())); }
    let turn = field.finish(self.source, self.next, effect);
    let Some((kind, mut progress)) = turn.result? else { return Ok((DriverStep::Pending, Default::default())); };
    self.output = Some(ClassifiedField { row: self.row, column: self.column, kind }); progress.copied_bytes += size_of::<Option<ClassifiedField>>();
    return Ok((DriverStep::FieldReady, progress));
   }
   match preview {
    Preview::Row => { if self.active.is_some() { return Err(ValueError::invariant("clipboard row crossed an active field")); } let d = Self::header(); if !Self::admits(effect, d, 1)? { return Ok((DriverStep::Pending, Default::default())); } Self::pay(effect)?; self.pending = Some(0); Ok((DriverStep::Commit(0), Self::progress(d))) },
    Preview::Field { row, column, offset, bytes } => {
     if self.active.is_some() { return Err(ValueError::invariant("clipboard field crossed an active field")); }
     let end = offset.checked_add(bytes).ok_or_else(|| ValueError::invariant("clipboard field extent overflow"))?; let d = Self::header();
     if !Self::admits(effect, d, 1)? { return Ok((DriverStep::Pending, Default::default())); }
     Self::pay(effect)?; self.active = Some(FieldClassifier::new(self.source, offset, self.german)); self.row = row; self.column = column; self.next = offset; self.end = end; self.pending = Some(0);
     Ok((DriverStep::Commit(0), Self::progress(d)))
    },
    Preview::Bytes { offset, data } => {
     if offset != self.next || data.is_empty() || data.len() > self.end.saturating_sub(self.next) { return Err(ValueError::invariant("clipboard byte preview changed")); }
     let field = self.active.as_mut().ok_or_else(|| ValueError::invariant("clipboard bytes require a field"))?;
     let mut demand = FieldClassifier::demand(); demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<usize>>() + size_of::<usize>()).ok_or_else(|| ValueError::invariant("clipboard driver quote overflow"))?;
     if !Self::admits(effect, demand, 1)? { return Ok((DriverStep::Pending, Default::default())); }
     let turn = field.step(self.source, offset, data, effect); let (count, mut progress) = turn.result?;
     if count == 0 { return Ok((DriverStep::Pending, progress)); }
     self.next += count; self.pending = Some(count); progress.copied_bytes += size_of::<Option<usize>>() + size_of::<usize>();
     Ok((DriverStep::Commit(count), progress))
    },
    Preview::Complete => if self.active.is_none() { Ok((DriverStep::Complete, Default::default())) } else { Err(ValueError::invariant("clipboard tape ended inside a field")) },
   }
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard driver work receipt") }
 }
 /// 🤝️ Commits the held source advance and its acknowledgement in one jointly funded turn.
 pub fn commit(&mut self, source_demand: RetirementDemand, source_work: u64, effect: &mut RetainedAllocationEffect<'_>, commit: impl FnOnce(usize, &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(bool, RetainedCloneProgress), ValueError>) -> RetainedWorkOutcome<(bool, RetainedCloneProgress), ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   let count = self.pending.ok_or_else(|| ValueError::invariant("clipboard commit has no preview"))?;
   let mut demand = source_demand; demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<usize>>()).ok_or_else(|| ValueError::invariant("clipboard commit quote overflow"))?; demand.depth = demand.depth.max(1);
   let work = source_work.checked_add(1).ok_or_else(|| ValueError::invariant("clipboard commit work overflow"))?;
   if !Self::admits(effect, demand, work)? { return Ok((false, Default::default())); }
   let turn = commit(count, effect); let (done, mut progress) = turn.result?;
   if done { Self::pay(effect)?; self.pending = None; progress.copied_items = progress.copied_items.max(1); progress.copied_bytes += size_of::<Option<usize>>(); }
   Ok((done, progress))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard commit work receipt") }
 }
 /// 📤️ Transfers a completed field only when its output and classifier headers are funded.
 pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(ClassifiedField, RetainedCloneProgress)>, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   if self.pending.is_some() || self.output.is_none() { return Err(ValueError::invariant("clipboard field output is not ready")); }
   let d = Self::header(); if !Self::admits(effect, d, 1)? { return Ok(None); } Self::pay(effect)?;
   self.active = None; Ok(self.output.take().map(|field| (field, Self::progress(d))))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard output work receipt") }
 }
}
