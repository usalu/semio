"""📸 Compile and exercise the production IFC snapshot adapter against host interface stubs."""
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
source = next((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*/✏️editor/📤️ifc-source/🦀️.rs"))
out = ticket / "🗑️generated/ifc-snapshot-source"
out.mkdir(parents=True, exist_ok=True)
probe = out / "probe.rs"
witness_source = out / "ifc-source.rs"
witness_source.write_text(source.read_text().replace("#[derive(semio_framework_value::RetireOwned)]", ""))
probe.write_text(r'''
extern crate self as semio_s_artifact_norm_iso16757_checks_common;
extern crate self as semio_s_artifact_norm_iso16757_model;
extern crate self as semio_framework_value;
extern crate self as semio_framework_job;
pub mod part_1 { pub struct Catalogue(pub u32); }
pub struct Iso16757Snapshot { pub catalogue: part_1::Catalogue }
pub mod part_libraries { pub mod part_5 {
 pub trait IfcCatalogueSource { fn catalogue(&self) -> &crate::part_1::Catalogue; }
 pub struct ByteProgress { pub byte:Option<u8>,pub complete:bool }
 pub struct IfcExportJob<S> { pub source:S, pub streaming:bool, pub next:u8 }
 impl<S> IfcExportJob<S> {
  pub fn source(&self)->Option<&S>{Some(&self.source)} pub fn is_streaming(&self)->bool{self.streaming}
  pub fn begin_streaming(&mut self)->Result<(),()>{self.streaming=true;Ok(())}
  pub fn stream_step(&mut self)->Result<ByteProgress,()>{self.next+=1;Ok(ByteProgress{byte:Some(42),complete:self.next==1})}
 }
} }
pub trait ErasedSnapshotRetirement {}
pub struct Child; impl ErasedSnapshotRetirement for Child {}
#[derive(Default)] pub struct RetirementDemand {pub tag:u8,pub copy_bytes:usize,pub depth:usize}
pub enum ValueRefusalKind { InvariantViolated, InvalidValue }
pub struct ValueError; impl ValueError {pub fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self}}
#[derive(Debug)] pub struct OriginalTurnFailure; impl From<ValueError> for OriginalTurnFailure {fn from(_:ValueError)->Self{Self}}
#[derive(Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize}
pub struct Parent; impl Parent {pub fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),OriginalTurnFailure>{Ok(())}}
pub struct StepContext<'a>{pub funded:bool,pub cancelled:bool,pub paid:usize,pub marker:std::marker::PhantomData<&'a ()>}
impl StepContext<'_>{
 pub fn original_source_parent(&self)->Result<Parent,OriginalTurnFailure>{Ok(Parent)} pub fn is_cancelled(&self)->bool{self.cancelled}
 pub fn should_yield(&self)->bool{false} pub fn fuel_remaining(&self)->u64{100} pub fn retained_work_can_enter(&self,_:RetirementDemand)->bool{self.funded}
 pub fn consume_retained(&mut self,p:RetainedCloneProgress)->Result<(),ValueError>{self.paid+=p.copied_bytes;Ok(())} pub fn consume_fuel(&mut self,_:u64){}
}
#[derive(Default)] pub struct Progress;
pub enum RetainedCloneStep { Progress(Progress) }
pub struct RetainedWorkOutcome<T = RetainedCloneStep, E = ValueError> { pub result: Result<T,E>, pub work: u128 }
pub enum RetainedWorkPoll<T = RetainedCloneStep, E = OriginalRetirementFailure> { Complete(RetainedWorkOutcome<T,E>) }
pub struct OriginalRetirementFailure; impl OriginalRetirementFailure { pub fn from_primary(_: ValueError) -> Self { Self } }
pub trait ArtifactOwnedValueRetirementFactory<T> {}
pub type OriginalRetirementPoll = RetainedWorkPoll;
pub mod retirement { pub mod controlled {
 pub struct ControlledRetirement<T>(pub Option<T>);
 impl<T> ControlledRetirement<T> {
  pub fn new(value:T)->Result<Self,(crate::ValueError,T)>{Ok(Self(Some(value)))}
  pub fn empty()->Self{Self(None)}
  pub fn retain(value:T)->Self{Self(Some(value))}
  pub fn original_mut(&mut self)->Option<&mut T>{self.0.as_mut()}
  pub fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(u64::from(self.0.is_some()))}
  pub fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{Ok(crate::RetirementDemand{tag:3,..Default::default()})}
  pub fn step(&mut self,_:usize,_:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.0.take();crate::RetainedWorkPoll::Complete(crate::RetainedWorkOutcome{result:Ok(crate::RetainedCloneStep::Progress(crate::Progress)),work:1})}
  pub fn terminal_is_empty(&self)->bool{self.0.is_none()}
 }
 impl<T> crate::ErasedSnapshotRetirement for ControlledRetirement<T>{}
} }
pub struct Grant { pub maximum_copy_bytes: usize }
pub struct RetainedAllocationEffect<'a> { pub grant: Grant, pub marker: std::marker::PhantomData<&'a ()> }
impl RetainedAllocationEffect<'_> { pub fn grant(&self) -> &Grant { &self.grant } }
pub mod store { pub mod os_store { pub mod snapshot_read {
    use crate::*;
    pub struct CapturedSnapshotSource<T>(pub std::sync::Arc<T>);
    impl<T> CapturedSnapshotSource<T> {
        pub fn get(&self) -> &T { &self.0 }
        pub fn constructor_demand()->RetirementDemand { RetirementDemand{tag:4,..Default::default()} }
        pub fn constructor_work_demand(read:&Option<SnapshotRead<T>>)->u64 { if read.is_some(){2}else{0} }
        pub fn admit(read:&mut Option<SnapshotRead<T>>, _: &std::sync::Arc<dyn ArtifactOwnedValueRetirementFactory<T>>, _: &mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(Self,Progress)>> {
            RetainedWorkOutcome{result:Ok(read.take().map(|read|(Self(read.0),Progress))),work:2}
        }
    }
    pub struct SnapshotRead<T>(pub std::sync::Arc<T>);
    impl<T> SnapshotRead<T> {
        pub fn get(&self) -> &T { &self.0 }
        pub fn commit_authority_matches(&self, generation: u64, revision: [u8;32]) -> bool { generation == 7 && revision == [3;32] }
    }
    pub fn artifact_retirement_owned_birth_demands<T>(r: &Option<T>) -> Result<RetirementDemand, ValueError> { Ok(RetirementDemand{tag:if r.is_some() {1} else {0},..Default::default()}) }
    pub fn artifact_retirement_box_demands(_: &Box<dyn ErasedSnapshotRetirement>, _: usize) -> Result<RetirementDemand, ValueError> { Ok(RetirementDemand{tag:2,..Default::default()}) }
    pub fn artifact_retirement_admit_owned<T>(r: &mut Option<T>, c: &mut Option<Box<dyn ErasedSnapshotRetirement>>, _: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        if r.take().is_some() { *c = Some(Box::new(Child)); } RetainedWorkOutcome { result:Ok(RetainedCloneStep::Progress(Progress)), work:1 }
    }
    pub fn artifact_retirement_box_close_step(c: &mut Option<Box<dyn ErasedSnapshotRetirement>>, _: usize, _: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome { c.take(); RetainedWorkOutcome { result:Ok(RetainedCloneStep::Progress(Progress)), work:2 } }
} } }
''' + f'#[path = {str(witness_source)!r}] mod adapter;\n'.replace("'", '"') + r'''
use part_libraries::part_5::IfcCatalogueSource;
fn main() {
    use store::os_store::snapshot_read::{CapturedSnapshotSource, SnapshotRead};
    let snapshot = std::sync::Arc::new(Iso16757Snapshot { catalogue: part_1::Catalogue(19) });
    let read = SnapshotRead(snapshot.clone());
    let other = SnapshotRead(std::sync::Arc::new(Iso16757Snapshot { catalogue: part_1::Catalogue(19) }));
    let mut source = adapter::IfcSnapshotSource::new(CapturedSnapshotSource(snapshot));
    assert!(source.authority_matches(&read, 7, [3;32]));
    assert!(!source.authority_matches(&read, 8, [3;32]));
    assert!(!source.authority_matches(&read, 7, [4;32]));
    assert!(!source.authority_matches(&other, 7, [3;32]));
    assert_eq!(source.catalogue().0, 19);
    assert!(!source.terminal_is_empty());
    let mut effect = RetainedAllocationEffect { grant: Grant { maximum_copy_bytes: 32 }, marker: std::marker::PhantomData };
    assert_eq!(source.close_demands(32).ok().unwrap().tag, 1);
    assert_eq!(source.close_step(&mut effect).work, 1);
    assert!(!source.terminal_is_empty());
    assert!(!source.authority_matches(&read, 7, [3;32]));
    assert_eq!(source.close_demands(32).ok().unwrap().tag, 2);
    assert_eq!(source.close_step(&mut effect).work, 2);
    assert!(source.terminal_is_empty());
    let live = adapter::IfcSnapshotSource::new(CapturedSnapshotSource(read.0.clone()));
    let mut job = adapter::IfcRetainedExport::new(part_libraries::part_5::IfcExportJob { source:live, streaming:false, next:0 }).ok().unwrap();
    let mut byte=None;
    let mut cx=StepContext{funded:false,cancelled:false,paid:0,marker:std::marker::PhantomData};
    assert!(matches!(job.step_serialization_original(&read,7,[3;32],&mut byte,&mut cx).unwrap(), adapter::IfcOriginalByteStep::Pending));
    cx.funded=true;
    assert!(matches!(job.step_serialization_original(&read,7,[3;32],&mut byte,&mut cx).unwrap(), adapter::IfcOriginalByteStep::Progress));
    assert!(matches!(job.step_serialization_original(&read,7,[3;32],&mut byte,&mut cx).unwrap(), adapter::IfcOriginalByteStep::Complete));
    assert_eq!(byte,Some(42)); assert_eq!(cx.paid,1);
    assert!(job.step_serialization_original(&read,7,[3;32],&mut byte,&mut cx).is_err());
    assert!(job.job_mut().is_some());
    job.begin_close();
    assert!(job.job_mut().is_none());
    assert!(!job.terminal_is_empty());
    assert_eq!(job.close_demands(32).ok().unwrap().tag, 3);
    job.close_step(32, &mut effect);
    assert!(job.terminal_is_empty());
    struct Factory; impl ArtifactOwnedValueRetirementFactory<Iso16757Snapshot> for Factory {}
    let factory: std::sync::Arc<dyn ArtifactOwnedValueRetirementFactory<Iso16757Snapshot>> = std::sync::Arc::new(Factory);
    let mut authority = adapter::IfcAuthorityRead::new(read);
    assert!(authority.read().is_some());
    assert_eq!(authority.close_demands(32).ok().unwrap().tag, 4);
    assert_eq!(authority.close_work(32).ok().unwrap(), 2);
    authority.close_step(32, &factory, &mut effect);
    assert!(authority.read().is_none());
    assert!(!authority.terminal_is_empty());
    authority.close_step(32, &factory, &mut effect);
    assert!(authority.terminal_is_empty());
}
''')
compiler = sys.argv[1:] or ["repo", "tools", "exec", "--light", "rustc", "--"]
subprocess.run(compiler + ["--edition", "2024", str(probe), "-o", str(out / "probe")], check=True, cwd=root)
subprocess.run([out / "probe"], check=True, cwd=root)
print("IFC snapshot source verified exact-root authority and forwarded retirement steps.")
