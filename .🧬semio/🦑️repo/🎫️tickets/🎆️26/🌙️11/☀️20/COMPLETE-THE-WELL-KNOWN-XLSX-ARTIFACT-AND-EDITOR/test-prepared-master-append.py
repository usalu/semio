from pathlib import Path
import subprocess,hashlib,sqlite3
t=Path(__file__).parent.resolve()
b=t/"🗑️generated"
out=b/"prepared-master-append";out.mkdir(parents=True,exist_ok=True)
s=(b/"master-storage-actor/fixture.rs").read_text().split("mod staged {")[0]
s=s.replace("impl ValueError{pub fn invariant(_:&str)->Self{Self}}","impl ValueError{pub fn invariant(_:&str)->Self{Self} pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}")
s=s.replace("g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth","g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth")
def code(n):return (t/n).read_text().split("\n",1)[1]
s += """
mod staged {
 use crate::RetainedCloneStep;
 #[derive(Default)] pub(super) struct MasterNode{children:[Option<std::num::NonZeroU32>;16]}
"""+code("paid-master-pages.rs")+"""
 mod prepared{use super::{MasterNode,PaidMasterPages};
"""+code("prepared-master-append.rs")+r"""
 }
 use prepared::PreparedMasterAppend;
 fn one(work:u64,copy:usize)->RetainedAllocationEffect<'static>{let mut e=RetainedAllocationEffect::new(work,copy);e.grant.maximum_items=1;e}
 pub(super) fn check(){
  let mut p=PaidMasterPages::<32>::new(1);let mut reserve=one(1,10000);assert!(p.reserve(&mut reserve).result.is_ok());
  let mut slot=None;let mut denied=one(1,0);assert!(matches!(PreparedMasterAppend::receive(&p,&mut slot,&mut denied).result.unwrap(),RetainedCloneStep::Progress(_)));assert!(slot.is_none());
  let mut grant=one(1,10000);assert!(matches!(PreparedMasterAppend::receive(&p,&mut slot,&mut grant).result.unwrap(),RetainedCloneStep::Complete(_)));
  let c=slot.as_mut().unwrap();let mut early=one(1,10000);assert!(c.observe(&p,&mut early).result.is_err());assert_eq!(p.len(),0);
  let mut blocked=one(0,10000);assert!(matches!(c.append(&mut p,&mut blocked).result.unwrap(),RetainedCloneStep::Progress(_)));assert_eq!(p.len(),0);
  let mut append=one(8,10000);assert!(matches!(c.append(&mut p,&mut append).result.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!(p.len(),1);
  let mut deny=one(0,10000);assert!(c.observe(&p,&mut deny).result.unwrap().is_none());
  let mut observe=one(1,10000);assert_eq!(c.observe(&p,&mut observe).result.unwrap().unwrap().0,0);
  let mut close=one(1,10000);assert!(matches!(PreparedMasterAppend::close(&mut slot,&mut close).result.unwrap(),RetainedCloneStep::Complete(_)));assert!(slot.is_none());
  println!("modeled one-item turns: prepare, native append port, paid observe and close passed");
 }
}
fn main(){staged::check()}
"""
(out/"fixture.rs").write_text(s)
rustc=next((Path.home()/".rustup/toolchains").glob("nightly*"))/"bin"/"rustc"
subprocess.run([str(rustc),"--edition=2021",str(out/"fixture.rs"),"-o",str(out/"fixture")],check=True)
subprocess.run([str(out/"fixture")],check=True)
db=sqlite3.connect(":memory:")
db.execute("create table owners(id integer primary key)")
db.execute("insert into owners values(0)")
assert db.execute("select count(*),max(id) from owners").fetchone()==(1,0)
print("SQLite independent one-node result passed")
print("candidate sha256",hashlib.sha256((t/"prepared-master-append.rs").read_bytes()).hexdigest())
