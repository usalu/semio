//! 📦️ Funded preview of bounded mutation-batch ordinal windows.
use super::routes::{Route, RouteIndex};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

/// 🪟️ One bounded interval of an original, sealed planning lane.
#[derive(semio_framework_value::RetireOwned)]
pub struct BatchCursor { source: u64, owner: usize, route: Route, lane_length: usize, next: usize, end: usize }
/// 👁️ A paid ordinal preview holds the cursor still until its destination accepts it.
pub struct BatchPreview<'a> { cursor: &'a mut BatchCursor, ordinal: usize, progress: RetainedCloneProgress }
/// ⏳️ A denied page read retains the exact original frontier.
pub enum BatchStep<'a> { Pending, Preview(BatchPreview<'a>), Complete }

impl BatchPreview<'_> {
 pub fn ordinal(&self) -> usize { self.ordinal }
 pub fn progress(&self) -> RetainedCloneProgress { self.progress }
 /// ✅️ The caller accepts only after its typed mutation builder has admitted this ordinal.
 pub fn accept(self) { self.cursor.next += 1; }
}

impl BatchCursor {
 /// 📏️ Quotes the fixed original cursor and caller's result header.
 pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
 /// 📥️ Binds a bounded window without copying any typed entry.
 pub fn begin(source: u64, index: &RouteIndex, route: Route, start: usize, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   if !matches!(route, Route::Clear | Route::Numeric | Route::Replace | Route::Insert) || maximum == 0 || maximum > 16384 { return Err(ValueError::invariant("clipboard batch kind or bound is invalid")); }
   let lane = index.batch_lane(source, route)?; if start >= lane.len() { return Err(ValueError::invariant("clipboard batch start is outside its lane")); }
   let end = start.saturating_add(maximum).min(lane.len()); let d = Self::birth_demand(); let g = effect.grant();
   if g.maximum_items == 0 || g.maximum_copy_bytes < d.copy_bytes || g.maximum_depth < d.depth || effect.remaining_work_units()? < 1 { return Ok(None); }
   if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard batch birth exceeded its Work grant")); }
   Ok(Some((Self { source, owner: index as *const RouteIndex as usize, route, lane_length: lane.len(), next: start, end }, RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard batch birth receipt") }
 }
 fn validate<'a>(&self, source: u64, index: &'a RouteIndex) -> Result<&'a semio_framework_value::PagedList<usize, 16384>, ValueError> {
  if source != self.source || self.owner != index as *const RouteIndex as usize { return Err(ValueError::invariant("clipboard batch source changed")); }
  let lane = index.batch_lane(source, self.route)?; if lane.len() != self.lane_length { return Err(ValueError::invariant("clipboard batch lane changed")); } Ok(lane)
 }
 /// 📏️ Quotes the original lane lookup and its later acknowledged cursor increment.
 pub fn demand(&self, source: u64, index: &RouteIndex) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
  let lane = self.validate(source, index)?; if self.next == self.end { return Ok(None); }
  let work = lane.get_source_work_demand(self.next)?.checked_add(1).ok_or_else(|| ValueError::invariant("clipboard batch work overflow"))?;
  Ok(Some((RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<BatchPreview<'_>>(), depth: lane.next_get_depth_demand(self.next)?, ..Default::default() }, work)))
 }
 /// 🪙️ Publishes one guarded ordinal; dropping the preview retries the same source position.
 pub fn preview<'a>(&'a mut self, source: u64, index: &RouteIndex, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<BatchStep<'a>, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   let Some((demand, work)) = self.demand(source, index)? else { return Ok(BatchStep::Complete); };
   let g = effect.grant(); if g.maximum_items == 0 || g.maximum_copy_bytes < demand.copy_bytes || g.maximum_depth < demand.depth || effect.remaining_work_units()? < work { return Ok(BatchStep::Pending); }
   let lane = self.validate(source, index)?; let read = lane.get_source_step(self.next, work - 1);
   let read_work = u64::try_from(read.work).map_err(|_| ValueError::invariant("clipboard batch source work does not fit its grant"))?;
   if read_work > work - 1 { return Err(ValueError::invariant("clipboard batch source exceeded its Work quote")); }
   if !effect.performed(read_work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard batch source exceeded its Work grant")); }
   let Some(&ordinal) = read.result? else { return Ok(BatchStep::Pending); };
   if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard batch acknowledgement exceeded its Work grant")); }
   let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
   Ok(BatchStep::Preview(BatchPreview { cursor: self, ordinal, progress }))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard batch preview receipt") }
 }
 /// 🔭️ The next lane index after this window, for the next command's revision.
 pub fn next_lane_position(&self) -> Option<usize> { (self.next == self.end).then_some(self.end) }
}
