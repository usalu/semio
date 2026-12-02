"""🧪 Exercise prepared source custody with API-shaped Store and job test doubles."""
from pathlib import Path
import subprocess,shutil,tempfile
ticket=Path(__file__).parent
ns={"__file__":str(ticket/"xlsx-identity-phase14-real-harness.py")}
setup=(ticket/"xlsx-identity-phase14-real-harness.py").read_text().split("\nmain=r'''")[0]
exec(compile(setup,str(ticket/"xlsx-identity-phase14-real-harness.py"),"exec"),ns)
scope=ns["scope"]
header=scope["header"].replace("#![allow(dead_code,private_interfaces)]","")
for old,new in (("struct XlsxSnapshot{","pub struct XlsxSnapshot{"),("struct SnapshotRead<T>{","pub struct SnapshotRead<T>{"),("trait ArtifactApp{","pub trait ArtifactApp{"),("struct ArtifactCommandInputs<'a,A:ArtifactApp>{","pub struct ArtifactCommandInputs<'a,A:ArtifactApp>{snapshot_read:SnapshotInput<'a,A::Snapshot>,"),("struct RetirementDemand{","pub struct RetirementDemand{"),("struct ValueError;","pub struct ValueError;"),("struct OriginalTurnFailure;","pub struct OriginalTurnFailure;"),("struct StepContext<'a>{","pub struct StepContext<'a>{")):
 assert old in header,old
 header=header.replace(old,new)
