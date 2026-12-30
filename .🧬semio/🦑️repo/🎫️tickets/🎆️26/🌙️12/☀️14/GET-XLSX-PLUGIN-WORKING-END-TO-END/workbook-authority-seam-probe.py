from pathlib import Path
import subprocess
ticket=Path(__file__).parent
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️workbook-formulas/workbook-continuation.rs')
source=p.read_text()
preamble=r'''
extern crate self as semio_plugin;
use std::{cell::Cell,rc::Rc,mem::size_of};
#[derive(Debug)]struct ValueError;impl ValueError{fn invariant(_:&'static str)->Self{Self}fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
#[derive(Default,Clone,Copy)]struct RetirementDemand{copy_bytes:usize,depth:usize}
#[derive(Default,Clone,Copy)]struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}struct RetainedWorkOutcome<T>{result:Result<T,ValueError>,work:u128}
#[derive(Clone,Copy)]struct Grant;struct Effect;impl Effect{fn performed(&mut self,_:u64)->Result<bool,ValueError>{Ok(true)}}
pub mod retained_command{pub mod __job{
use super::super::*;#[derive(Debug)]pub struct OriginalTurnFailure;impl From<ValueError> for OriginalTurnFailure{fn from(_:ValueError)->Self{Self}}
pub struct Parent;impl Parent{fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())}}
#[derive(Clone,Copy)]pub struct OriginalSourceBinding(u64);impl OriginalSourceBinding{fn borrow(c:&StepContext<'_>)->Self{Self(c.issuer)}fn matches(&self,c:&StepContext<'_>)->bool{self.0==c.issuer}}
pub struct StepContext<'a>{allowed:bool,retirement:bool,issuer:u64,corrupt:Option<Rc<Cell<bool>>>,_p:std::marker::PhantomData<&'a ()>}
impl StepContext<'_>{fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)}fn is_cancelled(&self)->bool{false}fn should_yield(&self)->bool{false}fn retirement_should_yield(&self)->bool{false}fn original_retirement_active(&self)->bool{self.retirement}fn fuel_remaining(&self)->u64{1}fn retained_work_can_enter(&self,_:RetirementDemand)->bool{self.allowed}fn admit_supply(&self,_:RetirementDemand)->Result<(),ValueError>{Ok(())}fn admit_work_step(&self,_:RetirementDemand)->Result<bool,ValueError>{Ok(self.allowed)}fn retained_grant(&self)->Grant{Grant}fn with_original_source_effect<R>(&mut self,_:Grant,f:impl FnOnce(&mut Self,&mut Effect)->R)->Result<Option<(R,u128)>,ValueError>{if let Some(v)=self.corrupt.take(){v.set(false)}Ok(Some((f(self,&mut Effect),1)))}}
pub fn receive_original_retained_work(_: &mut StepContext<'_>,o:RetainedWorkOutcome<RetainedCloneStep>)->Result<RetainedCloneStep,OriginalTurnFailure>{o.result.map_err(Into::into)}
}}
use retained_command::__job::{OriginalTurnFailure,StepContext,receive_original_retained_work};
mod workbook_source {use super::*;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum WorkbookSourceStep{Waiting,Progress,NeedPathBytes(usize),Entry,Complete}
#[derive(Clone,Copy)]pub struct WorkbookEntryAuthority<'a>{id:u64,_p:std::marker::PhantomData<&'a ()>}
impl<'a> WorkbookEntryAuthority<'a>{pub fn birth_demand()->RetirementDemand{RetirementDemand::default()}pub fn matches(&self,s:&WorkbookSource<'a>,_:&StepContext<'_>)->Result<bool,ValueError>{Ok(s.live.get()&&s.id==self.id&&s.entry)}pub fn close_demand()->RetirementDemand{RetirementDemand::default()}pub fn close(o:&mut Option<Self>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{*o=None;Ok(true)}}
pub struct WorkbookSource<'a>{pub id:u64,pub live:Rc<Cell<bool>>,pub entry:bool,pub _p:std::marker::PhantomData<&'a ()>}
impl<'a> WorkbookSource<'a>{pub fn current(&self,_:&StepContext<'_>)->Result<(),ValueError>{if self.live.get(){Ok(())}else{Err(ValueError)}}pub fn retirement_read(&self,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())}pub fn demand()->RetirementDemand{RetirementDemand::default()}pub fn entry<'b>(&'b self,_:&StepContext<'_>)->Result<Option<(usize,&'b str,&'b str)>,ValueError>{self.current(&StepContext{allowed:true,retirement:false,issuer:1,corrupt:None,_p:std::marker::PhantomData})?;Ok(self.entry.then_some((0,"S","r")))}pub fn capture_entry(&self,o:&mut Option<WorkbookEntryAuthority<'a>>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{*o=Some(WorkbookEntryAuthority{id:self.id,_p:std::marker::PhantomData});Ok(true)}pub fn advance(&mut self,_:&mut StepContext<'_>)->Result<WorkbookSourceStep,OriginalTurnFailure>{self.entry=true;Ok(WorkbookSourceStep::Entry)}pub fn exchange_path(&mut self,_:&mut Option<&'a mut[u8]>,_:&mut Option<&'a mut[u8]>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{Ok(true)}pub fn captured_acknowledgement_demand()->RetirementDemand{RetirementDemand::default()}pub fn acknowledge_captured(&mut self,o:&mut Option<WorkbookEntryAuthority<'a>>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.entry=false;*o=None;Ok(true)}pub fn close_demand()->RetirementDemand{RetirementDemand::default()}pub fn close(o:&mut Option<Self>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{*o=None;Ok(true)}}
}
'''
for name in ['validate_borrowed_context', 'borrow', 'matches', 'original_source_parent', 'is_cancelled', 'should_yield', 'retirement_should_yield', 'original_retirement_active', 'fuel_remaining', 'retained_work_can_enter', 'admit_supply', 'admit_work_step', 'retained_grant', 'with_original_source_effect']: preamble=preamble.replace('fn '+name+'(', 'pub fn '+name+'(')
preamble=preamble.replace('pub pub fn','pub fn').replace('fn with_original_source_effect<R>', 'pub fn with_original_source_effect<R>')
preamble=preamble.replace('pub struct StepContext<\'a>{allowed:bool,retirement:bool,issuer:u64,corrupt:Option<Rc<Cell<bool>>>,_p:', 'pub struct StepContext<\'a>{pub allowed:bool,pub retirement:bool,pub issuer:u64,pub corrupt:Option<Rc<Cell<bool>>>,pub _p:')
tests=r'''
#[test]fn detached_authority_survives_move_and_rechecks_source(){use workbook_source::*;use workbook_continuation::WorkbookEntryContinuation as W;
 let live=Rc::new(Cell::new(true));let mut source=Some(WorkbookSource{id:7,live:live.clone(),entry:true,_p:std::marker::PhantomData});let mut cx=StepContext{allowed:true,retirement:false,issuer:1,corrupt:None,_p:std::marker::PhantomData};let mut owner=None;assert!(W::receive(&mut source,&mut owner,&mut cx).unwrap());assert_eq!(owner.as_mut().unwrap().advance(&mut cx).unwrap(),WorkbookSourceStep::Entry);
 let mut receipt=None;cx.allowed=false;assert!(!owner.as_ref().unwrap().capture_detached_authority(&mut receipt,&mut cx).unwrap());assert!(receipt.is_none());cx.allowed=true;cx.corrupt=Some(live.clone());assert!(owner.as_ref().unwrap().capture_detached_authority(&mut receipt,&mut cx).is_err());assert!(receipt.is_none());live.set(true);
 assert!(owner.as_ref().unwrap().capture_detached_authority(&mut receipt,&mut cx).unwrap());let address=std::ptr::from_ref(owner.as_ref().unwrap())as usize;let moved=Box::new(owner.take().unwrap());assert_ne!(address,std::ptr::from_ref(&*moved)as usize);assert!(receipt.as_ref().unwrap().matches(moved.source(&cx).unwrap(),&cx).unwrap());cx.issuer=2;assert!(moved.source(&cx).is_err());cx.issuer=1;live.set(false);assert!(moved.source(&cx).is_err());cx.retirement=true;assert!(WorkbookEntryAuthority::close(&mut receipt,&mut cx).unwrap());let mut owner=Some(*moved);for _ in 0..4{if owner.is_none(){break}W::close(&mut owner,&mut cx).unwrap();}assert!(owner.is_none());}
'''
text=preamble+'\nmod workbook_continuation {\n'+source+'\n}\n'+tests
out=ticket/'🗑️generated/workbook-authority-seam-probe';r=subprocess.run(['rustc','--crate-name','workbook_authority_seam','--edition','2021','--test','-','-o',str(out)],input=text,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
