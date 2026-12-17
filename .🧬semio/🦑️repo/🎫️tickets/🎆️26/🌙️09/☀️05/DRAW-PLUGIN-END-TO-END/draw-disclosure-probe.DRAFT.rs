//! 🪟️ One-row-at-a-time disclosure scan over the captured command expansion.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError};
use super::command::{DrawRangeCommandError,ExpansionRows};
use std::mem::size_of;

/// 🚦️ Pending retains the exact row; Complete is available only after the entire expansion is validated.
#[derive(Debug,PartialEq,Eq)]
pub enum DisclosureStep { Pending, Progress, Complete(bool), Invalid(DrawRangeCommandError) }
pub struct DisclosureTurn {pub step:DisclosureStep,pub progress:RetainedCloneProgress}
fn turn(step:DisclosureStep,changed:bool)->DisclosureTurn{DisclosureTurn{step,progress:if changed{RetainedCloneProgress{copied_items:1,copied_bytes:2*size_of::<usize>(),..Default::default()}}else{Default::default()}}}

/// 🔒️ The actor pins the request, exact source row, and expansion revision for the lifetime of this cursor.
pub struct DisclosureProbe {index:usize,matched:Option<bool>,finished:bool}
impl Default for DisclosureProbe{fn default()->Self{Self{index:0,matched:None,finished:false}}}
impl DisclosureProbe {
 /// ⏭️ Compare must fully match the row's canonical U+241F path against the borrowed key and pay all its own work.
 pub fn advance(&mut self,rows:&ExpansionRows<'_>,effect:&mut RetainedAllocationEffect<'_>,compare:impl FnOnce(&str,&mut RetainedAllocationEffect<'_>)->Result<Option<bool>,ValueError>)->Result<DisclosureTurn,ValueError>{
  if self.finished{return Ok(turn(DisclosureStep::Complete(self.matched.unwrap_or(true)),false))}
  if self.index>=rows.len(){
   let demand=RetirementDemand{copy_bytes:2*size_of::<usize>(),depth:1,..Default::default()};
   if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(turn(DisclosureStep::Pending,false))}
   if !effect.performed(1)?{return Ok(turn(DisclosureStep::Pending,false))}
   self.finished=true;return Ok(turn(DisclosureStep::Complete(self.matched.unwrap_or(true)),true))
  }
  let Some(work)=rows.row_work(self.index).and_then(|n|u64::try_from(n).ok()).and_then(|n|n.checked_add(1)) else{return Err(ValueError::invariant("disclosure validation work overflow"))};
  let demand=RetirementDemand{copy_bytes:2*size_of::<usize>(),depth:1,..Default::default()};
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(turn(DisclosureStep::Pending,false))}
  if !effect.performed(work)?{return Ok(turn(DisclosureStep::Pending,false))}
  let (key,open)=match rows.row(self.index){Ok(Some(row))=>row,Ok(None)=>return Err(ValueError::invariant("disclosure source changed")),Err(error)=>return Ok(turn(DisclosureStep::Invalid(error),false))};
  let Some(equal)=compare(key,effect)? else{return Ok(turn(DisclosureStep::Pending,false))};
  if equal{self.matched=Some(open)}
  self.index+=1;Ok(turn(DisclosureStep::Progress,true))
 }
}
