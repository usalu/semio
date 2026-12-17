from pathlib import Path
import subprocess,hashlib,sqlite3
t=Path(__file__).parent.resolve()
b=t/"🗑️generated"
out=b/"master-write-probe";out.mkdir(parents=True,exist_ok=True)
s=(b/"master-storage-actor/fixture.rs").read_text().split("mod staged {")[0]
s=s.replace("pub struct RetirementDemand {pub copy_bytes:usize,pub depth:usize}","pub struct RetirementDemand {pub copy_bytes:usize,pub depth:usize,pub release_bytes:usize}")
s=s.replace("g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth","g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth")
def code(n):return (t/n).read_text().split("\n",1)[1]
s += """
mod staged {
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub(super) struct Master(u32);
 #[derive(Default)] pub(super) struct MasterNode{children:[Option<std::num::NonZeroU32>;16],master:Option<Master>}
"""+code("paid-master-pages.rs")+"\n"+code("paid-master-pages-close.rs")+"\n"+code("master-page-result-slots.rs")+"""
 mod probe{use super::{Master,PaidMasterPages};
"""+code("master-write-probe.rs")+r"""
 }
 use probe::{MasterWriteProbe,MasterWriteIntent,MasterWriteObservation};
 fn one(w:u64)->RetainedAllocationEffect<'static>{let mut e=RetainedAllocationEffect::new(w,10000);e.grant.maximum_items=1;e}
 fn observe(p:&mut MasterWriteProbe,a:&PaidMasterPages<64>)->MasterWriteObservation{
  let mut e=one(8);assert!(matches!(p.read(a,&mut e).result.unwrap(),RetainedCloneStep::Complete(_)));
  let mut e=one(0);assert!(p.settle(&mut e).result.unwrap().is_none());
  let mut e=one(1);p.settle(&mut e).result.unwrap().unwrap().0
 }
 pub(super) fn check(){
  let mut a=PaidMasterPages::<64>::new(1);
  for _ in 0..2{let mut e=one(1);assert!(a.reserve(&mut e).result.is_ok());let mut d=Some(MasterNode::default());let mut e=one(1);assert!(a.append(&mut d,&mut e).result.is_ok());}
  let child=std::num::NonZeroU32::new(1).unwrap();let mut slot=None;let mut e=one(1);
  MasterWriteProbe::receive(MasterWriteIntent::Link{parent:0,edge:3,child},&mut slot,&mut e).result.unwrap();
  let p=slot.as_mut().unwrap();let mut denied=one(0);assert!(matches!(p.read(&a,&mut denied).result.unwrap(),RetainedCloneStep::Progress(_)));let mut denied=one(1);assert!(p.settle(&mut denied).result.unwrap().is_none());assert_eq!(observe(p,&a),MasterWriteObservation::Vacant);
  let mut e=one(8);assert_eq!(a.link(0,3,child,&mut e).result.unwrap(),Some(true));
  assert_eq!(observe(p,&a),MasterWriteObservation::Linked);
  let mut e=one(8);assert_eq!(a.link(0,3,child,&mut e).result.unwrap(),Some(false));
  assert_eq!(observe(p,&a),MasterWriteObservation::Linked);
  let mut e=one(1);MasterWriteProbe::close(&mut slot,&mut e).result.unwrap();
  let mut other=None;let mut e=one(1);MasterWriteProbe::receive(MasterWriteIntent::Link{parent:0,edge:3,child:std::num::NonZeroU32::new(2).unwrap()},&mut other,&mut e).result.unwrap();assert_eq!(observe(other.as_mut().unwrap(),&a),MasterWriteObservation::Conflict(child));let mut e=one(1);MasterWriteProbe::close(&mut other,&mut e).result.unwrap();
  let mut slot=None;let mut e=one(1);MasterWriteProbe::receive(MasterWriteIntent::Record{node:1,master:Master(42)},&mut slot,&mut e).result.unwrap();
  let p=slot.as_mut().unwrap();assert_eq!(observe(p,&a),MasterWriteObservation::Vacant);
  let mut e=one(8);assert_eq!(a.record_first(1,Master(42),&mut e).result.unwrap().0,Some(true));
  assert_eq!(observe(p,&a),MasterWriteObservation::Recorded(Master(42)));
  let mut e=one(8);assert_eq!(a.record_first(1,Master(99),&mut e).result.unwrap().0,Some(false));
  assert_eq!(observe(p,&a),MasterWriteObservation::Recorded(Master(42)));
  let mut e=one(8);p.read(&a,&mut e).result.unwrap();let mut e=one(1);assert!(MasterWriteProbe::close(&mut slot,&mut e).result.is_err());
  let p=slot.as_mut().unwrap();let mut e=one(1);p.settle(&mut e).result.unwrap();let mut e=one(1);MasterWriteProbe::close(&mut slot,&mut e).result.unwrap();
  println!("modeled one-item paid link and record readback, duplicate refusal and unsettled close passed");
 }
}
fn main(){staged::check()}
"""
(out/"fixture.rs").write_text(s)
rustc=next((Path.home()/".rustup/toolchains").glob("nightly*"))/"bin"/"rustc"
subprocess.run([str(rustc),"--edition=2021",str(out/"fixture.rs"),"-o",str(out/"fixture")],check=True)
subprocess.run([str(out/"fixture")],check=True)
db=sqlite3.connect(":memory:")
db.execute("create table nodes(id integer primary key, master integer)")
db.executemany("insert into nodes values(?,?)",[(0,None),(1,None)])
db.execute("create table links(parent integer,edge integer,child integer,primary key(parent,edge))")
db.execute("insert into links values(0,3,1)")
db.execute("update nodes set master=42 where id=1 and master is null")
db.execute("update nodes set master=99 where id=1 and master is null")
assert db.execute("select child from links where parent=0 and edge=3").fetchone()==(1,)
assert db.execute("select master from nodes where id=1").fetchone()==(42,)
print("SQLite independent link and first-master oracle passed")
for n in ["master-page-result-slots.rs","master-write-probe.rs"]:print(n,hashlib.sha256((t/n).read_bytes()).hexdigest())
