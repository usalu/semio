//! 📦️ Paid construction of small native XLSX mutation chunks from original owned cells.
use semio_framework_value::{retirement::RetireOwned, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address::{XlsxWorksheetAddress, XLSX_MAX_COLUMN, XLSX_MAX_ROW}, clear_cells::{ClearCell, ClearCells}, insert_cells::InsertCells, replace_cells::ReplaceCells, set_numeric_cells::{NumericCellLexeme, SetNumericCells}, XlsxMutation};
use std::mem::size_of;

/// 🛤️ One native aggregate mutation category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum ChunkKind { Clear, Numeric, Insert, Replace }
/// 🧭️ A typed mutation member exposes its original worksheet coordinate and allowed route.
pub trait Coordinate { fn coordinate(&self) -> (u32, u32); fn accepts_kind(kind: ChunkKind) -> bool; fn accepts_member(&self, kind: ChunkKind) -> bool; }
impl Coordinate for ClearCell { fn coordinate(&self) -> (u32, u32) { (self.row, self.column) } fn accepts_kind(kind: ChunkKind) -> bool { kind == ChunkKind::Clear } fn accepts_member(&self, _: ChunkKind) -> bool { true } }
impl Coordinate for NumericCellLexeme { fn coordinate(&self) -> (u32, u32) { (self.row, self.column) } fn accepts_kind(kind: ChunkKind) -> bool { kind == ChunkKind::Numeric } fn accepts_member(&self, _: ChunkKind) -> bool { true } }
impl Coordinate for XlsxCell { fn coordinate(&self) -> (u32, u32) { (self.row, self.col) } fn accepts_kind(kind: ChunkKind) -> bool { matches!(kind, ChunkKind::Insert | ChunkKind::Replace) } fn accepts_member(&self, kind: ChunkKind) -> bool { match kind { ChunkKind::Insert => !matches!(&self.value, XlsxCellValue::Empty), ChunkKind::Replace => !matches!(&self.value, XlsxCellValue::Empty | XlsxCellValue::SharedString(_)), _ => false } } }

/// 🧳️ Holds one bounded original command and its unspent Vec capacity until paid handoff or retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct Chunk<T: RetireOwned> { source: u64, kind: ChunkKind, count: usize, worksheet: Option<XlsxWorksheetAddress>, entries: Vec<T>, last: Option<(u32, u32)>, last_ordinal: Option<usize>, reserved: bool, failed: bool, taken: bool }

