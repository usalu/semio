"""🧪 Exercise actual resumable shared-publication source with one-work-unit effects."""
from pathlib import Path
import subprocess,shutil,tempfile,os,json,sqlite3
ticket=Path(__file__).parent
live=Path("🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️allocation-return/🔗️shared/🦀️.rs").resolve()
fixture=json.loads((live.parent/"🧪️tests/one-unit.json").read_text())
header=r'''
#![feature(allocator_api)]
#![allow(dead_code)]
extern crate self as semio_framework_value_control_contract;
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
pub mod retained_clone{pub use crate::RetainedCloneProgress;}
pub mod retirement{pub mod allocation_return{pub use crate::shared::{SharedArcPublication,shared_publication_start,shared_publication_start_demand,shared_uninitialized_demand,shared_uninitialized_work_demand,try_uninitialized_arc_into,uninitialized_arc_release_demand,release_uninitialized_arc_from,shared_allocation_bytes};}}
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{pub mod vocabulary{pub mod revision{pub use crate::RevisionPollTurn;}}}}}}}
#[derive(Default)] pub struct RevisionPollTurn;
#[derive(Debug)] pub struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure{fn from(_:ValueError)->Self{Self}}
pub struct StepContext<'a>{g:RetainedCloneGrant,fuel:u64,retire:bool,marker:std::marker::PhantomData<&'a ()>}
impl StepContext<'_>{
fn is_cancelled(&self)->bool{false} fn should_yield(&self)->bool{self.fuel==0} fn retirement_should_yield(&self)->bool{self.fuel==0}
fn original_retirement_active(&self)->bool{self.retire} fn fuel_remaining(&self)->u64{self.fuel} fn retained_grant(&self)->RetainedCloneGrant{self.g}
fn admit_work_step(&self,d:RetirementDemand)->Result<bool,ValueError>{Ok(self.fuel>0&&retained_clone_grant_admits(self.g,d))}
fn consume_retained(&mut self,p:RetainedCloneProgress)->Result<(),OriginalTurnFailure>{if p.copied_bytes>self.g.maximum_copy_bytes||p.retained_capacity_bytes>self.g.maximum_capacity_bytes||p.released_bytes>self.g.maximum_release_bytes{return Err(OriginalTurnFailure)}Ok(())}
fn with_original_source_effect<R>(&mut self,g:RetainedCloneGrant,run:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{let mut actual=None;let mut e=RetainedAllocationEffect{g,actual:&mut actual,spent:0,max:self.fuel};let r=run(self,&mut e);Ok(Some((r,e.spent)))}
fn consume_fuel(&mut self,n:u64){self.fuel-=n}
}
mod phase14_handoff{use super::*;pub fn admit(cx:&mut StepContext<'_>,d:RetirementDemand,_:bool)->Result<bool,OriginalTurnFailure>{if !cx.admit_work_step(d)?{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,released_bytes:d.release_bytes})?;Ok(true)}}

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Debug,Default)] pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
#[derive(Clone,Copy,Debug)] pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
impl RetainedCloneStep{pub fn progress(self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>p}}}
pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{pub result:Result<T,E>,pub work:u128}
#[derive(Clone,Copy,Debug)] pub enum ValueRefusalKind{OwnershipLimit,AllocationFailed,DepthLimit,WorkLimit}
#[derive(Debug)] pub struct ValueError;
impl ValueError{pub fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self} pub fn invariant(_:&'static str)->Self{Self}pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth}
pub struct RetainedAllocationEffect<'a>{g:RetainedCloneGrant,actual:&'a mut Option<usize>,spent:u128,max:u64}
impl RetainedAllocationEffect<'_>{pub fn grant(&self)->RetainedCloneGrant{self.g}pub fn performed_boundary(&self)->u128{self.spent}pub fn performed_since(&self,b:u128)->Option<u128>{Some(self.spent-b)}pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.max-(self.spent as u64))}pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.remaining_work_units()?{return Ok(false)}self.spent+=n as u128;Ok(true)}pub fn actual(&mut self)->&mut Option<usize>{self.actual}}
'''
main=r'''
use std::{sync::Arc,mem::MaybeUninit};
fn run<F:FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome>(d:RetirementDemand,short:bool,f:F)->RetainedWorkOutcome{
 let mut actual=None;let mut grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};
 if short {grant.maximum_copy_bytes=grant.maximum_copy_bytes.saturating_sub(1);}
 let mut effect=RetainedAllocationEffect{g:grant,actual:&mut actual,spent:0,max:1};f(&mut effect)
}
fn context(d:RetirementDemand,retire:bool)->StepContext<'static>{StepContext{g:RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth},fuel:1,retire,marker:std::marker::PhantomData}}
fn main(){
 for cancel_at in [0,1,2,3] {
  let payload=String::from("publication oracle");let ptr=payload.as_ptr();let mut input=Some(payload);
  let mut resident=Some(Arc::<String>::new_uninit());let mut state=None;
  let d=shared::shared_publication_start_demand::<String>().unwrap();
  assert_eq!(run(d,true,|e|shared::shared_publication_start(&mut resident,&mut input,&mut state,e)).work,0);assert!(resident.is_some()&&input.is_some());
  assert_eq!(run(d,false,|e|shared::shared_publication_start(&mut resident,&mut input,&mut state,e)).work,1);
  let mut state=state.unwrap();let mut published=None;
  for _ in 0..cancel_at {
   let d=state.next_demand().unwrap();assert_eq!(run(d,true,|e|state.advance(&mut published,e)).work,0);
   assert_eq!(run(d,false,|e|state.advance(&mut published,e)).work,1);
  }
  if cancel_at<3 {
   while !state.is_empty(){
    let d=state.cancel_demand().unwrap();assert_eq!(run(d,true,|e|state.cancel(&mut resident,&mut input,e)).work,0);
    assert_eq!(run(d,false,|e|state.cancel(&mut resident,&mut input,e)).work,1);
   }
   assert_eq!(input.as_ref().unwrap().as_ptr(),ptr);assert!(resident.is_some());assert!(published.is_none());drop(resident.take());drop(input.take());
  } else {let owner=published.take().unwrap();assert_eq!(owner.as_ptr(),ptr);assert_eq!(&*owner,"publication oracle");assert!(state.is_empty());drop(owner);}
 }
 for use_weak in [false,true] {
  let mut source=Some(Arc::<u64>::new_uninit());
  let alias=if use_weak {None}else{Some(Arc::clone(source.as_ref().unwrap()))};
  let weak=if use_weak {Some(Arc::downgrade(source.as_ref().unwrap()))}else{None};
  let mut input=Some(42);let mut state=None;let mut output=None;
  let d=shared::shared_publication_start_demand::<u64>().unwrap();run(d,false,|e|shared::shared_publication_start(&mut source,&mut input,&mut state,e)).result.unwrap();
  let mut state=state.unwrap();let d=state.next_demand().unwrap();assert_eq!(run(d,false,|e|state.advance(&mut output,e)).work,1);
  assert_eq!(state.next_demand().unwrap(),d);drop(alias);drop(weak);
  for _ in 0..3{let d=state.next_demand().unwrap();assert_eq!(run(d,false,|e|state.advance(&mut output,e)).work,1);}
  assert_eq!(**output.as_ref().unwrap(),42);
 }
 for cut in 0..5{
  let mut birth=control::ControlBirth::empty();
  for _ in 0..cut {
   let(d,work)=birth.demand().unwrap();assert_eq!(work,1);
   let mut cx=context(d,false);let done=birth.step(&mut cx).unwrap();assert_eq!(done,cut==5);
  }
  for _ in 0..20 {
   let mut cx=context(RetirementDemand{copy_bytes:65536,capacity_bytes:65536,release_bytes:65536,depth:8},true);
   if birth.close_step(&mut cx).unwrap(){break;}
  }
 }
 let mut birth=control::ControlBirth::empty();
 for i in 0..5{let(d,work)=birth.demand().unwrap();assert_eq!(work,1);let mut cx=context(d,false);let done=birth.step(&mut cx).unwrap();assert_eq!(done,i==4);}
 let mut first=None;birth.take_output(&mut context(RetirementDemand{copy_bytes:65536,depth:1,..Default::default()},false),&mut first).unwrap();
 let first=first.unwrap();let mut last=None;control::clone_control(&first,&mut last,&mut context(RetirementDemand{copy_bytes:65536,depth:1,..Default::default()},false)).unwrap();
 let mut close=control::ControlClose::new(first,last.unwrap()).ok().unwrap();
 while !close.step(&mut context(close.demand(),true)).unwrap(){}
 println!("real one-unit control adapter matched");
 println!("one-unit publication and cancellation matched");
}
'''
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 source=Path(d)/"law.rs";exe=Path(d)/"law"
 control='\n#[path = "'+str((ticket/"xlsx-identity-phase14-control-stage.rs").resolve())+'"] mod control;\n'
 source.write_text(header+control+'\n#[path = "'+str(live)+'"] mod shared;\n'+main)
 env=dict(os.environ);env["RUSTC_BOOTSTRAP"]="1"
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(source),"-o",str(exe)],check=True,timeout=30,env=env)
 subprocess.run([str(exe)],check=True,timeout=10)
 db=sqlite3.connect(":memory:")
 db.execute("create table law(phase integer, cancel_returns integer, published integer)")
 db.executemany("insert into law values(?,?,?)",[(r["phase"],r["cancel_returns"],r["published"]) for r in fixture])
 assert db.execute("select sum(cancel_returns),sum(published),count(*) from law").fetchone()==(3,1,4)
 print("SQLite neutral custody oracle matched")
