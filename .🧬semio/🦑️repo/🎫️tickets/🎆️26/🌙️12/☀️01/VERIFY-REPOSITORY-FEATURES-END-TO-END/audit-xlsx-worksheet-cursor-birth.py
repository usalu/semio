"""🧪 Exercise actual native cursor backing under a shaped worksheet and Source."""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
editor = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store/🦀️.rs").parents[2]
live = editor / "🎮️commands/🔎️lookup/📦️cursor/🦀️.rs"
storage = Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/📦️storage/🦀️.rs").read_text()
storage = storage[storage.index("pub struct NativeOwnedStorage"):storage.index("#[cfg(test)]")]
shape = r'''
#![allow(dead_code)]
extern crate self as semio_framework_value;
extern crate self as semio_framework_value_native_storage;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_mutations;
extern crate self as semio_plugin;
use std::{alloc::{Layout,alloc,dealloc},ptr::NonNull,sync::{Arc,Weak}};
mod seed { pub struct SeedState<T>(std::marker::PhantomData<T>); }
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{
    pub mod snapshot{pub use crate::XlsxSnapshot;}
    pub mod mutations{pub mod cell_address{pub use crate::WorksheetAddressCursor;}}
}}}}}
pub mod retained_command{pub mod __job{pub use crate::{InteractiveJobCloseStep,OriginalSourceBinding,OriginalTurnFailure,StepContext,close_original_source_effect_step,receive_original_retained_work};}}
#[derive(Default,Copy,Clone)]pub struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}
type RetainedCloneGrant=RetirementDemand;
#[derive(Default)]pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}
pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
impl RetainedCloneStep {fn progress(self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>p}}}
pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{result:Result<T,E>,work:u128}
pub enum RetainedWorkPoll<T=RetainedCloneStep,E=ValueError>{Complete(RetainedWorkOutcome<T,E>),Pending{work:u128}}
impl<T,E> RetainedWorkPoll<T,E>{fn map<U>(self,f:impl FnOnce(T)->U)->RetainedWorkPoll<U,E>{match self{Self::Pending{work}=>RetainedWorkPoll::Pending{work}, Self::Complete(t)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:t.result.map(f),work:t.work})}}}
#[derive(Debug)]pub struct ValueError;
pub enum ValueRefusalKind{InvariantViolated,WorkLimit,AllocationFailed}
impl ValueError{fn invariant(_:&'static str)->Self{Self}fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self}}
#[derive(Debug)]pub struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure{fn from(_:ValueError)->Self{Self}}
pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.copy_bytes>=d.copy_bytes&&g.release_bytes>=d.release_bytes&&g.capacity_bytes>=d.capacity_bytes&&g.depth>=d.depth}
pub struct RetainedAllocationEffect<'a>{grant:RetainedCloneGrant,actual:&'a mut Option<usize>,spent:u128}
impl RetainedAllocationEffect<'_>{
 fn grant(&self)->RetainedCloneGrant{self.grant}
 fn actual(&mut self)->&mut Option<usize>{self.actual}
 fn maximum_work_units(&self)->u64{1}
 fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(u64::from(self.spent==0))}
 fn performed_work(&self)->u128{self.spent}
 fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n==0||self.spent+n as u128>1{return Ok(false)}self.spent+=n as u128;Ok(true)}
 fn work_source_turn(&self)->Option<()>{Some(())}
}
#[derive(Clone,Copy)]pub struct OriginalSourceBinding(u8);
impl OriginalSourceBinding{fn matches(self,cx:&StepContext<'_>)->bool{self.0==cx.source}}
pub struct Parent;
impl Parent{fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())}}
pub struct StepContext<'a>{source:u8,grant:RetainedCloneGrant,retiring:bool,reject:bool,receipt:RetainedCloneProgress,actual:&'a mut Option<usize>}
impl StepContext<'_>{
 fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)}
 fn original_retirement_active(&self)->bool{self.retiring}
 fn is_cancelled(&self)->bool{false}
 fn should_yield(&self)->bool{false}
 fn fuel_remaining(&self)->u64{1}
 fn retained_work_can_enter(&self,d:RetirementDemand)->bool{retained_clone_grant_admits(self.grant,d)}
 fn retained_grant(&self)->RetainedCloneGrant{self.grant}
 fn with_original_source_effect<R>(&mut self,grant:RetainedCloneGrant,f:impl FnOnce(&mut StepContext<'_>, &mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{
    let mut actual=None;let mut effect=RetainedAllocationEffect{grant,actual:&mut actual,spent:0};
    let value=f(self,&mut effect);let work=effect.spent;*self.actual=actual;Ok(Some((value,work)))
 }
}
pub enum InteractiveJobCloseStep{Pending,Complete{progress:RetainedCloneProgress}}
pub fn receive_original_retained_work(cx:&mut StepContext<'_>,turn:RetainedWorkOutcome)->Result<RetainedCloneStep,OriginalTurnFailure>{
 assert!(turn.work<=1);
 let step=turn.result?;
 let p=match &step{RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p)=>p};
 assert!(p.copied_items<=1&&p.copied_bytes<=cx.grant.copy_bytes&&p.retained_capacity_bytes<=cx.grant.capacity_bytes&&p.released_bytes<=cx.grant.release_bytes);
 cx.receipt=RetainedCloneProgress{copied_items:p.copied_items,copied_bytes:p.copied_bytes,retained_capacity_bytes:p.retained_capacity_bytes,released_bytes:p.released_bytes};
 if cx.reject{return Err(OriginalTurnFailure)}
 Ok(step)
}
pub fn close_original_source_effect_step(cx:&mut StepContext<'_>,d:RetirementDemand,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
 if !cx.retained_work_can_enter(d){return Ok(InteractiveJobCloseStep::Pending)}
 let Some((poll,_))=cx.with_original_source_effect(cx.grant,|_,effect|f(effect))? else{unreachable!()};
 if let RetainedWorkPoll::Complete(turn)=poll{receive_original_retained_work(cx,turn)?;}
 Ok(InteractiveJobCloseStep::Pending)
}
pub struct XlsxSnapshot;
pub struct WorksheetAddressCursor{bound:Option<Weak<XlsxSnapshot>>,scratch:Vec<u8>}
impl WorksheetAddressCursor{
 fn for_snapshot(owner:&Arc<XlsxSnapshot>)->Self{Self{bound:Some(Arc::downgrade(owner)),scratch:Vec::new()}}
 fn snapshot_binding_matches(&self,owner:&XlsxSnapshot)->Option<bool>{self.bound.as_ref().map(|weak|std::ptr::eq(weak.as_ptr(),owner))}
 fn next_release_bytes(&self)->usize{self.scratch.capacity()}
 fn retire_snapshot_binding(&mut self,_:&XlsxSnapshot)->Result<(),&'static str>{self.bound=None;Ok(())}
 fn release_storage(&mut self,bytes:usize)->usize{assert_eq!(self.scratch.capacity(),bytes);self.scratch=Vec::new();bytes}
}
mod retained_source {
 use super::*;
 pub struct OriginalWorksheetRead(pub Arc<XlsxSnapshot>);
 impl OriginalWorksheetRead{
  pub fn matches_turn(&self,cx:&StepContext<'_>)->bool{cx.source==1}
  pub fn lease(&self)->Option<(usize,u16,u64)>{Some((9,3,7))}
  pub fn current(&self)->bool{true}
  pub fn has_read(&self)->bool{true}
  pub fn snapshot(&self)->&XlsxSnapshot{self.0.as_ref()}
 }
}
'''
test=r'''
#[cfg(test)] mod law {
 use super::*;
 use crate::{retained_source::OriginalWorksheetRead,RetainedCloneProgress};
 #[test]
 fn real_backing_survives_each_birth_and_abandonment_cut(){
  for cut in 0..=3{
   let owner=Arc::new(XlsxSnapshot);let read=OriginalWorksheetRead(Arc::clone(&owner));
   let binding=OriginalSourceBinding(1);let mut birth=WorksheetCursorBirth::new(binding,read.lease().unwrap(),&owner);
   let mut actual=None;
   let stock=RetirementDemand{copy_bytes:usize::MAX,capacity_bytes:usize::MAX,release_bytes:usize::MAX,depth:8};
   let mut cx=StepContext{source:1,grant:stock,retiring:false,reject:false,receipt:RetainedCloneProgress::default(),actual:&mut actual};
   let mut output=None;let mut address=None;
   for action in 0..cut {
    let quote=birth.demand();cx.grant=RetirementDemand{copy_bytes:quote.copy_bytes-1,..stock};
    assert!(!birth.advance(&read,&owner,&mut output,&mut cx).unwrap());
    cx.grant=quote;
    assert_eq!(birth.advance(&read,&owner,&mut output,&mut cx).unwrap(),action==2);
    if action==0{assert_eq!(*cx.actual,Some(quote.capacity_bytes));address=birth.backing.address();}
    if action==1{assert_eq!(Arc::weak_count(&owner),1);}
   }
   if let Some(cursor)=&output{assert_eq!(Some(std::ptr::from_ref(cursor.as_ref()) as usize),address);}
   cx.retiring=true;cx.grant=stock;
   for _ in 0..8{if birth.terminal_is_empty(){break}birth.close_step(&owner,&mut cx).unwrap();}
   assert!(birth.terminal_is_empty());
   for _ in 0..8{
    if output.is_none(){break}
    retire_worksheet_cursor(&mut output,&owner,binding,&mut cx).unwrap();
   }
   assert!(output.is_none());assert_eq!(Arc::weak_count(&owner),0);
  }
 }

 #[test]
 fn failed_settlement_preserves_backing_for_paid_retirement(){
  let owner=Arc::new(XlsxSnapshot);let read=OriginalWorksheetRead(Arc::clone(&owner));
  let binding=OriginalSourceBinding(1);let mut birth=WorksheetCursorBirth::new(binding,read.lease().unwrap(),&owner);
  let mut actual=None;let mut output=None;
  let mut cx=StepContext{source:1,grant:birth.demand(),retiring:false,reject:true,receipt:RetainedCloneProgress::default(),actual:&mut actual};
  assert!(birth.advance(&read,&owner,&mut output,&mut cx).is_err());
  let address=birth.backing.address().expect("unsettled backing is still owned");
  assert_eq!(cx.receipt.retained_capacity_bytes,birth.backing.release_demand().release_bytes);
  cx.reject=false;
  assert!(birth.advance(&read,&owner,&mut output,&mut cx).is_err());
  assert_eq!(birth.backing.address(),Some(address));
  let quote=birth.close_demand(&owner).unwrap();
  cx.retiring=true;cx.grant=RetirementDemand{release_bytes:quote.release_bytes-1,..quote};
  birth.close_step(&owner,&mut cx).unwrap();
  assert_eq!(birth.backing.address(),Some(address));
  cx.grant=quote;
  birth.close_step(&owner,&mut cx).unwrap();
  assert!(birth.terminal_is_empty());assert!(output.is_none());assert_eq!(Arc::weak_count(&owner),0);
 }
}
'''
code = "\n".join(line for line in live.read_text().splitlines() if not line.startswith("//!"))
with tempfile.TemporaryDirectory(prefix="worksheet-cursor-birth-", dir=ticket/"🗑️generated") as work:
    place=Path(work)
    src=place/"law.rs"
    src.write_text(shape+storage+"\nmod cursor {\n"+code+test+"\n}",encoding="utf-8")
    executable=place/("law.exe" if sys.platform=="win32" else "law")
    subprocess.run([shutil.which("rustc"),"--edition=2021","--test",str(src),"-o",str(executable)],check=True,timeout=30)
    subprocess.run([str(executable)],check=True,timeout=10)