impl<T: RetireOwned + Coordinate> Chunk<T> {
 /// 📏️ Caps a single contiguous allocation at one 4 KiB page and the native mutation limit.
 pub fn max_entries() -> usize { (4096 / size_of::<T>().max(1)).min(4096) }
 /// 📏️ Quotes the initial fixed cursor and caller's result header.
 pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
 /// 🌱️ Places one fresh fixed owner only after its original construction grant.
 pub fn birth(source: u64, kind: ChunkKind, count: usize, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   if output.is_some() { return Err(ValueError::invariant("clipboard command owner recipient is occupied")); }
   if size_of::<T>() == 0 || !T::accepts_kind(kind) || count == 0 || count > Self::max_entries() { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "clipboard command chunk exceeds its bounded capacity")); }
   let d = Self::birth_demand(); if !Self::admits(effect, d, 1)? { return Ok(Default::default()); }
   Self::pay(effect)?; *output = Some(Self::new(source, kind, count)?); Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })
  })(); RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard command birth receipt") }
 }
 /// 🌱️ The caller funds this header before placing it into its original job.
 fn new(source: u64, kind: ChunkKind, count: usize) -> Result<Self, ValueError> {
  if size_of::<T>() == 0 || !T::accepts_kind(kind) || count == 0 || count > Self::max_entries() { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "clipboard command chunk exceeds its bounded capacity")); }
  Ok(Self { source, kind, count, worksheet: None, entries: Vec::new(), last: None, last_ordinal: None, reserved: false, failed: false, taken: false })
 }
 fn validate(&self, source: u64) -> Result<(), ValueError> { if self.source != source || self.failed || self.taken { Err(ValueError::invariant("clipboard command source or phase changed")) } else { Ok(()) } }
 fn admits(effect: &RetainedAllocationEffect<'_>, d: RetirementDemand, work: u64) -> Result<bool, ValueError> { let g = effect.grant(); Ok(g.maximum_items > 0 && g.maximum_copy_bytes >= d.copy_bytes && g.maximum_capacity_bytes >= d.capacity_bytes && g.maximum_release_bytes >= d.release_bytes && g.maximum_depth >= d.depth && effect.remaining_work_units()? >= work) }
 fn pay(effect: &mut RetainedAllocationEffect<'_>) -> Result<(), ValueError> { if effect.performed(1)? { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard command exceeded its work grant")) } }
 /// 📏️ Quotes the bounded original Vec allocation.
 pub fn reserve_demand(&self) -> Result<RetirementDemand, ValueError> { let capacity_bytes = self.count.checked_mul(size_of::<T>()).ok_or_else(|| ValueError::invariant("clipboard command capacity overflow"))?; Ok(RetirementDemand { copy_bytes: size_of::<Vec<T>>() + size_of::<bool>(), capacity_bytes, depth: 1, ..Default::default() }) }
 /// 🪙️ Allocates the final bounded Vec once; any over-allocation remains in this owner for retirement.
 pub fn reserve(&mut self, source: u64, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   self.validate(source)?; if self.reserved { return Err(ValueError::invariant("clipboard command Vec is already reserved")); }
   let d = self.reserve_demand()?; if !Self::admits(effect, d, 1)? { return Ok(Default::default()); }
   if effect.actual().is_some() { return Err(ValueError::invariant("clipboard allocation marker is occupied")); }
   Self::pay(effect)?; *effect.actual() = Some(0);
   if self.entries.try_reserve_exact(self.count).is_err() { self.failed = true; return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "clipboard command allocation failed").with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })); }
   let capacity = self.entries.capacity().checked_mul(size_of::<T>()).ok_or_else(|| ValueError::invariant("clipboard actual capacity overflow"))?; *effect.actual() = Some(capacity);
   let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() };
   if capacity > 4096 || capacity > effect.grant().maximum_capacity_bytes { self.failed = true; return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "clipboard command allocation exceeded its grant").with_retained_progress(progress)); }
   self.reserved = true; Ok(progress)
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard command reserve receipt") }
 }
 /// 🏷️ Moves the freshly revision-bound worksheet authority without cloning its contents.
 pub fn bind(&mut self, source: u64, worksheet: &mut Option<XlsxWorksheetAddress>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   self.validate(source)?; if self.worksheet.is_some() || worksheet.is_none() { return Err(ValueError::invariant("clipboard worksheet custody changed")); }
   let d = RetirementDemand { copy_bytes: 2 * size_of::<Option<XlsxWorksheetAddress>>(), depth: 1, ..Default::default() }; if !Self::admits(effect, d, 1)? { return Ok(Default::default()); }
   Self::pay(effect)?; self.worksheet = worksheet.take(); Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })
  })(); RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard worksheet bind receipt") }
 }
 /// 📏️ Quotes the two original member headers and the ordered frontier update.
 pub fn push_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<T>>() + 2 * size_of::<T>() + size_of::<Vec<T>>() + size_of::<Option<(u32, u32)>>() + size_of::<Option<usize>>(), depth: 1, ..Default::default() } }
 /// 📥️ Moves one fully funded typed member after the batch ordinal preview and never reallocates.
 pub fn push(&mut self, source: u64, ordinal: usize, member: &mut Option<T>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   self.validate(source)?; if !self.reserved || self.entries.len() >= self.count { return Err(ValueError::invariant("clipboard command capacity is not ready")); }
   let value = member.as_ref().ok_or_else(|| ValueError::invariant("clipboard typed member is absent"))?; if !value.accepts_member(self.kind) { return Err(ValueError::invariant("clipboard member is not eligible for its aggregate")); } let position = value.coordinate();
   if !(1..=XLSX_MAX_ROW).contains(&position.0) || position.1 > XLSX_MAX_COLUMN || self.last.is_some_and(|last| last >= position) || self.last_ordinal.is_some_and(|last| last >= ordinal) { return Err(ValueError::invariant("clipboard command order or coordinate changed")); }
   let d = Self::push_demand();
   if !Self::admits(effect, d, 1)? { return Ok(Default::default()); }
   Self::pay(effect)?; self.entries.push(member.take().expect("funded typed member")); self.last = Some(position); self.last_ordinal = Some(ordinal);
   Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })
  })(); RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard command member receipt") }
 }
 fn take_with(&mut self, source: u64, kind: ChunkKind, output: &mut Option<XlsxMutation>, effect: &mut RetainedAllocationEffect<'_>, make: impl FnOnce(XlsxWorksheetAddress, Vec<T>) -> XlsxMutation) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   self.validate(source)?; if self.kind != kind || output.is_some() || self.worksheet.is_none() || !self.reserved || self.entries.len() != self.count { return Err(ValueError::invariant("clipboard command is incomplete or recipient is occupied")); }
   let d = RetirementDemand { copy_bytes: size_of::<Option<XlsxWorksheetAddress>>() + size_of::<XlsxWorksheetAddress>() + 2 * size_of::<Vec<T>>() + size_of::<XlsxMutation>() + size_of::<Option<XlsxMutation>>() + size_of::<bool>(), depth: 1, ..Default::default() };
   if !Self::admits(effect, d, 1)? { return Ok(Default::default()); }
   Self::pay(effect)?; let worksheet = self.worksheet.take().expect("funded worksheet"); let cells = std::mem::take(&mut self.entries); *output = Some(make(worksheet, cells)); self.taken = true;
   Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })
  })(); RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard command handoff receipt") }
 }
}

impl Chunk<ClearCell> {
 pub fn take_clear(&mut self, source: u64, output: &mut Option<XlsxMutation>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> { self.take_with(source, ChunkKind::Clear, output, effect, |worksheet, cells| XlsxMutation::ClearCells(ClearCells { worksheet, cells, restore: None })) }
}
impl Chunk<NumericCellLexeme> {
 pub fn take_numeric(&mut self, source: u64, output: &mut Option<XlsxMutation>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> { self.take_with(source, ChunkKind::Numeric, output, effect, |worksheet, cells| XlsxMutation::SetNumericCells(SetNumericCells { worksheet, cells })) }
}
impl Chunk<XlsxCell> {
 pub fn take_insert(&mut self, source: u64, output: &mut Option<XlsxMutation>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> { self.take_with(source, ChunkKind::Insert, output, effect, |worksheet, cells| XlsxMutation::InsertCells(InsertCells { worksheet, cells, restore: None })) }
 pub fn take_replace(&mut self, source: u64, output: &mut Option<XlsxMutation>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> { self.take_with(source, ChunkKind::Replace, output, effect, |worksheet, cells| XlsxMutation::ReplaceCells(ReplaceCells { worksheet, cells, restore: None })) }
}

#[cfg(test)]
#[path = "clipboard-command-chunks-law.rs"]
mod tests;