meter=ns["meter_stub"].replace("struct RetainedCloneProgress{","pub struct RetainedCloneProgress{").replace("struct Effect;impl Effect","pub struct Effect;impl Effect")
meter=meter.replace("fn retained_grant(&self){}","fn retained_grant(&self)->Grant{Grant{maximum_copy_bytes:self.copy,maximum_items:if self.funded {3}else{0}}}")
meter=meter.replace("(&mut self,_:(),f:","(&mut self,_:Grant,f:")
aliases=r'''
extern crate self as semio_plugin;
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_inferences;
extern crate self as store;
pub mod retained_command{pub use crate::ArtifactCommandInputs;}
pub mod retained_clone{pub use crate::RetainedCloneProgress;}
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{
pub mod snapshot{pub use crate::XlsxSnapshot;}
pub mod inferences{pub mod cell_address{pub use crate::WorksheetAddressCursor;}}
}}}}}
pub mod os_store{pub mod snapshot_read{
pub use crate::{SnapshotRead,artifact_retirement_owned_birth_demands,artifact_retirement_admit_owned,artifact_retirement_box_demands,artifact_retirement_box_close_step};
}}
'''
stub=r'''
use std::cell::RefCell;
#[derive(Clone,Copy)] struct Grant{maximum_copy_bytes:usize,maximum_items:usize}
impl Effect{fn grant(&self)->Grant{Grant{maximum_copy_bytes:usize::MAX,maximum_items:3}}}
struct SnapshotInput<'a,T>{original:&'a RefCell<Option<SnapshotRead<T>>>}
impl<T> SnapshotInput<'_,T>{fn take_current(&self,g:u64,r:[u8;32],cx:&mut StepContext<'_>)->Result<Option<SnapshotRead<T>>,OriginalTurnFailure>{if cx.fuel==0||!cx.funded{return Ok(None)};let mut value=self.original.borrow_mut();if !value.as_ref().is_some_and(|v|v.commit_authority_matches(g,r)){return Err(OriginalTurnFailure)}cx.fuel-=1;cx.charged+=1;Ok(value.take())}}
pub trait ErasedSnapshotRetirement:Send{} struct Pending;impl ErasedSnapshotRetirement for Pending{}
pub struct RetainedWorkOutcome{result:Result<(),ValueError>,work:u64}
pub enum RetainedWorkPoll{Complete(RetainedWorkOutcome)}
pub enum InteractiveJobCloseStep{Progress,Complete}
pub fn artifact_retirement_owned_birth_demands<T>(_:&Option<T>)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
pub fn artifact_retirement_box_demands(_:&Box<dyn ErasedSnapshotRetirement>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
pub fn artifact_retirement_admit_owned<T>(pending:&mut Option<T>,active:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:&mut Effect)->RetainedWorkOutcome{assert!(pending.take().is_some());*active=Some(Box::new(Pending));RetainedWorkOutcome{result:Ok(()),work:1}}
pub fn artifact_retirement_box_close_step(active:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:usize,_:&mut Effect)->RetainedWorkPoll{assert!(active.take().is_some());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(()),work:1})}
pub fn close_original_source_effect_step(_:&mut StepContext<'_>,_:RetirementDemand,f:impl FnOnce(&mut Effect)->RetainedWorkPoll)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{let RetainedWorkPoll::Complete(out)=f(&mut Effect);out.result.map_err(|_|OriginalTurnFailure)?;Ok(InteractiveJobCloseStep::Progress)}
pub struct WorksheetAddressCursor;
pub struct Target<'a>{root:&'a XmlNode}
impl<'a> Target<'a>{fn part_index(&self)->usize{1} fn root(&self)->&'a XmlNode{self.root} fn path(&self)->[usize;1]{[4]}}
impl WorksheetAddressCursor{fn revision_target<'a>(&self,s:&'a Arc<XlsxSnapshot>)->Result<Option<Target<'a>>,&'static str>{Ok(Some(Target{root:s.xml_parts[1].document.root.as_ref().unwrap()}))}}
'''
main=r'''
type WorksheetIdentityCursor=Identity;
fn context(copy:usize,retiring:bool)->StepContext<'static>{StepContext{funded:true,copy,fuel:1,charged:0,retiring,marker:std::marker::PhantomData}}
fn main(){
let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:None}},Part{document:Document{root:Some(FIXTURE)}}]});
let live=Arc::new(AtomicBool::new(true));let op=Operation{generation:12,canonical_base_revision:[7;32]};
let read=SnapshotRead{owner:Arc::clone(&owner),live:Arc::clone(&live),generation:12,revision:[7;32],lease:71};let original=RefCell::new(Some(read));
let input=ArtifactCommandInputs::<App>{snapshot:owner.as_ref(),snapshot_owner:Some(&owner),operation:&op,snapshot_read:SnapshotInput{original:&original}};
let mut custody=store_custody::Phase14StoreCustody::empty();
assert!(!custody.take_current(&input,&mut context(0,false)).unwrap());assert!(original.borrow().is_some());
assert!(custody.take_current(&input,&mut context(usize::MAX,false)).unwrap());assert!(original.borrow().is_none());
assert!(custody.prepare(&input,&mut context(usize::MAX,false)).unwrap());assert_eq!(custody.target(&WorksheetAddressCursor,&input).unwrap(),Some((1,[4])));
let mut source=None;assert!(custody.take_source(&mut source,&mut context(usize::MAX,false)).unwrap());assert!(!custody.is_empty());assert!(custody.close_demands(0).is_err());
let foreign=SnapshotRead{owner:Arc::clone(&owner),live:Arc::clone(&live),generation:12,revision:[7;32],lease:72};let mut wrong=Some(phase14_adapter::Phase14Source::capture(foreign,&input).ok().unwrap());
assert!(custody.return_source(&mut wrong,&mut context(usize::MAX,true)).is_err());assert!(wrong.is_some());
assert!(!custody.return_source(&mut source,&mut context(0,true)).unwrap());assert!(source.is_some());
live.store(false,Ordering::SeqCst);assert!(custody.return_source(&mut source,&mut context(usize::MAX,true)).unwrap());assert!(source.is_none());
let mut cx=context(usize::MAX,true);custody.close_step(&mut cx).unwrap();assert!(!custody.is_empty());custody.close_step(&mut cx).unwrap();assert!(custody.is_empty());println!("paid Store custody, wrong lease and two-step retirement matched");
}
'''.replace("FIXTURE",scope["fixture_expr"])
mods='\n#[path = "'+str(ns["stage"].resolve())+'"] mod gate;\nuse gate as phase14_cut;\n#[path = "'+str(ns["handoff"].resolve())+'"] mod phase14_handoff;\n#[path = "'+str(ns["adapter"].resolve())+'"] mod phase14_adapter;\n#[path = "'+str((ticket/"xlsx-identity-phase14-store-custody-stage.rs").resolve())+'"] mod store_custody;\n'
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 source=Path(d)/"store.rs";binary=Path(d)/"store";source.write_text(aliases+header+mods+scope["address"][scope["start"]:scope["end"]]+meter+stub+ns["production_dispatch"]+main)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(source),"-o",str(binary)],check=True,timeout=30)
 subprocess.run([str(binary)],check=True,timeout=10)
