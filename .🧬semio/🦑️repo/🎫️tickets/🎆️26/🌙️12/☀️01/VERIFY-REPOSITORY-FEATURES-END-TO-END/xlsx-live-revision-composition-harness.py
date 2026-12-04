"""🧪 Run the live source/birth/driver with the extracted live worksheet worker."""
from pathlib import Path
import subprocess,shutil,tempfile,os
ticket=Path(__file__).parent
ns={"__file__":str(ticket/"xlsx-identity-phase14-owned-driver-harness.py")}
setup=(ticket/"xlsx-identity-phase14-owned-driver-harness.py").read_text().split("\nmain=r'''")[0]
exec(compile(setup,str(ticket/"xlsx-identity-phase14-owned-driver-harness.py"),"exec"),ns)
env=ns["env"];header=ns["header"];aliases=ns["aliases"]
aliases=aliases.replace("extern crate self as semio_plugin;","extern crate self as semio_plugin;\nextern crate self as semio_os_kernel;")
aliases=aliases.replace("pub mod retained_command{pub use crate::ArtifactCommandInputs;}","pub mod retained_command{pub use crate::{ArtifactCommandInputs,ArtifactCommandSnapshotRead};pub mod __job{pub use crate::{close_original_source_effect_step,receive_original_retained_work,InteractiveJobCloseStep,OriginalSourceBinding,OriginalTurnFailure,StepContext};}}")
aliases+='\npub mod os_store{pub mod snapshot_read{pub use crate::{SnapshotRead,artifact_retirement_owned_birth_demands,artifact_retirement_admit_owned,artifact_retirement_box_demands,artifact_retirement_box_close_step};}}\n'
header=header.replace("struct SnapshotRead<T>{","pub struct SnapshotRead<T>{")

