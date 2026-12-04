"""🧪 Exercise paid worksheet candidate storage against the actual framework allocator."""
from pathlib import Path
import shutil
import subprocess
import tempfile

ticket = Path(__file__).parent
xlsx = next(Path("✏️s").glob("*/🗄️stdio/🗿️artifacts/📕️xlsx"))
source = next(xlsx.rglob("🪡️worksheet-edit/🦀️.rs")).parent / "candidate-slot.rs"
framework = Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/📦️storage/🦀️.rs")
native = framework.read_text().split("impl<T> Drop for NativeOwnedStorage", 1)
native = native[0] + ("impl<T> Drop for NativeOwnedStorage" + native[1]).split("#[cfg(test)]", 1)[0]
native = native.replace('#[path="🌱️seed/🦀️.rs"]mod seed;pub use seed::NativeSeedTemplate;',
                        "mod seed { pub struct SeedState<T>(std::marker::PhantomData<T>); }")
law = r'''
#![allow(dead_code)]
extern crate self as semio_framework_value;
extern crate self as semio_framework_value_native_storage;
extern crate self as semio_s_artifact_stdio_xml;
use std::marker::PhantomData;
pub use native::NativeOwnedStorage;
#[derive(Clone, Copy, Default)]pub struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}
#[derive(Clone, Copy, Default)]pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}
pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
impl RetainedCloneStep{pub fn progress(self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>p}}}
#[derive(Debug)]pub struct ValueError;
pub enum ValueRefusalKind{InvariantViolated,WorkLimit,AllocationFailed}
impl ValueError{fn invariant(_:&str)->Self{Self}fn literal(_:ValueRefusalKind,_:&str)->Self{Self}}
pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{result:Result<T,E>,work:u128}
pub enum RetainedWorkPoll<T=RetainedCloneStep,E=ValueError>{Complete(RetainedWorkOutcome<T,E>),Pending{work:u128}}
pub type RetainedCloneGrant=RetirementDemand;
pub mod retained_clone{
 pub use crate::retained_clone_grant_admits;
 #[derive(Clone, Copy,PartialEq,Eq)]pub struct OriginalSourceTurnIssuerIdentity(pub u8);
 pub struct Turn(pub u8);impl Turn{pub fn issuer(self)->OriginalSourceTurnIssuerIdentity{OriginalSourceTurnIssuerIdentity(self.0)}}
}
pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.copy_bytes>=d.copy_bytes&&g.capacity_bytes>=d.capacity_bytes&&g.release_bytes>=d.release_bytes&&g.depth>=d.depth}
pub struct RetainedAllocationEffect<'a>{grant:RetirementDemand,left:u64,work:u128,issued:u8,actual:Option<usize>,p:PhantomData<&'a ()>}
impl RetainedAllocationEffect<'_>{
 fn grant(&self)->RetirementDemand{self.grant}
 fn actual(&mut self)->&mut Option<usize>{&mut self.actual}
 fn maximum_work_units(&self)->u64{self.left}
 fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.left)}
 fn performed_work(&self)->u128{self.work}
 fn work_source_turn(&self)->Option<retained_clone::Turn>{(self.issued!=0).then_some(retained_clone::Turn(self.issued))}
 fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.left{return Ok(false);}self.left-=n;self.work+=n as u128;Ok(true)}
}
pub struct XmlNode;
pub mod schema{pub mod snapshot{pub use crate::XmlNode;}}
mod native { NATIVE }
#[path="SOURCE"] mod source;
fn effect(grant:RetirementDemand,left:u64,issued:u8)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant,left,work:0,issued,actual:None,p:PhantomData}}
fn main(){
 use source::WorksheetCandidateSlot;
 for cut in 0..=4 {
  let mut owner=WorksheetCandidateSlot::new();
  let mut output=None;
  let mut actual=None;
  for i in 0..cut {
   let grant=owner.birth_demand();let required=owner.birth_work_demand();
   assert!(matches!(owner.advance(&mut output,&mut effect(grant,required-1,1)).result.unwrap(),RetainedCloneStep::Progress(p) if p.copied_items==0));
   let mut paid=effect(grant,required,1);
   let turn=owner.advance(&mut output,&mut paid);
   let step=turn.result.unwrap();assert_eq!(turn.work,required as u128);
   if i==1 {actual=paid.actual;assert_eq!(actual,Some(std::mem::size_of::<Option<Vec<XmlNode>>>()));}
   else {assert!(paid.actual.is_none());}
   assert_eq!(matches!(step,RetainedCloneStep::Complete(_)),i==3);
   if i==0 {let mut foreign=effect(owner.birth_demand(),owner.birth_work_demand(),2);assert!(owner.advance(&mut output,&mut foreign).result.is_err());assert!(foreign.actual.is_none());}
   let moved=owner;owner=moved;
  }
  if cut==4 {
   assert!(owner.terminal_is_empty());
   let mut released_slot=None;
   let grant=source::WorksheetCandidateAllocation::handback_demand();
   assert!(source::WorksheetCandidateAllocation::handback(&mut output,&mut released_slot,&mut effect(grant,2,2)).result.is_err());
   assert!(output.is_some()&&released_slot.is_none());
   assert!(source::WorksheetCandidateAllocation::handback(&mut output,&mut released_slot,&mut effect(grant,1,1)).result.unwrap().is_none());
   assert!(source::WorksheetCandidateAllocation::handback(&mut output,&mut released_slot,&mut effect(grant,2,1)).result.unwrap().is_some());
   assert!(output.is_none()&&released_slot.unwrap().is_none());
  }
  else {assert!(output.is_none());}
  let mut released=0;
  let mut n=0;
  while !owner.terminal_is_empty(){
   let grant=owner.close_demand();let required=owner.close_work_demand();
   assert!(owner.close(&mut effect(grant,required,2)).result.is_err());
   let turn=owner.close(&mut effect(grant,required,1));
   assert_eq!(turn.work,required as u128);
   released+=turn.result.unwrap().progress().released_bytes;
   n+=1;assert!(n<=3);
  }
  assert_eq!(released,if cut==4{0}else{actual.unwrap_or(0)});
 }
}
'''.replace("NATIVE",native).replace("SOURCE",str(source.resolve()))
with tempfile.TemporaryDirectory(prefix="candidate-slot-",dir=ticket / "🗑️generated") as directory:
    src=Path(directory)/"law.rs"
    src.write_text(law)
    exe=src.with_suffix("")
    subprocess.run([shutil.which("rustc"),"--edition=2024","-A","warnings",str(src),"-o",str(exe)],check=True,timeout=30)
    subprocess.run([str(exe)],check=True,timeout=10)
print("Actual framework storage reserves, moves and retires the XLSX candidate slot under exact original grants.")
