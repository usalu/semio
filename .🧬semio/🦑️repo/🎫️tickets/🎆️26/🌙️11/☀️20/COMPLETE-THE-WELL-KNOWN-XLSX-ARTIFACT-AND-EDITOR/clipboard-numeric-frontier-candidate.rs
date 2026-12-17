//! 🌲 Paid ordered frontier for five-component worksheet numeric patch paths.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, retained_clone_grant_admits}};
use std::mem::size_of;

/// 🧭 One ordered transition; close the old suffix before opening the new suffix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct FrontierEvent { pub serial: usize, pub common: usize, pub close: usize, pub open: usize, pub path: Option<[usize; 5]> }
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Offer, Handoff, Ack, Done }
/// 🪢 Retains source identity and cannot advance until the previous transition is acknowledged.
pub struct NumericPathFrontier { issuer: OriginalSourceTurnIssuerIdentity, source: u64, previous: Option<[usize; 5]>, next_serial: usize, pending: Option<FrontierEvent>, phase: Phase }
impl NumericPathFrontier {
 /// 🌱 Caller pays placement of this fixed owner at admission.
 pub fn new(source: u64, issuer: OriginalSourceTurnIssuerIdentity) -> Self { Self { issuer, source, previous: None, next_serial: 0, pending: None, phase: Phase::Offer } }
 fn check(&self, source: u64, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> { if self.source != source || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { Err(ValueError::invariant("numeric frontier source changed")) } else { Ok(()) } }
 fn ready(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
 /// 📏 Quotes the bounded comparison and frontier transition.
 pub fn offer_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<[usize; 5]>>() + size_of::<Option<FrontierEvent>>() + size_of::<usize>() + size_of::<Phase>(), depth: 1, ..Default::default() } }
 /// 📥 Admits one strictly increasing path, or seals the stream with None.
 pub fn offer(&mut self, source: u64, path: Option<[usize; 5]>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let before = effect.performed_work(); let result = (|| {
   self.check(source, effect)?; if self.phase != Phase::Offer { return Err(ValueError::invariant("numeric frontier transition remains outstanding")); }
   let demand = Self::offer_demand(); if !Self::ready(effect, demand, 12)? { return Ok(None); }
   if !effect.performed(12)? { return Err(ValueError::invariant("numeric frontier work refused")); }
   if let (Some(previous), Some(next)) = (self.previous, path) { if previous >= next { return Err(ValueError::invariant("numeric paths must be strictly increasing")); } }
   let common = match (self.previous, path) { (Some(a), Some(b)) => (0..5).take_while(|&i| a[i] == b[i]).count(), _ => 0 };
   let close = if self.previous.is_some() { 5 - common } else { 0 }; let open = if path.is_some() { 5 - common } else { 0 };
   let serial = self.next_serial; self.next_serial = self.next_serial.checked_add(1).ok_or_else(|| ValueError::invariant("numeric frontier serial overflow"))?;
   self.pending = Some(FrontierEvent { serial, common, close, open, path }); self.previous = path; self.phase = Phase::Handoff;
   Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
  })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 /// 📤 Transfers one transition while withholding admission of the next path.
 pub fn handoff(&mut self, source: u64, output: &mut Option<FrontierEvent>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let before = effect.performed_work(); let result = (|| { self.check(source, effect)?; if self.phase != Phase::Handoff || output.is_some() { return Err(ValueError::invariant("numeric frontier recipient unavailable")); } let demand = RetirementDemand { copy_bytes: size_of::<Option<FrontierEvent>>() * 2 + size_of::<Phase>(), depth: 1, ..Default::default() }; if !Self::ready(effect, demand, 1)? { return Ok(None); } if !effect.performed(1)? { return Err(ValueError::invariant("numeric frontier handoff work refused")); } *output = self.pending; self.phase = Phase::Ack; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 /// ✅ Acknowledges the exact handed-off transition after its branches are retained.
 pub fn acknowledge(&mut self, source: u64, event: &mut Option<FrontierEvent>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let before = effect.performed_work(); let result = (|| { self.check(source, effect)?; let current = event.as_ref().ok_or_else(|| ValueError::invariant("numeric frontier acknowledgement absent"))?; if self.phase != Phase::Ack || self.pending.as_ref() != Some(current) { return Err(ValueError::invariant("numeric frontier acknowledgement changed")); } let demand = RetirementDemand { copy_bytes: size_of::<Option<FrontierEvent>>() * 2 + size_of::<Phase>(), depth: 1, ..Default::default() }; if !Self::ready(effect, demand, 1)? { return Ok(None); } if !effect.performed(1)? { return Err(ValueError::invariant("numeric frontier acknowledgement work refused")); } let end = current.path.is_none(); *event = None; self.pending = None; self.phase = if end { Phase::Done } else { Phase::Offer }; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 pub fn is_done(&self) -> bool { self.phase == Phase::Done }
}
