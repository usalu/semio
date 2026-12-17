//! 🔎️ Validate one captured expansion once, then search each authored canonical row.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError};
use super::command::{DrawRangeCommandError,ExpansionRows};
use std::{cmp::Ordering,mem::size_of};
#[derive(Debug,PartialEq,Eq)]
pub enum Step{Pending,Progress,Valid,Complete(bool),Invalid(DrawRangeCommandError)}
pub struct Turn{pub step:Step,pub progress:RetainedCloneProgress}
fn turn(step:Step,changed:bool)->Turn{Turn{step,progress:if changed{RetainedCloneProgress{copied_items:1,copied_bytes:3*size_of::<usize>(),..Default::default()}}else{Default::default()}}}
fn demand_bytes()->usize{3*size_of::<usize>()}
fn fund(effect:&mut RetainedAllocationEffect<'_>,work:u64)->Result<bool,ValueError>{
 let demand=RetirementDemand{copy_bytes:3*size_of::<usize>(),depth:1,..Default::default()};
 if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(false)}
 effect.performed(work)
}
/// 🔒️ Bind this cursor to one immutable actor-owned request and expansion revision.
#[derive(Default)]pub struct ValidatedExpansion{index:usize,complete:bool}
impl ValidatedExpansion{
 /// 🧾️ Validate each original entry exactly once before any lookup can be admitted.
 pub fn advance(&mut self,rows:&ExpansionRows<'_>,effect:&mut RetainedAllocationEffect<'_>)->Result<Turn,ValueError>{
  if self.complete{return Ok(turn(Step::Valid,false))}
  if self.index==rows.len(){if !fund(effect,1)?{return Ok(turn(Step::Pending,false))}self.complete=true;return Ok(turn(Step::Valid,true))}
  let work=rows.row_work(self.index).and_then(|n|u64::try_from(n).ok()).and_then(|n|n.checked_add(1)).ok_or_else(||ValueError::invariant("expansion validation work overflow"))?;
  if !fund(effect,work)?{return Ok(turn(Step::Pending,false))}
  match rows.row(self.index){Ok(Some(_))=>{self.index+=1;Ok(turn(Step::Progress,true))},Ok(None)=>Err(ValueError::invariant("expansion source changed")),Err(error)=>Ok(turn(Step::Invalid(error),false))}
 }
 /// 🎟️ The actor must fund this fixed state and pin the same validated request and exact row.
 pub fn search(&self,rows:&ExpansionRows<'_>)->Option<DisclosureSearch>{self.complete.then_some(DisclosureSearch{lo:0,hi:rows.len(),answer:None})}
}
/// 🧭️ A fixed binary-search cursor for one row, with no retained source references.
pub struct DisclosureSearch{lo:usize,hi:usize,answer:Option<bool>}
impl DisclosureSearch{
 /// ⏭️ Compare the selected expansion key against the canonical row path in byte order.
 /// Return None while the comparator retains its own funded resume state for this same midpoint.
 pub fn advance(&mut self,rows:&ExpansionRows<'_>,effect:&mut RetainedAllocationEffect<'_>,compare:impl FnOnce(&str,&mut RetainedAllocationEffect<'_>)->Result<(Option<Ordering>,RetainedCloneProgress),ValueError>)->Result<Turn,ValueError>{
  if let Some(value)=self.answer{return Ok(turn(Step::Complete(value),false))}
  if self.lo>=self.hi{if !fund(effect,1)?{return Ok(turn(Step::Pending,false))}self.answer=Some(true);return Ok(turn(Step::Complete(true),true))}
  let mid=self.lo+(self.hi-self.lo)/2;
  let work=rows.row_work(mid).and_then(|n|u64::try_from(n).ok()).and_then(|n|n.checked_add(1)).ok_or_else(||ValueError::invariant("disclosure search work overflow"))?;
  if !fund(effect,work)?{return Ok(turn(Step::Pending,false))}
  let (key,open)=match rows.row(mid){Ok(Some(row))=>row,Ok(None)=>return Err(ValueError::invariant("validated expansion source changed")),Err(error)=>return Ok(turn(Step::Invalid(error),false))};
  let mut child_grant=effect.grant();
  child_grant.maximum_copy_bytes=child_grant.maximum_copy_bytes.checked_sub(demand_bytes()).ok_or_else(||ValueError::invariant("disclosure child copy grant"))?;
  let maximum=effect.remaining_work_units()?;
  let (order,mut progress)={let mut child=effect.reborrow(child_grant,maximum)?;compare(key,&mut child)?};
  if !progress.fits(child_grant){return Err(ValueError::invariant("disclosure comparator exceeded grant").with_retained_progress(progress))}
  let Some(order)=order else{return Ok(Turn{step:Step::Pending,progress})};
  progress.copied_items=progress.copied_items.max(1);
  progress.copied_bytes=progress.copied_bytes.checked_add(demand_bytes()).ok_or_else(||ValueError::invariant("disclosure receipt overflow"))?;
  match order{Ordering::Less=>self.lo=mid+1,Ordering::Greater=>self.hi=mid,Ordering::Equal=>{self.answer=Some(open);return Ok(Turn{step:Step::Complete(open),progress})}}
  Ok(Turn{step:Step::Progress,progress})
 }
}
