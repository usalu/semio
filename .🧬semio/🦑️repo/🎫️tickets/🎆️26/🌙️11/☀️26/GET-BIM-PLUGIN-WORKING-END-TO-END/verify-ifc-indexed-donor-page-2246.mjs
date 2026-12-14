import assert from "node:assert/strict";
import { readFileSync as r, writeFileSync as w, mkdtempSync as temp, rmSync as rm } from "node:fs";
import { join } from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage=join(g,"ifc-paid-set-and-first-simple-donor-pages-2246-delta");
const sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const b=r(join(stage,"updates.json"));assert.equal(sha(b),"39181a3648f9bf67a107756774a5d214ec15fa98336912f71105eb65dd00d8ba");
const [[p,live,,post]]=JSON.parse(b),payload=r(join(stage,"objects",post));assert.equal(sha(r(p)),live);assert.equal(sha(payload),post);
const source=payload.toString("utf8"),a=source.indexOf("fn paid_simple_donor_slot_step"),z=source.indexOf("\n}",a);
assert.ok(a>0&&z>a);const helper=source.slice(a,z+2);
assert.equal((source.match(/paid_simple_donor_slot_step\(/g)??[]).length,5);
const fixture=`
#![allow(dead_code)]
use std::cell::Cell;
#[derive(Debug,PartialEq,Eq)]
struct OriginalIfcSimpleDonor(u16);
type OriginalIfcSimpleDonorPage=semio_framework_value::PagedList<OriginalIfcSimpleDonor,1>;
mod semio_os_kernel {pub type InferenceWorkFailure=crate::semio_framework_value::ValueError;}
mod semio_framework_value {
 #[derive(Debug,PartialEq,Eq)] pub struct ValueError;
 impl ValueError {pub fn invariant(_: &str)->Self{Self} pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
 #[derive(Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize}
 pub enum RetainedCloneStep {Progress(RetainedCloneProgress)}
 pub enum PagedListReservationOutcome {Denied,Ready(RetainedCloneProgress)}
 pub struct AllocError {pub allocated_bytes:usize}
 impl AllocError {pub fn refusal(&self)->ValueError{ValueError}}
 pub enum PagedListReservationFailure {Work(ValueError),Allocation{error:AllocError,copied_bytes:usize}}
 pub struct Work<T>{pub result:T}
 pub struct RetainedWorkOutcome<T>{pub result:T,pub work:u64}
 pub struct PagedList<T,const N:usize>{pub reserved:bool,pub item:Option<T>}
 impl<T,const N:usize>PagedList<T,N>{
  pub fn with_payload_page_bytes(_:usize)->Result<Self,ValueError>{Ok(Self{reserved:false,item:None})}
  pub fn is_empty(&self)->bool{self.item.is_none()}
  pub fn len(&self)->usize{usize::from(self.item.is_some())}
  pub fn has_reserved_slot(&self)->bool{self.reserved}
  pub fn reserve_one_funded(&mut self,effect:&mut bool)->Work<Result<PagedListReservationOutcome,PagedListReservationFailure>>{
   if !*effect{return Work{result:Ok(PagedListReservationOutcome::Denied)};}
   self.reserved=true;Work{result:Ok(PagedListReservationOutcome::Ready(RetainedCloneProgress::default()))}
  }
  pub fn push_reserved_effect(&mut self,donor:&mut Option<T>,effect:&mut bool)->Work<Result<RetainedCloneStep,ValueError>>{
   assert!(self.reserved);if *effect{self.item=donor.take();self.reserved=false;}
   Work{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()))}
  }
  pub fn get_source_work_demand(&self,index:usize)->Result<u64,ValueError>{assert_eq!(index,0);Ok(3)}
  pub fn get_mut_source_step(&mut self,index:usize,paid:u64)->Work<Result<Option<&mut T>,ValueError>>{
   assert_eq!((index,paid),(0,3));Work{result:Ok(self.item.as_mut())}
  }
 }
}
mod semio_framework_job {
 use crate::semio_framework_value::*;
 pub struct StepContext<'a>{pub item:bool,pub effect:Option<bool>,pub work:&'a mut u64}
 impl StepContext<'_>{
  pub fn charge_retained_item(&mut self,_:usize,_:usize,_:usize)->Result<bool,ValueError>{Ok(std::mem::take(&mut self.item))}
  pub fn retained_grant(&self){}
  pub fn with_original_source_effect<R>(&mut self,_:(),f:impl FnOnce((),&mut bool)->Result<R,ValueError>)->Result<Option<(Result<R,ValueError>,u64)>,ValueError>{
   Ok(self.effect.take().map(|mut effect|(f((),&mut effect),1)))
  }
  pub fn charge_work_units(&mut self,amount:u64)->bool{if *self.work<amount{return false;}*self.work-=amount;true}
 }
 pub fn receive_original_retained_work<T>(_:&mut StepContext<'_>,r:RetainedWorkOutcome<Result<T,ValueError>>)->Result<T,ValueError>{r.result}
}
${helper}
fn main(){
 let mut owner=None;let made=Cell::new(0);
 let make=||{made.set(made.get()+1);OriginalIfcSimpleDonor(272)};
 let mut step=|item,effect,mut work| paid_simple_donor_slot_step(&mut owner,make,&mut semio_framework_job::StepContext{item,effect,work:&mut work}).unwrap().map(|x|x.0);
 assert_eq!(step(false,None,64),None);
 assert_eq!(step(true,Some(true),64),None); assert_eq!(made.get(),0);
 assert_eq!(step(true,None,64),None);assert_eq!(made.get(),0);
 assert_eq!(step(true,Some(false),64),None); assert_eq!(made.get(),0);
 assert_eq!(step(true,Some(true),64),None);assert_eq!(made.get(),0);
 assert_eq!(step(true,Some(true),64),None);assert_eq!(made.get(),1);
 assert_eq!(step(true,Some(true),2),None);
 assert_eq!(step(false,None,3),Some(272));
 assert_eq!(step(false,None,64),Some(272));
 assert_eq!(made.get(),1);println!("denied birth, denied reservation, distinct append and loan, bounded repeated loan");
}
`;
const dir=temp(join(g,"id-")),rs=join(dir,"f.rs"),bin=join(dir,process.platform==="win32"?"f.exe":"f");
try{w(rs,fixture);const x=Bun.spawnSync(["rustc","--edition=2024",rs,"-o",bin],{stdout:"inherit",stderr:"inherit"});assert.equal(x.exitCode,0);const check=Bun.spawnSync([bin],{stdout:"inherit",stderr:"inherit"});assert.equal(check.exitCode,0);}finally{rm(dir,{force:true,recursive:true});}
