from pathlib import Path
import subprocess,hashlib
t=Path(__file__).parent.resolve()
out=t/"🗑️generated/paid-master-close";out.mkdir(parents=True,exist_ok=True)
s=(t/"paid-master-pages-harness.rs").read_text().split("mod staged {")[0]
s=s.replace("pub struct RetirementDemand {pub copy_bytes:usize,pub depth:usize}","pub struct RetirementDemand {pub copy_bytes:usize,pub depth:usize,pub release_bytes:usize}")
s=s.replace("pub struct RetainedCloneProgress;","pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub released_bytes:usize}")
s=s.replace("RetainedCloneProgress)),","RetainedCloneProgress::default())),").replace("Ready(RetainedCloneProgress)),","Ready(RetainedCloneProgress::default())),")
s=s.replace("pub struct PagedListReservationFailure;", """pub struct PagedListReservationFailure;
pub struct PagedListReleaseFailure;
pub struct PagedListProgress{pub progressed:bool,pub placed_bytes:usize,pub released_allocation_bytes:usize}
pub enum PagedListReleaseOutcome{Denied,Ready(PagedListProgress)}""")
s=s.replace("nodes:Vec<T>,reserved:bool}","nodes:Vec<T>,reserved:bool,allocated:bool}")
s=s.replace("nodes:vec![],reserved:false}","nodes:vec![],reserved:false,allocated:false}")
s=s.replace("self.reserved=true;RetainedWorkOutcome", "self.reserved=true;self.allocated=true;RetainedWorkOutcome")
at=s.rfind("\n}")
assert at>0
extra=r"""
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
core=(t/"paid-master-pages.rs").read_text().split("\n",1)[1]
close=(t/"paid-master-pages-close.rs").read_text().split("\n",1)[1]
s += """
mod staged {
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub(super) struct Master(u32);
 #[derive(Default)] pub(super) struct MasterNode{children:[Option<std::num::NonZeroU32>;16],master:Option<Master>}
"""+core+"\n"+close+r"""
 pub(super) fn check(){
  let mut a=PaidMasterPages::<32>::new(2);let mut e=RetainedAllocationEffect::new(1,1000);assert!(a.reserve(&mut e).result.is_ok());
  let mut root=Some(MasterNode::default());let mut e=RetainedAllocationEffect::new(1,1000);assert!(a.append(&mut root,&mut e).result.is_ok());
  let mut e=RetainedAllocationEffect::new(4,1000);assert_eq!(a.record_first(0,Master(4),&mut e).result.unwrap().0,None);
  let mut e=RetainedAllocationEffect::new(5,1000);assert_eq!(a.record_first(0,Master(4),&mut e).result.unwrap().0,Some(true));
  let mut e=RetainedAllocationEffect::new(5,1000);assert_eq!(a.record_first(0,Master(7),&mut e).result.unwrap().0,Some(false));
  let mut e=RetainedAllocationEffect::new(1,1000);a.reserve(&mut e).result.ok().unwrap();let mut node=Some(MasterNode::default());let mut e=RetainedAllocationEffect::new(1,1000);a.append(&mut node,&mut e).result.unwrap();
  let mut pending=None;let mut e=RetainedAllocationEffect::new(2,1000);assert!(a.rollback_tail(std::num::NonZeroU32::new(2).unwrap(),&mut pending,&mut e).result.is_err());assert!(pending.is_none());
  let mut e=RetainedAllocationEffect::new(1,1000);assert!(matches!(a.rollback_tail(std::num::NonZeroU32::new(1).unwrap(),&mut pending,&mut e).result.unwrap(),RetainedCloneStep::Progress(_)));assert!(pending.is_none());
  let mut e=RetainedAllocationEffect::new(2,1000);assert!(matches!(a.rollback_tail(std::num::NonZeroU32::new(1).unwrap(),&mut pending,&mut e).result.unwrap(),RetainedCloneStep::Complete(_)));assert!(pending.is_some());
  let mut e=RetainedAllocationEffect::new(0,1000);assert!(matches!(a.close_step(&mut pending,&mut e).result.ok().unwrap(),MasterCloseStep::Pending));assert!(pending.is_some());
  for _ in 0..3{let mut e=RetainedAllocationEffect::new(1,1000);assert!(matches!(a.close_step(&mut pending,&mut e).result.ok().unwrap(),MasterCloseStep::Progress(_)))}
  assert_eq!(a.len(),0);assert!(pending.is_none());let mut denied=RetainedAllocationEffect::new(0,1000);assert!(matches!(a.close_step(&mut pending,&mut denied).result.ok().unwrap(),MasterCloseStep::Pending));
  let mut e=RetainedAllocationEffect::new(1,1000);match a.close_step(&mut pending,&mut e).result.ok().unwrap(){MasterCloseStep::Progress(p)=>assert_eq!(p.released_bytes,128),_=>panic!("page release missing")};
  let mut e=RetainedAllocationEffect::new(1,1000);assert!(matches!(a.close_step(&mut pending,&mut e).result.ok().unwrap(),MasterCloseStep::Complete));println!("modeled funded first-record, exact tail rollback, denied page release and incremental close passed");
 }
}
fn main(){staged::check()}
"""
s=s.replace("#![allow(dead_code)]","#![allow(dead_code)]")
(out/"fixture.rs").write_text(s)
rustc=next((Path.home()/".rustup/toolchains").glob("nightly*"))/"bin"/"rustc"
subprocess.run([str(rustc),"--edition=2021",str(out/"fixture.rs"),"-o",str(out/"fixture")],check=True)
subprocess.run([str(out/"fixture")],check=True)
print("candidate sha256",hashlib.sha256((t/"paid-master-pages-close.rs").read_bytes()).hexdigest())
