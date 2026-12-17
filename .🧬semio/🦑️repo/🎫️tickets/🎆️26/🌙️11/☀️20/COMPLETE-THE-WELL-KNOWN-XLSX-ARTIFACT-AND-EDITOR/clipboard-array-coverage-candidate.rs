//! 📐 Paid coverage of actual remaining paste coordinates for one existing array.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use std::mem::size_of;

/// ▦ Inclusive worksheet bounds of an existing array.
#[derive(Clone, Copy, Debug, Eq, PartialEq, semio_framework_value::RetireOwned)]
pub struct Bounds { pub top: u32, pub left: u32, pub bottom: u32, pub right: u32 }
/// 🎯 The cold planner skips untouched and singleton groups and rejects partial groups.
#[derive(Clone, Copy, Debug, Eq, PartialEq, semio_framework_value::RetireOwned)]
pub enum Coverage { Untouched, Full, Partial, Singleton }
/// 🧮 Resumable frontier over every ordered source coordinate, including retained values.
#[derive(semio_framework_value::RetireOwned)]
pub struct CoverageProof { source: u64, bounds: Bounds, expected: usize, next: usize, last: Option<(u32, u32)>, count: u64, result: Option<Coverage> }
impl CoverageProof {
 /// 🌱 The source identity and expected number bind a proof to its sealed input.
 pub fn new(source: u64, bounds: Bounds, expected: usize) -> Result<Self, ValueError> {
  if bounds.top == 0 || bounds.top > bounds.bottom || bounds.bottom > 1_048_576 || bounds.left > bounds.right || bounds.right > 16_383 { return Err(ValueError::invariant("invalid clipboard array bounds")); }
  Ok(Self { source, bounds, expected, next: 0, last: None, count: 0, result: None })
 }
 /// 📏 One coordinate or the final verdict costs one work unit and a fixed frontier update.
 pub fn demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() } }
 fn ready(&self, source: u64, effect: &RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
  if source != self.source || self.result.is_some() { return Err(ValueError::invariant("clipboard array proof source or phase changed")); }
  let d = Self::demand(); let g = effect.grant();
  Ok(g.maximum_items > 0 && g.maximum_copy_bytes >= d.copy_bytes && g.maximum_depth >= d.depth && effect.remaining_work_units()? >= 1)
 }
 /// 📥 `remaining` is false only when an earlier incoming array or earlier existing group removed this coordinate.
 pub fn offer(&mut self, source: u64, ordinal: usize, row: u32, column: u32, remaining: bool, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   if source != self.source || self.result.is_some() || ordinal != self.next || ordinal >= self.expected || self.last.is_some_and(|last| last >= (row, column)) { return Err(ValueError::invariant("clipboard array proof frontier changed")); }
   if !self.ready(source, effect)? { return Ok(RetainedCloneProgress::default()); }
   if !effect.performed(1)? { return Err(ValueError::invariant("clipboard array proof work denied")); }
   self.next += 1; self.last = Some((row, column));
   if remaining && row >= self.bounds.top && row <= self.bounds.bottom && column >= self.bounds.left && column <= self.bounds.right { self.count += 1; }
   Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: Self::demand().copy_bytes, ..Default::default() })
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard array proof receipt") }
 }
 /// 🔒 A verdict is observable only after every coordinate has been inspected.
 pub fn seal(&mut self, source: u64, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<Coverage>, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   if source != self.source || self.result.is_some() || self.next != self.expected { return Err(ValueError::invariant("clipboard array proof incomplete")); }
   if !self.ready(source, effect)? { return Ok(None); }
   if !effect.performed(1)? { return Err(ValueError::invariant("clipboard array proof work denied")); }
   let b = self.bounds; let area = (u64::from(b.bottom) - u64::from(b.top) + 1).checked_mul(u64::from(b.right) - u64::from(b.left) + 1).ok_or_else(|| ValueError::invariant("clipboard array area overflow"))?;
   let verdict = if area == 1 { Coverage::Singleton } else if self.count == 0 { Coverage::Untouched } else if self.count == area { Coverage::Full } else { Coverage::Partial };
   self.result = Some(verdict); Ok(Some(verdict))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard array proof seal receipt") }
 }
 /// 👁 Returns no verdict while a proof can still be cancelled.
 pub fn verdict(&self) -> Option<Coverage> { self.result }
}
