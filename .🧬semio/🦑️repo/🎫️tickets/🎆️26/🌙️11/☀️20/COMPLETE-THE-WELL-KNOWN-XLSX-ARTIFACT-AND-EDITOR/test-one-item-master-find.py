from pathlib import Path
import subprocess,hashlib,sqlite3
t=Path(__file__).parent.resolve()
b=t/"🗑️generated"
out=b/"one-item-master-find";out.mkdir(parents=True,exist_ok=True)
s=(b/"master-write-probe/fixture.rs").read_text().split("mod staged {")[0]
cursor=(b/"master-storage-cursor/cursor.rs").read_text()
a=cursor.index("#[derive",cursor.index("use std::num"));z=cursor.index("#[derive(Default)]\nstruct Exchange",a);types=cursor[a:z]
def code(n):return (t/n).read_text().split("\n",1)[1]
s += """
mod staged {
 use crate::RetainedCloneStep;
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub(super) struct Master(u32);
 #[derive(Default)] pub(super) struct MasterNode{children:[Option<std::num::NonZeroU32>;16],master:Option<Master>}
 mod storage_cursor{use super::Master;use std::num::NonZeroU32;
"""+types+"""
 }
"""+code("paid-master-pages.rs")+"\n"+code("master-page-result-slots.rs")+"""
 mod find{use super::*;
"""+code("one-item-master-find.rs")+r"""
 }
 use storage_cursor::*;
 use find::OneItemMasterFind;
 fn one(w:u64)->RetainedAllocationEffect<'static>{let mut e=RetainedAllocationEffect::new(w,10000);e.grant.maximum_items=1;e}
 pub(super) fn check(){
  let mut pages=PaidMasterPages::<64>::new(1);
  for _ in 0..2{let mut e=one(1);pages.reserve(&mut e).result.ok().unwrap();let mut node=Some(MasterNode::default());let mut e=one(1);pages.append(&mut node,&mut e).result.unwrap();}
  let ticket=StorageTicket{episode:0,ordinal:9,request:StorageRequest::FindOrInsert{parent:0,edge:2}};
  let mut slot=None;let mut denied=one(0);assert!(matches!(OneItemMasterFind::receive(ticket,&mut slot,&mut denied).result.unwrap(),RetainedCloneStep::Progress(_)));assert!(slot.is_none());
  let mut e=one(1);OneItemMasterFind::receive(ticket,&mut slot,&mut e).result.unwrap();let f=slot.as_mut().unwrap();
  let foreign=StorageTicket{episode:1,..ticket};let mut e=one(8);assert!(f.advance(foreign,&pages,&mut e).result.is_err());
  let mut denied=one(4);assert!(matches!(f.advance(ticket,&pages,&mut denied).result.unwrap(),RetainedCloneStep::Progress(_)));assert!(f.result(ticket).is_none());
  let mut e=one(5);assert!(matches!(f.advance(ticket,&pages,&mut e).result.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!(f.result(ticket),Some(&None));assert!(f.result(foreign).is_none());
  let mut e=one(0);assert!(matches!(f.acknowledge(ticket,&mut e).result.unwrap(),RetainedCloneStep::Progress(_)));assert_eq!(f.result(ticket),Some(&None));
  let mut e=one(1);f.acknowledge(ticket,&mut e).result.unwrap();let mut e=one(0);assert!(matches!(f.acknowledge(ticket,&mut e).result.unwrap(),RetainedCloneStep::Complete(_)));
  let mut e=one(1);OneItemMasterFind::close(&mut slot,&mut e).result.unwrap();assert!(slot.is_none());
  let id=std::num::NonZeroU32::new(1).unwrap();let mut e=one(5);assert_eq!(pages.link(0,2,id,&mut e).result.unwrap(),Some(true));
  let next=StorageTicket{episode:1,ordinal:9,..ticket};let mut e=one(1);OneItemMasterFind::receive(next,&mut slot,&mut e).result.unwrap();let f=slot.as_mut().unwrap();let mut e=one(5);f.advance(next,&pages,&mut e).result.unwrap();assert_eq!(f.result(next),Some(&Some(id)));assert!(f.result(ticket).is_none());
  let mut e=one(1);f.acknowledge(next,&mut e).result.unwrap();let mut e=one(1);OneItemMasterFind::close(&mut slot,&mut e).result.unwrap();
  println!("actual ticket types and staged find/read port under modeled one-item effect passed");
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
assert db.execute("select child from edge where parent=0 and edge=2").fetchone() is None
db.execute("insert into edge values(0,2,1)")
assert db.execute("select child from edge where parent=0 and edge=2").fetchone()==(1,)
print("SQLite independent absent/present oracle passed")
print("candidate sha256",hashlib.sha256((t/"one-item-master-find.rs").read_bytes()).hexdigest())
