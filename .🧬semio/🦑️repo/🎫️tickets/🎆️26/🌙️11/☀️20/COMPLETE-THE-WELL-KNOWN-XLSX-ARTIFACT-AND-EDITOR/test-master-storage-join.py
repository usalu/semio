from pathlib import Path
import subprocess,hashlib
t=Path(__file__).parent.resolve()
b=t/"🗑️generated"
out=b/"master-storage-join"
source=(b/"master-storage-actor/fixture.rs").read_text().split("mod staged {")[0]
source=source.replace("#[derive(Clone,Copy,Default)] pub struct RetainedCloneProgress","#[derive(Clone,Copy,Debug,Default)] pub struct RetainedCloneProgress")
source=source.replace("#[derive(Debug)] pub struct ValueError;\nimpl ValueError{pub fn invariant(_:&str)->Self{Self}}\nimpl From<PagedError> for ValueError{fn from(_:PagedError)->Self{Self}}",
"""#[derive(Debug)] pub struct ValueError{progress:RetainedCloneProgress}
impl ValueError{pub fn invariant(_:&str)->Self{Self{progress:Default::default()}} pub fn retained_progress(&self)->RetainedCloneProgress{self.progress} pub fn with_retained_progress(mut self,p:RetainedCloneProgress)->Self{self.progress=p;self}}
impl From<PagedError> for ValueError{fn from(_:PagedError)->Self{Self::invariant("paged")}}""")
source=source.replace("pub struct PagedListReservationFailure;\npub struct PagedListReleaseFailure;",
"""pub struct PagedListAllocationError{pub allocated_bytes:usize}
impl PagedListAllocationError{pub fn refusal(self)->PagedError{PagedError}}
pub enum PagedListReservationFailure{Work(ValueError),Allocation{error:PagedListAllocationError,copied_bytes:usize}}
pub enum PagedListReleaseFailure{Work(ValueError),Release(PagedError)}""")
source=source.replace("Err(ValueError)}", 'Err(ValueError::invariant("fixture"))}')
source=source.replace("pub fn performed_work(&self)->u128{self.work}", "pub fn performed_work(&self)->u128{self.work}\n pub fn performed_boundary(&self)->u128{self.work}\n pub fn performed_since(&self,b:u128)->Result<u128,ValueError>{Ok(self.work-b)}")
source=source.replace("pub fn reserve_one_funded(&mut self,e:", "pub fn reserve_one_funded(&mut self,e:")
needle="if !e.performed(1).unwrap(){return RetainedWorkOutcome{result:Ok(PagedListReservationOutcome::Denied),work:0}}"
replacement="if FAIL_RESERVE.swap(false,std::sync::atomic::Ordering::SeqCst){return RetainedWorkOutcome{result:Err(PagedListReservationFailure::Allocation{error:PagedListAllocationError{allocated_bytes:73},copied_bytes:11}),work:0}}"+needle
assert source.count(needle)==1;source=source.replace(needle,replacement)
source=source.replace("pub struct PagedList<T,const N:usize>", "static FAIL_RESERVE:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);\npub struct PagedList<T,const N:usize>")
def code(p):return p.read_text().split("\n",1)[1]
cursor=(b/"master-storage-cursor/cursor.rs").read_text()
a=cursor.index("#[derive",cursor.index("use std::num"));z=cursor.index("#[derive(Default)]\nstruct Exchange",a)
build=cursor.index("pub(super) enum BuildTurn",z); build=cursor.rindex("#[derive",z,build)
lookup=cursor.index("pub(super) enum LookupTurn",build); lookup=cursor.rindex("#[derive",build,lookup)
types=cursor[a:z]+cursor[z:build]+cursor[lookup:]
source += """
mod staged {
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub(super) struct Master(u32);
 #[derive(Default)] pub(super) struct MasterNode{children:[Option<std::num::NonZeroU32>;16],master:Option<Master>}
 mod storage_cursor{use super::Master;use std::num::{NonZeroU32,NonZeroU64};
"""+types+"""
 }
 mod formula_output{use super::*;pub fn fund(effect:&mut RetainedAllocationEffect<'_>,d:RetirementDemand,w:u64)->Result<Option<RetainedCloneProgress>,ValueError>{
 if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<w{return Ok(None)} if !effect.performed(w)?{return Err(ValueError::invariant("fund"))}Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }}
"""+code(t/"paid-master-pages.rs")+"\n"+code(t/"paid-master-pages-close.rs")+"\n"+code(t/"master-storage-pages.rs")+"""
 mod master_storage_actor{use super::*;
"""+code(out/"actor.rs")+"""
 }
 #[path="__HANDOFF__"] mod master_storage_handoff;
 mod bridge{use super::*;
"""+code(t/"master-storage-handoff-bridge.rs")+r"""
 }
 use master_storage_actor::*;
 use master_storage_handoff::*;
 use storage_cursor::*;
 fn effect()->RetainedAllocationEffect<'static>{RetainedAllocationEffect::new(8,10000)}
 fn transfer(a:&mut MasterStorageActor<64>,ticket:StorageTicket)->StorageReply{
  let mut h=MasterStorageHandoff::default();let mut result=None;
  for _ in 0..200 {let mut e=effect();let turn=h.drive(ticket,a,64,|actual,reply|{assert_eq!(actual,ticket);result=Some(reply);Ok(())},&mut e);assert!(turn.work<=8);assert!(turn.result.is_ok());if h.active(){break}}
  assert!(h.active());assert!(result.is_some());
  for _ in 0..10 {let mut e=effect();assert!(h.finish(a,&mut e).result.is_ok());if !h.active(){break}}
  assert!(!h.active());assert!(a.is_acknowledged(ticket));result.unwrap()
 }
 pub(super) fn check(){
  let mut a=MasterStorageActor::<64>::new(1);
  let t=StorageTicket{episode:0,ordinal:0,request:StorageRequest::FindOrInsert{parent:0,edge:2}};
  let id=match transfer(&mut a,t){StorageReply::Child(Some(x))=>x,_=>panic!()};
  let forged=StorageTicket{request:StorageRequest::ReadMaster{node:0},..t};let mut e=effect();assert!(a.advance(forged,&mut e).result.is_err());
  let rec=StorageTicket{episode:0,ordinal:1,request:StorageRequest::Record{node:id.get(),master:Master(19)}};assert_eq!(transfer(&mut a,rec),StorageReply::Recorded);
  let read=StorageTicket{episode:1,ordinal:0,request:StorageRequest::ReadMaster{node:id.get()}};assert_eq!(transfer(&mut a,read),StorageReply::Master(Some(Master(19))));
  let hi=StorageTicket{episode:9,ordinal:0,request:StorageRequest::FindOrInsert{parent:0,edge:3}};let hi=match transfer(&mut a,hi){StorageReply::Child(Some(x))=>x,_=>panic!()};
  let lo=StorageTicket{episode:9,ordinal:1,request:StorageRequest::FindOrInsert{parent:hi.get(),edge:0}};let lo=match transfer(&mut a,lo){StorageReply::Child(Some(x))=>x,_=>panic!()};
  let save=StorageTicket{episode:9,ordinal:2,request:StorageRequest::Record{node:lo.get(),master:Master(77)}};assert_eq!(transfer(&mut a,save),StorageReply::Recorded);
  let mut lookup=MasterLookupCursor::new(std::num::NonZeroU64::new(77).unwrap());let mut observed=None;
  for _ in 0..500 {match lookup.advance("0").unwrap(){LookupTurn::Complete(value)=>{observed=Some(value);break},LookupTurn::Storage(ticket)=>{let reply=transfer(&mut a,ticket);lookup.acknowledge(ticket,reply).unwrap()}}}
  assert_eq!(observed,Some(Some(Master(77))));
  let settled=StorageTicket{episode:2,ordinal:0,request:StorageRequest::ReadChild{parent:0,edge:2}};
  for _ in 0..100 {let mut e=effect();a.advance(settled,&mut e).result.ok().unwrap();if a.result(settled).is_some(){break}}
  assert!(a.result(settled).is_some());let mut e=effect();assert!(!a.retire_turn(&mut e).result.ok().unwrap().0);assert!(a.is_acknowledged(settled));
  let mut done=false;for _ in 0..50 {let mut e=effect();if a.retire_turn(&mut e).result.ok().unwrap().0{done=true;break}}assert!(done);
  let mut b=MasterStorageActor::<64>::new(1);let waiting=StorageTicket{episode:0,ordinal:0,request:StorageRequest::FindOrInsert{parent:0,edge:3}};
  for _ in 0..100 {let mut e=effect();b.advance(waiting,&mut e).result.ok().unwrap();if b.test_has_tail(){break}}
  assert!(b.test_has_tail());let mut done=false;for _ in 0..50 {let mut e=effect();if b.retire_turn(&mut e).result.ok().unwrap().0{done=true;break}}assert!(done);assert!(b.is_canceled(waiting));
  let mut c=MasterStorageActor::<64>::new(1);let bad=StorageTicket{episode:0,ordinal:0,request:StorageRequest::ReadMaster{node:0}};let mut h=MasterStorageHandoff::default();
  let mut e=effect();h.drive(bad,&mut c,64,|_,_|Ok(()),&mut e).result.unwrap();
  crate::FAIL_RESERVE.store(true,std::sync::atomic::Ordering::SeqCst);let mut e=effect();let error=h.drive(bad,&mut c,64,|_,_|Ok(()),&mut e).result.unwrap_err();assert_eq!(error.retained_progress().retained_capacity_bytes,73);assert!(error.retained_progress().copied_bytes>=11);
  println!("actual handoff + cursor types + actor on stub pages: transfer, ack, retirement, allocation failure receipt passed");
 }
}
fn main(){staged::check()}
"""
source=source.replace("__HANDOFF__",str(b/"master-storage-cursor/handoff.rs"))
source=source.replace("pub(super) fn result(&self,ticket:StorageTicket)", "pub(super) fn test_has_tail(&self)->bool{self.tail.is_some()}\n    pub(super) fn result(&self,ticket:StorageTicket)")
(out/"fixture.rs").write_text(source)
rustc=next((Path.home()/".rustup/toolchains").glob("nightly*"))/"bin"/"rustc"
subprocess.run([str(rustc),"--edition=2021",str(out/"fixture.rs"),"-o",str(out/"fixture")],check=True)
subprocess.run([str(out/"fixture")],check=True)
print("bridge sha256",hashlib.sha256((t/"master-storage-handoff-bridge.rs").read_bytes()).hexdigest())
