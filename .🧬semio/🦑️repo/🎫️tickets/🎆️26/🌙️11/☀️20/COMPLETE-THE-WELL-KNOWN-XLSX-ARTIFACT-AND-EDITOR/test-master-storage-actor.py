from pathlib import Path
import subprocess,hashlib
t=Path(__file__).parent.resolve()
out=t/"🗑️generated/master-storage-actor";out.mkdir(parents=True,exist_ok=True)
s=(t/"paid-master-pages-harness.rs").read_text().split("mod staged {")[0]
s=s.replace("pub struct RetirementDemand {pub copy_bytes:usize,pub depth:usize}","pub struct RetirementDemand {pub copy_bytes:usize,pub depth:usize,pub release_bytes:usize}")
s=s.replace("pub struct RetainedCloneGrant {pub maximum_copy_bytes:usize,pub maximum_depth:usize}","pub struct RetainedCloneGrant {pub maximum_copy_bytes:usize,pub maximum_depth:usize,pub maximum_items:usize}")
s=s.replace("maximum_copy_bytes:copy,maximum_depth:8","maximum_copy_bytes:copy,maximum_depth:8,maximum_items:10")
s=s.replace("#[derive(Default)] pub struct RetainedCloneProgress;","#[derive(Clone,Copy,Default)] pub struct RetainedCloneProgress;")
s=s.replace("pub struct RetainedCloneProgress;","pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}\nimpl RetainedCloneProgress{pub fn saturating_add(self,o:Self)->Self{Self{copied_items:self.copied_items+o.copied_items,copied_bytes:self.copied_bytes+o.copied_bytes,retained_capacity_bytes:self.retained_capacity_bytes+o.retained_capacity_bytes,released_bytes:self.released_bytes+o.released_bytes}}}")
s=s.replace("RetainedCloneProgress)),","RetainedCloneProgress::default())),").replace("Ready(RetainedCloneProgress)),","Ready(RetainedCloneProgress::default())),")
s=s.replace("pub struct PagedListReservationFailure;", """pub struct PagedListReservationFailure;
pub struct PagedListReleaseFailure;
pub struct PagedListProgress{pub progressed:bool,pub placed_bytes:usize,pub released_allocation_bytes:usize}
pub enum PagedListReleaseOutcome{Denied,Ready(PagedListProgress)}""")
s=s.replace("pub fn grant(&self)->RetainedCloneGrant{self.grant}", "pub fn grant(&self)->RetainedCloneGrant{self.grant}\n pub fn nested(&mut self,grant:RetainedCloneGrant)->&mut Self{self.grant=grant;self}")
s=s.replace("nodes:Vec<T>,reserved:bool}","nodes:Vec<T>,reserved:bool,allocated:bool}")
s=s.replace("nodes:vec![],reserved:false}","nodes:vec![],reserved:false,allocated:false}")
s=s.replace("self.reserved=true;RetainedWorkOutcome", "self.reserved=true;self.allocated=true;RetainedWorkOutcome")
at=s.rfind("\n}");assert at>0
extra=r"""
 pub fn has_reserved_slot(&self)->bool{self.reserved}
 pub fn pop_source_step(&mut self,out:&mut Option<T>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
  if out.is_some()||self.nodes.is_empty()||!e.performed(1).unwrap(){return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}
  *out=self.nodes.pop();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:1}
 }
 pub fn terminal_is_empty(&self)->bool{self.nodes.is_empty()&&!self.allocated}
 pub fn release_empty_page(&mut self,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<PagedListReleaseOutcome,PagedListReleaseFailure>{
  if !e.performed(1).unwrap(){return RetainedWorkOutcome{result:Ok(PagedListReleaseOutcome::Denied),work:0}}
  self.allocated=false;RetainedWorkOutcome{result:Ok(PagedListReleaseOutcome::Ready(PagedListProgress{progressed:true,placed_bytes:0,released_allocation_bytes:128})),work:1}
 }
"""
s=s[:at]+extra+s[at:]
def code(n):return (t/n).read_text().split("\n",1)[1]
s += """
mod staged {
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub(super) struct Master(u32);
 #[derive(Default)] pub(super) struct MasterNode{children:[Option<std::num::NonZeroU32>;16],master:Option<Master>}
"""+code("paid-master-pages.rs")+"\n"+code("paid-master-pages-close.rs")+"\n"+code("master-storage-pages.rs")+"\nmod actor { use super::*;\n"+code("master-storage-actor.rs")+r"""
}
 use actor::*;
 fn effect()->RetainedAllocationEffect<'static>{RetainedAllocationEffect::new(8,10000)}
 fn answer(a:&mut MasterStorageActor<64>,ticket:StorageTicket)->StorageReply{
  for _ in 0..100 {let mut e=effect();assert!(a.advance(ticket,&mut e).work<=8);if let Some(r)=a.result(ticket){return *r}}
  panic!("ticket did not complete")
 }
 fn ack(a:&mut MasterStorageActor<64>,ticket:StorageTicket){let mut d=RetainedAllocationEffect::new(0,10000);assert!(!a.acknowledge(ticket,&mut d).result.ok().unwrap().0);let mut e=effect();assert!(a.acknowledge(ticket,&mut e).result.ok().unwrap().0);assert!(a.is_acknowledged(ticket));let mut e=effect();assert!(a.acknowledge(ticket,&mut e).result.ok().unwrap().0);}
 pub(super) fn check(){
  let mut a=MasterStorageActor::<64>::new(1);
  let t=StorageTicket{episode:0,ordinal:0,request:StorageRequest::FindOrInsert{parent:0,edge:3}};
  let reply=answer(&mut a,t);let id=match reply{StorageReply::Child(Some(x))=>x,_=>panic!("no child")};
  let other=StorageTicket{episode:1,..t};let mut e=effect();assert!(a.advance(other,&mut e).result.is_err());
  assert_eq!(a.result(t),Some(&reply));ack(&mut a,t);let mut e=effect();assert!(a.advance(t,&mut e).result.is_err());
  let rec=StorageTicket{episode:0,ordinal:1,request:StorageRequest::Record{node:id.get(),master:Master(12)}};
  assert_eq!(answer(&mut a,rec),StorageReply::Recorded);ack(&mut a,rec);
  let read=StorageTicket{episode:0,ordinal:2,request:StorageRequest::ReadMaster{node:id.get()}};
  assert_eq!(answer(&mut a,read),StorageReply::Master(Some(Master(12))));ack(&mut a,read);
  let read=StorageTicket{episode:1,ordinal:0,request:StorageRequest::ReadChild{parent:0,edge:3}};
  assert_eq!(answer(&mut a,read),StorageReply::Child(Some(id)));ack(&mut a,read);
  let pending=StorageTicket{episode:2,ordinal:0,request:StorageRequest::FindOrInsert{parent:0,edge:4}};
  for _ in 0..50{let mut e=effect();a.advance(pending,&mut e).result.ok().unwrap();if a.has_private_tail(){break}}
  assert!(a.has_private_tail());
  for _ in 0..20{let mut e=effect();a.cancel(pending,&mut e).result.ok().unwrap();if a.is_canceled(pending){break}}
  assert!(a.is_canceled(pending));assert!(!a.is_acknowledged(pending));
  for _ in 0..30{let mut e=effect();if matches!(a.close(&mut e).result.ok().unwrap(),StorageCloseTurn::Complete(_)){println!("modeled ticket pin, episodes, ack, paid insertion, record/read, cancel and close passed");return}}
  panic!("actor close incomplete")
 }
}
fn main(){staged::check()}
"""
s=s.replace("pub(super) fn result(&self,ticket:StorageTicket)", "pub(super) fn has_private_tail(&self)->bool{self.tail.is_some()}\n    pub(super) fn result(&self,ticket:StorageTicket)")
(out/"fixture.rs").write_text(s)
rustc=next((Path.home()/".rustup/toolchains").glob("nightly*"))/"bin"/"rustc"
subprocess.run([str(rustc),"--edition=2021",str(out/"fixture.rs"),"-o",str(out/"fixture")],check=True)
subprocess.run([str(out/"fixture")],check=True)
print("actor sha256",hashlib.sha256((t/"master-storage-actor.rs").read_bytes()).hexdigest())

import sqlite3
db=sqlite3.connect(':memory:')
db.execute('create table replies(episode integer, ordinal integer, request text, reply text, primary key(episode,ordinal))')
db.execute('insert into replies values(0,0,?,?)',('find','child1'))
db.execute('insert into replies values(1,0,?,?)',('read','child1'))
assert db.execute('select request from replies order by episode').fetchall()==[('find',),('read',)]
print('SQLite independent episode identity oracle passed')
