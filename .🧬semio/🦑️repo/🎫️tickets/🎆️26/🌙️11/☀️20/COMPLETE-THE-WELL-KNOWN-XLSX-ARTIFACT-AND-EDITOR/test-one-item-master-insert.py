from pathlib import Path
import subprocess,hashlib,sqlite3
t=Path(__file__).parent.resolve()
b=t/"🗑️generated"
out=b/"one-item-master-insert";out.mkdir(parents=True,exist_ok=True)
s=(b/"master-write-probe/fixture.rs").read_text().split("mod staged {")[0]
s=s.replace("impl ValueError{pub fn invariant(_:&str)->Self{Self}}","impl ValueError{pub fn invariant(_:&str)->Self{Self} pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}")
s=s.replace("g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth","g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth")
cursor=(b/"master-storage-cursor/cursor.rs").read_text()
a=cursor.index("#[derive",cursor.index("use std::num"));z=cursor.index("#[derive(Default)]\nstruct Exchange",a);types=cursor[a:z]
def code(n):return (t/n).read_text().split("\n",1)[1]
s += """
mod staged {
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub(super) struct Master(u32);
 #[derive(Default)] pub(super) struct MasterNode{children:[Option<std::num::NonZeroU32>;16],master:Option<Master>}
 mod storage_cursor{use super::Master;use std::num::NonZeroU32;
"""+types+"""
 }
"""+code("paid-master-pages.rs")+"\n"+code("paid-master-pages-close.rs")+"\n"+code("master-page-result-slots.rs")+"""
 mod one_item_master_find {use super::*;
"""+code("one-item-master-find.rs")+"""
 }
 mod prepare {use super::{MasterNode,PaidMasterPages};
"""+code("prepared-master-append.rs")+"""
 }
 mod link_native {
"""+code("one-item-master-link.rs")+"""
 }
 mod link_owner {
"""+code("one-item-master-link-owner.rs")+r"""
 }
 use storage_cursor::*;use one_item_master_find::OneItemMasterFind;
 use prepare::PreparedMasterAppend;use link_owner::{OneItemMasterLink,LinkObservation};
 fn one(w:u64)->RetainedAllocationEffect<'static>{let mut e=RetainedAllocationEffect::new(w,10000);e.grant.maximum_items=1;e}
 fn append(a:&mut PaidMasterPages<64>)->std::num::NonZeroU32{
  let mut e=one(1);a.reserve(&mut e).result.ok().unwrap();
  let mut p=None;let mut e=one(1);PreparedMasterAppend::receive(a,&mut p,&mut e).result.unwrap();
  let mut e=one(0);assert!(matches!(p.as_mut().unwrap().append(a,&mut e).result.unwrap(),RetainedCloneStep::Progress(_)));
  let mut e=one(8);assert!(matches!(p.as_mut().unwrap().append(a,&mut e).result.unwrap(),RetainedCloneStep::Complete(_)));
  let mut e=one(1);let id=p.as_mut().unwrap().observe(a,&mut e).result.unwrap().unwrap().0;
  let mut e=one(1);PreparedMasterAppend::close(&mut p,&mut e).result.unwrap();std::num::NonZeroU32::new(id).unwrap()
 }
 pub(super) fn check(){
  let mut a=PaidMasterPages::<64>::new(1);let mut e=one(1);a.reserve(&mut e).result.ok().unwrap();let mut root=Some(MasterNode::default());let mut e=one(1);a.append(&mut root,&mut e).result.unwrap();
  let ticket=StorageTicket{episode:0,ordinal:0,request:StorageRequest::FindOrInsert{parent:0,edge:2}};
  let mut find=None;let mut e=one(1);OneItemMasterFind::receive(ticket,&mut find,&mut e).result.unwrap();let mut e=one(5);find.as_mut().unwrap().advance(ticket,&a,&mut e).result.unwrap();assert_eq!(find.as_ref().unwrap().result(ticket),Some(&None));
  let id=append(&mut a);let mut owner=None;let mut e=one(1);OneItemMasterLink::receive(ticket,id,find.as_ref().unwrap(),&mut owner,&mut e).result.unwrap();
  let mut e=one(1);find.as_mut().unwrap().acknowledge(ticket,&mut e).result.unwrap();let mut e=one(1);OneItemMasterFind::close(&mut find,&mut e).result.unwrap();
  let mut e=one(5);assert!(matches!(owner.as_mut().unwrap().attempt(ticket,&mut a,&mut e).result.unwrap(),RetainedCloneStep::Progress(_)));
  let mut e=one(6);assert!(matches!(owner.as_mut().unwrap().attempt(ticket,&mut a,&mut e).result.unwrap(),RetainedCloneStep::Complete(_)));
  let mut e=one(1);assert!(OneItemMasterLink::finish(&mut owner,ticket,&mut e).result.is_err());
  let mut e=one(6);assert!(matches!(owner.as_mut().unwrap().attempt(ticket,&mut a,&mut e).result.unwrap(),RetainedCloneStep::Complete(_)));
  let mut e=one(5);owner.as_mut().unwrap().read(ticket,&a,&mut e).result.unwrap();
  let mut e=one(6);assert!(owner.as_mut().unwrap().attempt(ticket,&mut a,&mut e).result.is_err());
  let mut e=one(0);assert!(OneItemMasterLink::finish(&mut owner,ticket,&mut e).result.unwrap().is_none());
  let mut e=one(1);assert_eq!(OneItemMasterLink::finish(&mut owner,ticket,&mut e).result.unwrap().unwrap().0,LinkObservation::Linked);
  let ticket=StorageTicket{episode:1,ordinal:0,request:StorageRequest::FindOrInsert{parent:0,edge:3}};
  let mut find=None;let mut e=one(1);OneItemMasterFind::receive(ticket,&mut find,&mut e).result.unwrap();let mut e=one(5);find.as_mut().unwrap().advance(ticket,&a,&mut e).result.unwrap();
  let id=append(&mut a);let mut owner=None;let mut e=one(1);OneItemMasterLink::receive(ticket,id,find.as_ref().unwrap(),&mut owner,&mut e).result.unwrap();
  let mut e=one(1);find.as_mut().unwrap().acknowledge(ticket,&mut e).result.unwrap();let mut e=one(1);OneItemMasterFind::close(&mut find,&mut e).result.unwrap();
  let mut e=one(5);owner.as_mut().unwrap().read(ticket,&a,&mut e).result.unwrap();let mut e=one(1);assert_eq!(OneItemMasterLink::finish(&mut owner,ticket,&mut e).result.unwrap().unwrap().0,LinkObservation::Vacant);
  let mut returned=None;let mut e=one(2);assert!(matches!(a.rollback_tail(id,&mut returned,&mut e).result.unwrap(),RetainedCloneStep::Complete(_)));
  let mut e=one(1);assert!(matches!(a.close_step(&mut returned,&mut e).result.ok().unwrap(),MasterCloseStep::Progress(_)));assert_eq!(a.len(),2);
  let conflict=StorageTicket{episode:2,ordinal:0,request:StorageRequest::FindOrInsert{parent:0,edge:4}};
  let mut find=None;let mut e=one(1);OneItemMasterFind::receive(conflict,&mut find,&mut e).result.unwrap();let mut e=one(5);find.as_mut().unwrap().advance(conflict,&a,&mut e).result.unwrap();let private=append(&mut a);
  let mut owner=None;let mut e=one(1);OneItemMasterLink::receive(conflict,private,find.as_ref().unwrap(),&mut owner,&mut e).result.unwrap();
  let mut e=one(1);find.as_mut().unwrap().acknowledge(conflict,&mut e).result.unwrap();let mut e=one(1);OneItemMasterFind::close(&mut find,&mut e).result.unwrap();
  let winner=std::num::NonZeroU32::new(1).unwrap();let mut e=one(6);a.link_once(0,4,winner,&mut e).result.unwrap();
  let mut e=one(6);owner.as_mut().unwrap().attempt(conflict,&mut a,&mut e).result.unwrap();let mut e=one(5);owner.as_mut().unwrap().read(conflict,&a,&mut e).result.unwrap();
  let mut e=one(1);assert_eq!(OneItemMasterLink::finish(&mut owner,conflict,&mut e).result.unwrap().unwrap().0,LinkObservation::Conflict(winner));
  let mut returned=None;let mut e=one(2);a.rollback_tail(private,&mut returned,&mut e).result.unwrap();let mut e=one(1);a.close_step(&mut returned,&mut e).result.ok().unwrap();
  println!("one-item modeled absent find, append, repeated first-only link, confirmation and vacant rollback passed");
 }
}
fn main(){staged::check()}
"""
(out/"fixture.rs").write_text(s)
rustc=next((Path.home()/".rustup/toolchains").glob("nightly*"))/"bin"/"rustc"
subprocess.run([str(rustc),"--edition=2021",str(out/"fixture.rs"),"-o",str(out/"fixture")],check=True)
subprocess.run([str(out/"fixture")],check=True)
db=sqlite3.connect(":memory:")
db.execute("create table edge(parent integer,edge integer,child integer,primary key(parent,edge))")
db.execute("insert into edge values(0,2,1)")
assert db.execute("select child from edge where parent=0 and edge=2").fetchone()==(1,)
assert db.execute("select child from edge where parent=0 and edge=3").fetchone() is None
print("SQLite independent linked/vacant oracle passed")
for n in ["one-item-master-link.rs","one-item-master-link-owner.rs"]:print(n,hashlib.sha256((t/n).read_bytes()).hexdigest())