header=header.replace("impl ValueError{fn invariant(_:&'static str)->Self{Self}}","impl ValueError{fn invariant(_:&'static str)->Self{Self}fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}")
header += r'''
use std::cell::RefCell;
impl Effect{fn grant(&self)->Grant{Grant{maximum_items:3,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:8}}}

#[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceBinding;
impl OriginalSourceBinding{fn borrow(_:&StepContext<'_>)->Self{Self}fn matches(&self,_:&StepContext<'_>)->bool{true}}
pub struct Parent;impl Parent{fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),OriginalTurnFailure>{Ok(())}}
impl StepContext<'_>{fn original_source_parent(&self)->Result<Parent,OriginalTurnFailure>{Ok(Parent)}fn retained_work_can_enter(&self,d:RetirementDemand)->bool{self.admit_work_step(d).unwrap()}}
pub struct ArtifactCommandSnapshotRead<'a,T>{original:Option<&'a RefCell<Option<SnapshotRead<T>>>>,operation:&'a Operation,source:Option<OriginalSourceBinding>}
impl<T> ArtifactCommandSnapshotRead<'_,T>{fn take_current(&self,g:u64,r:[u8;32],cx:&mut StepContext<'_>)->Result<Option<SnapshotRead<T>>,OriginalTurnFailure>{if cx.fuel==0{return Ok(None)};let mut v=self.original.unwrap().borrow_mut();if !v.as_ref().is_some_and(|x|x.commit_authority_matches(g,r)){return Err(OriginalTurnFailure)}cx.fuel-=1;Ok(v.take())}}
pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{result:Result<T,E>,work:u128}
pub enum RetainedWorkPoll{Complete(RetainedWorkOutcome)}
pub fn receive_original_retained_work(cx:&mut StepContext<'_>,turn:RetainedWorkOutcome)->Result<RetainedCloneStep,OriginalTurnFailure>{let value=turn.result?;cx.consume_retained(value.progress())?;cx.consume_fuel(turn.work as u64);Ok(value)}
pub trait ErasedSnapshotRetirement:Send{}struct Closing;impl ErasedSnapshotRetirement for Closing{}
pub enum InteractiveJobCloseStep{Progress}
pub fn artifact_retirement_owned_birth_demands<T>(_:&Option<T>)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
pub fn artifact_retirement_box_demands(_:&Box<dyn ErasedSnapshotRetirement>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
pub fn artifact_retirement_admit_owned<T>(v:&mut Option<T>,out:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:&mut Effect)->RetainedWorkOutcome{assert!(v.take().is_some());*out=Some(Box::new(Closing));RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:1}}
pub fn artifact_retirement_box_close_step(v:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:usize,_:&mut Effect)->RetainedWorkPoll{drop(v.take());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:1})}
pub fn close_original_source_effect_step(_:&mut StepContext<'_>,_:RetirementDemand,f:impl FnOnce(&mut Effect)->RetainedWorkPoll)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{let RetainedWorkPoll::Complete(out)=f(&mut Effect{work:0,actual:None});out.result?;Ok(InteractiveJobCloseStep::Progress)}
'''
stub=ns["stub"]
# The live method uses this bounded scheduling seam as well.
stub=stub.replace("fn check_snapshot(&self,s:&XlsxSnapshot)","fn retained_revision_pending(&self,s:&Arc<XlsxSnapshot>)->Result<bool,&'static str>{self.check_snapshot(s)?;Ok(self.identity.phase==14)}\nfn check_snapshot(&self,s:&XlsxSnapshot)")
main=r'''
use product_source::revision::{WorksheetRevisionAuthority,WorksheetRevisionDriver,WorksheetRevisionStep};
fn cx(copy:usize,capacity:usize,release:usize,retirement:bool)->StepContext<'static>{StepContext{funded:true,copy,capacity,release,items:3,total_items:3,fuel:1,charged:0,cancelled:false,retirement,reject_post:false,progress:RetainedCloneProgress::default(),marker:std::marker::PhantomData}}
fn main(){
 let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:None}},Part{document:Document{root:Some(FIXTURE)}}]});let live=Arc::new(AtomicBool::new(true));let op=Operation{generation:12,canonical_base_revision:[7;32]};
 let original=RefCell::new(Some(SnapshotRead{owner:Arc::clone(&owner),live:Arc::clone(&live),generation:12,revision:[7;32],lease:71}));let input=ArtifactCommandSnapshotRead{original:Some(&original),operation:&op,source:Some(OriginalSourceBinding)};
 let mut capture=product_source::WorksheetReadCapture::default();let mut result=None;
 assert!(capture.prepare(&input,12,[7;32],&owner,&mut cx(usize::MAX,0,0,false)).unwrap());
 assert!(capture.take(&input,12,[7;32],&owner,&mut result,&mut cx(usize::MAX,0,0,false)).unwrap());
 let source=result.unwrap();let mut authority=None;
 assert!(WorksheetRevisionAuthority::receive(&source,12,[7;32],&owner,&mut authority,&mut cx(usize::MAX,0,0,false)).unwrap());
 let mut seed=RevisionHashStream::default();seed.advance(b"prefix",6);
 let cursor=Box::new(WorksheetAddressCursor{identity:Identity{hash:seed,phase:14},snapshot:Some(Arc::downgrade(&owner)),closing:false,retained_revision_count:0});
 let mut pending=None;assert!(authority.as_ref().unwrap().pending(&cursor,12,[7;32],&owner,&mut pending,&mut cx(usize::MAX,0,0,false)).unwrap());assert_eq!(pending,Some(true));
 let control=Arc::new(std::sync::Mutex::new(RevisionPollTurn::default()));let mut cursor=Some(cursor);let mut source=Some(source);let mut worker_control=Some(Arc::clone(&control));
 let mut birth=product_source::future_birth::WorksheetFutureBirth::default();
 let d=product_source::future_birth::WorksheetFutureBirth::allocation_demand(&mut cursor,&mut source,&mut worker_control).unwrap();
 assert!(birth.allocate(&mut cursor,&mut source,&mut worker_control,12,[7;32],&owner,&mut cx(d.copy_bytes,d.capacity_bytes,0,false)).unwrap());
 let d=birth.publication_demand().unwrap();assert!(birth.publish(&mut cursor,&mut source,&mut worker_control,12,[7;32],&owner,&mut cx(d.copy_bytes,0,0,false)).unwrap());
 let mut future=None;assert!(birth.take_output(&mut future,&mut cx(usize::MAX,0,0,false)).unwrap());
 let mut control=Some(control);let mut driver=None;let mut birth_turn=cx(usize::MAX,0,0,false);birth_turn.items=1;
 assert!(WorksheetRevisionDriver::receive(&mut future,&mut control,&mut authority,&mut driver,&mut birth_turn).unwrap());
 let mut driver=driver.unwrap();let mut output=None;
 for _ in 0..100_000{let d=driver.demand().unwrap();let mut step=cx(d.copy_bytes,d.capacity_bytes,d.release_bytes,false);step.items=1;if driver.step(12,[7;32],&owner,&mut output,&mut step).unwrap()==WorksheetRevisionStep::Complete{break}}
 let mut owners=None;assert!(driver.take_parts(&output,&mut owners,&mut cx(usize::MAX,0,0,true)).unwrap());let(mut cursor,mut source,returned,outcome)=output.unwrap();assert!(outcome.is_ok());assert_eq!(source.lease(),Some((71,1,1)));assert_eq!(cursor.retained_revision_count,1);
 let mut owners=owners.unwrap();let d=owners.future_close_demand();assert!(owners.close_future(&mut cx(d.copy_bytes,0,d.release_bytes,true)).unwrap());let mut control=None;assert!(owners.take_control(&mut control,&mut cx(usize::MAX,0,0,true)).unwrap());assert!(Arc::ptr_eq(control.as_ref().unwrap(),&returned));drop(control);drop(returned);
 let mut close=None;assert!(source.begin_close(&mut close,&mut cx(usize::MAX,0,0,true)).unwrap());let mut close=close.unwrap();close.close_step(&mut cx(usize::MAX,0,0,true)).unwrap();close.close_step(&mut cx(usize::MAX,0,0,true)).unwrap();assert!(close.is_empty());
 println!("{}",cursor.identity.hash.revision());
}
'''.replace("FIXTURE",env["fixture_expr"])
source_file=next(Path("✏️s").glob("**/📕️xlsx/**/🧱️base/✏️editor/🧵️retained-source/🦀️.rs")).resolve()
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 source=Path(d)/"combined.rs";exe=Path(d)/"combined"
 source.write_text(aliases+header+'\n#[path = "'+str(source_file)+'"] mod product_source;\n'+env["address"][env["start"]:env["end"]]+stub+main)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(source),"-o",str(exe)],check=True,timeout=30)
 got=subprocess.check_output([str(exe)],text=True,timeout=30).strip();assert got==ns["expected"],(got,ns["expected"])
 print("live Store owner, paid driver and extracted revision matched:",got)
