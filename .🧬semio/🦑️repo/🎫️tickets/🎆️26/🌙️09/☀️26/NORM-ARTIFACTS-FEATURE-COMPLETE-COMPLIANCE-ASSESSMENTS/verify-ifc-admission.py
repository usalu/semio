"""🪪 Compile IFC authority admission against compatible runtime interface stubs."""
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
source = next((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*/✏️editor/📤️ifc-admission/🦀️.rs"))
out = ticket / "🗑️generated/ifc-admission"
out.mkdir(parents=True, exist_ok=True)
probe = out / "probe.rs"
probe.write_text(r'''
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_norm_iso16757_model;
extern crate self as semio_s_artifact_norm_iso16757_checks_common;
extern crate self as semio_plugin;
pub struct Iso16757Snapshot;
pub trait ArtifactOwnedValueRetirementFactory<T> {}
#[derive(Default)] pub struct RetirementDemand { pub copy_bytes:usize, pub depth:usize }
#[derive(Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize}
pub enum RetainedCloneStep { Progress(RetainedCloneProgress) }
pub struct RetainedWorkOutcome<T = RetainedCloneStep> { pub result: Result<T,ValueError>, pub work:u128 }
pub enum ValueRefusalKind { InvariantViolated }
#[derive(Debug)] pub struct ValueError; impl ValueError { pub fn literal(_: ValueRefusalKind, _: &'static str)->Self{Self} }
#[derive(Debug)] pub struct OriginalTurnFailure; impl From<ValueError> for OriginalTurnFailure { fn from(_:ValueError)->Self{Self} }
#[derive(Clone,Copy)] pub struct Grant;
pub struct RetainedAllocationEffect<'a> { pub work:u128, pub marker:std::marker::PhantomData<&'a ()> }
pub struct Parent;
impl Parent { pub fn validate_borrowed_context(&self, _: &StepContext<'_>) -> Result<(),OriginalTurnFailure>{Ok(())} }
pub struct StepContext<'a> { pub funded:bool, pub cancelled:bool, pub marker:std::marker::PhantomData<&'a ()> }
impl StepContext<'_> {
 pub fn original_source_parent(&self)->Result<Parent,OriginalTurnFailure>{Ok(Parent)}
 pub fn is_cancelled(&self)->bool{self.cancelled} pub fn should_yield(&self)->bool{self.cancelled}
 pub fn retirement_should_yield(&self)->bool{false}
 pub fn consume_retained(&mut self,_:RetainedCloneProgress)->Result<(),ValueError>{Ok(())}
 pub fn consume_fuel(&mut self,_:u64){}
 pub fn fuel_remaining(&self)->u64{100} pub fn retained_work_can_enter(&self,_:RetirementDemand)->bool{self.funded}
 pub fn retained_grant(&self)->Grant{Grant} pub fn original_source_turn_identity(&self)->Option<u8>{None}
 pub fn with_original_effect<R>(&mut self,_:Grant, f:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{let mut e=RetainedAllocationEffect{work:0,marker:std::marker::PhantomData};let r=f(self,&mut e);Ok(Some((r,e.work)))}
 pub fn with_original_source_effect<R>(&mut self,g:Grant,f:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{self.with_original_effect(g,f)}
}
pub fn receive_original_retained_work(_: &mut StepContext<'_>, turn:RetainedWorkOutcome)->Result<RetainedCloneStep,OriginalTurnFailure>{turn.result.map_err(Into::into)}
pub mod app {pub struct ArtifactOutputChunks; impl ArtifactOutputChunks {pub const MAXIMUM_TOTAL_BYTES:usize=4096;}}
pub mod ifc_source {
 pub struct IfcSnapshotSource(pub crate::store::os_store::snapshot_read::CapturedSnapshotSource<crate::Iso16757Snapshot>);
 impl IfcSnapshotSource {pub fn new(source:crate::store::os_store::snapshot_read::CapturedSnapshotSource<crate::Iso16757Snapshot>)->Self{Self(source)}}
 pub struct IfcAuthorityRead(pub crate::store::os_store::snapshot_read::SnapshotRead<crate::Iso16757Snapshot>);
 impl IfcAuthorityRead {pub fn new(read:crate::store::os_store::snapshot_read::SnapshotRead<crate::Iso16757Snapshot>)->Self{Self(read)}}
 pub struct IfcRetainedExport(pub crate::part_libraries::part_5::IfcExportJob<IfcSnapshotSource>);
 impl IfcRetainedExport {pub fn new(job:crate::part_libraries::part_5::IfcExportJob<IfcSnapshotSource>)->Result<Self,(crate::ValueError,crate::part_libraries::part_5::IfcExportJob<IfcSnapshotSource>)>{Ok(Self(job))}}
}
pub mod part_libraries {pub mod part_5 {pub struct IfcExportJob<T>(pub T);impl<T> IfcExportJob<T>{pub fn new(source:T,_:usize)->Self{Self(source)}}}}
pub mod store {pub mod os_store {pub mod snapshot_read {
 use crate::*; use std::sync::Arc;
 pub struct SnapshotRead<T> {pub root:Arc<T>,pub registry:usize,pub valid:bool}
 impl<T> SnapshotRead<T> {
  pub fn get(&self)->&T{&self.root}
  pub fn lease_identity(&self)->Option<(usize,u16,u64)>{Some((self.registry,1,1))}
  pub fn commit_authority_matches(&self,g:u64,r:[u8;32])->bool{self.valid && g==7 && r==[3;32]}
  pub fn duplicate_original_demands()->RetirementDemand{RetirementDemand::default()}
  pub fn duplicate_original(&self,out:&mut Option<Self>,_:Grant)->RetainedWorkOutcome<RetainedCloneProgress>{*out=Some(Self{root:self.root.clone(),registry:self.registry,valid:self.valid});RetainedWorkOutcome{result:Ok(RetainedCloneProgress::default()),work:1}}
 }
 pub struct CapturedSnapshotSource<T>(pub Arc<T>);
 impl<T> CapturedSnapshotSource<T>{
  pub fn get(&self)->&T{&self.0}
  pub fn constructor_demand()->RetirementDemand{RetirementDemand::default()}
  pub fn constructor_work_demand(_: &Option<SnapshotRead<T>>)->u64{2}
  pub fn admit(source:&mut Option<SnapshotRead<T>>,_:&Arc<dyn ArtifactOwnedValueRetirementFactory<T>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(Self,RetainedCloneProgress)>>{effect.work+=2;RetainedWorkOutcome{result:Ok(source.take().map(|s|(Self(s.root),RetainedCloneProgress::default()))),work:2}}
 }
}}}
''' + f'#[path = {str(source)!r}] mod admission;\n'.replace("'", '"') + r'''
fn main(){
 use store::os_store::snapshot_read::*;
 struct Factory; impl ArtifactOwnedValueRetirementFactory<Iso16757Snapshot> for Factory {}
 let issuer:std::sync::Arc<dyn ArtifactOwnedValueRetirementFactory<Iso16757Snapshot>>=std::sync::Arc::new(Factory);
 let root=std::sync::Arc::new(Iso16757Snapshot);
 let foreign=SnapshotRead{root:root.clone(),registry:2,valid:true};
 let mut source=Some(SnapshotRead{root:root.clone(),registry:1,valid:true});
 let mut authority=None; let mut captured=None;
 let mut cx=StepContext{funded:false,cancelled:false,marker:std::marker::PhantomData};
 assert!(!admission::duplicate_authority(source.as_ref().unwrap(),&mut authority,7,[3;32],&mut cx).unwrap());
 assert!(authority.is_none());
 cx.funded=true;
 assert!(admission::duplicate_authority(source.as_ref().unwrap(),&mut authority,7,[3;32],&mut cx).unwrap());
 assert!(admission::capture_source(&mut source,&foreign,&mut captured,&issuer,7,[3;32],&mut cx).is_err());
 assert!(source.is_some() && captured.is_none());
 cx.funded=false;
 assert!(!admission::capture_source(&mut source,authority.as_ref().unwrap(),&mut captured,&issuer,7,[3;32],&mut cx).unwrap());
 assert!(source.is_some() && captured.is_none());
 cx.funded=true;
 assert!(admission::capture_source(&mut source,authority.as_ref().unwrap(),&mut captured,&issuer,7,[3;32],&mut cx).unwrap());
 assert!(source.is_none()); assert!(std::ptr::eq(captured.as_ref().unwrap().get(),authority.as_ref().unwrap().get()));
 assert!(admission::capture_source(&mut source,authority.as_ref().unwrap(),&mut captured,&issuer,7,[3;32],&mut cx).is_err());
 let mut job=None;let mut owner=None;let mut authority_owner=None;
 cx.funded=false;
 assert!(!admission::prepare_job(&mut captured,authority.as_ref().unwrap(),&mut job,4096,7,[3;32],&mut cx).unwrap());
 assert!(captured.is_some() && job.is_none());
 cx.funded=true;
 assert!(admission::prepare_job(&mut captured,authority.as_ref().unwrap(),&mut job,0,7,[3;32],&mut cx).is_err());
 assert!(admission::prepare_job(&mut captured,authority.as_ref().unwrap(),&mut job,4096,8,[3;32],&mut cx).is_err());
 assert!(captured.is_some() && job.is_none());
 assert!(admission::prepare_job(&mut captured,authority.as_ref().unwrap(),&mut job,4096,7,[3;32],&mut cx).unwrap());
 assert!(captured.is_none() && job.is_some());
 cx.cancelled=true;
 assert!(admission::duplicate_authority(authority.as_ref().unwrap(),&mut None,7,[3;32],&mut cx).is_err());
 let mut interrupted=Some(CapturedSnapshotSource(root.clone())); let mut captured_owner=None;
 assert!(admission::own_captured(&mut interrupted,&mut captured_owner,&mut cx).unwrap());
 assert!(interrupted.is_none() && captured_owner.is_some());
 cx.funded=false;
 assert!(!admission::own_job(&mut job,&mut owner,&mut cx).unwrap());
 assert!(job.is_some() && owner.is_none());
 cx.funded=true;
 assert!(admission::own_job(&mut job,&mut owner,&mut cx).unwrap());
 assert!(admission::own_authority(&mut authority,&mut authority_owner,&mut cx).unwrap());
 assert!(job.is_none() && authority.is_none() && owner.is_some() && authority_owner.is_some());
}
''')
compiler = sys.argv[1:] or ["repo", "tools", "exec", "--light", "rustc", "--"]
subprocess.run(compiler + ["--edition", "2024", str(probe), "-o", str(out / "probe")], check=True, cwd=root)
subprocess.run([out / "probe"], check=True, cwd=root)
print("IFC authority and captured-source admission preserved identity, grants and custody.")
