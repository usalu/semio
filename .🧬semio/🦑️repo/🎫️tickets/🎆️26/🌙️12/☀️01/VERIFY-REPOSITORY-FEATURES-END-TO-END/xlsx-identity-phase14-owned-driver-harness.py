"""🧪 Exercise the owned runner against the extracted live worksheet revision method."""
from pathlib import Path
import subprocess,shutil,tempfile
from xml.dom import minidom
ticket=Path(__file__).parent
ns={"__file__":str(ticket/"xlsx-revision-poll-accounting-harness.py")}
setup=(ticket/"xlsx-revision-poll-accounting-harness.py").read_text().split("\nmain=r'''")[0]
exec(compile(setup,str(ticket/"xlsx-revision-poll-accounting-harness.py"),"exec"),ns)
env=ns["env"];header=ns["header"].replace("#![allow(dead_code,private_interfaces)]","")
header=header.replace("struct XlsxSnapshot{","pub struct XlsxSnapshot{").replace("trait ArtifactApp{","pub trait ArtifactApp{").replace("struct ArtifactCommandInputs<'a,A:ArtifactApp>{","pub struct ArtifactCommandInputs<'a,A:ArtifactApp>{").replace("struct RetirementDemand{","pub struct RetirementDemand{").replace("struct ValueError;","pub struct ValueError;").replace("struct OriginalTurnFailure;","pub struct OriginalTurnFailure;").replace("struct StepContext<'a>{","pub struct StepContext<'a>{").replace("struct RetainedCloneProgress{","pub struct RetainedCloneProgress{").replace("enum ValueRefusalKind {","pub enum ValueRefusalKind {AllocationFailed,")
header=header.replace("struct Effect{work:u128}", "struct Effect{work:u128,actual:Option<usize>}").replace("let mut e=Effect{work:0}", "let mut e=Effect{work:0,actual:None}").replace("impl Effect {fn performed", "impl Effect {fn actual(&mut self)->&mut Option<usize>{&mut self.actual} fn performed")
header += r'''
impl StepContext<'_>{
fn with_original_native_weak_parent<T:'static,R:Copy>(&mut self,_:&Arc<T>,run:impl FnOnce(&mut Self)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure>{run(self)}
fn return_original_native_weak<T:'static>(&mut self,weak:&mut Option<Weak<T>>)->Result<Option<RetainedCloneProgress>,OriginalTurnFailure>{weak.take();Ok(Some(RetainedCloneProgress::default()))}
}
'''
header=header.replace("enum ValueRefusalKind", "enum ValueRefusalKind")
header += r'''
impl StepContext<'_>{fn fuel_remaining(&self)->u64{self.fuel}}
#[derive(Clone,Copy)] pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
impl RetainedCloneStep{pub fn progress(self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>p}}}
pub struct WorkOutcome{result:Result<RetainedCloneStep,ValueError>}
pub fn shared_allocation_bytes<T>()->usize{std::alloc::Layout::new::<[usize;2]>().extend(std::alloc::Layout::new::<T>()).unwrap().0.pad_to_align().size()}
pub fn shared_uninitialized_demand<T>()->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:32,capacity_bytes:shared_allocation_bytes::<T>(),depth:1,..Default::default()})}
pub fn shared_uninitialized_work_demand()->u64{1}
pub fn try_uninitialized_arc_into<T>(slot:&mut Option<Arc<std::mem::MaybeUninit<T>>>,e:&mut Effect)->WorkOutcome{e.performed(1).unwrap();*e.actual()=Some(shared_allocation_bytes::<T>());*slot=Some(Arc::new_uninit());WorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:32,retained_capacity_bytes:shared_allocation_bytes::<T>(),released_bytes:0}))}}
pub fn uninitialized_arc_release_demand<T>(_:&Option<Arc<std::mem::MaybeUninit<T>>>)->RetirementDemand{RetirementDemand{copy_bytes:32,release_bytes:shared_allocation_bytes::<T>(),depth:1,..Default::default()}}
pub fn release_uninitialized_arc_from<T>(v:&mut Option<Arc<std::mem::MaybeUninit<T>>>,e:&mut Effect)->WorkOutcome{e.performed(1).unwrap();drop(v.take());WorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:32,retained_capacity_bytes:0,released_bytes:shared_allocation_bytes::<T>()}))}}
pub struct SharedArcPublication<T>{resident:Option<Arc<std::mem::MaybeUninit<T>>>,input:Option<T>,phase:u8}
impl<T> SharedArcPublication<T>{
pub fn is_empty(&self)->bool{self.phase==3}
pub fn next_demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:2*std::mem::size_of::<T>()+64,depth:1,..Default::default()})}
pub fn cancel_demand(&self)->Result<RetirementDemand,ValueError>{self.next_demand()}
pub fn advance(&mut self,out:&mut Option<Arc<T>>,e:&mut Effect)->WorkOutcome{e.performed(1).unwrap();match self.phase{0=>{assert!(Arc::get_mut(self.resident.as_mut().unwrap()).is_some());self.phase=1},1=>{Arc::get_mut(self.resident.as_mut().unwrap()).unwrap().write(self.input.take().unwrap());self.phase=2},2=>{*out=Some(unsafe{self.resident.take().unwrap().assume_init()});self.phase=3},_=>panic!()};WorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:2*std::mem::size_of::<T>()+64,retained_capacity_bytes:0,released_bytes:0}))}}
pub fn cancel(&mut self,source:&mut Option<Arc<std::mem::MaybeUninit<T>>>,input:&mut Option<T>,e:&mut Effect)->WorkOutcome{e.performed(1).unwrap();if self.phase==2{let p=Arc::get_mut(self.resident.as_mut().unwrap()).unwrap().as_ptr();self.input=Some(unsafe{p.read()});self.phase=1}else{*source=self.resident.take();*input=self.input.take();self.phase=3}WorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:2*std::mem::size_of::<T>()+64,retained_capacity_bytes:0,released_bytes:0}))}}
}
pub fn shared_publication_start_demand<T>()->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:2*std::mem::size_of::<T>()+64,depth:1,..Default::default()})}
pub fn shared_publication_start<T>(source:&mut Option<Arc<std::mem::MaybeUninit<T>>>,input:&mut Option<T>,state:&mut Option<SharedArcPublication<T>>,e:&mut Effect)->WorkOutcome{e.performed(1).unwrap();*state=Some(SharedArcPublication{resident:source.take(),input:input.take(),phase:0});WorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:2*std::mem::size_of::<T>()+64,retained_capacity_bytes:0,released_bytes:0}))}}

'''
base=next(Path("✏️s").glob("**/📕️xlsx/**/🗣️vocabulary/🧭️revision/🦀️.rs")).parent
for staged,live in (("xlsx-revision-stable-handle-stage.rs","🌿️stable-traversal/🦀️.rs"),("xlsx-revision-address-stable-stage.rs","🧭️stable-address/🦀️.rs"),("xlsx-revision-frame-pages-stage.rs","📚️frame-pages/🦀️.rs"),("xlsx-revision-pinned-source-stage.rs","🧷️original-poll/🦀️.rs")):
 header=header.replace(str((ticket/staged).resolve()),str((base/live).resolve()))
address=next(Path("✏️s").glob("**/📕️xlsx/**/💡️inferences/🧭️cell-address/🦀️.rs")).read_text()
a=address.index("    pub async fn into_retained_revision")
b=address.index("    /// ⏭️ Advances under separate",a)
method=address[a:b]
oracle=(ticket/"audit-xlsx-revision-address-stable.py").read_text()
exec(oracle[oracle.index("def length("):oracle.index("def string(")],env)
root=minidom.parseString(env["fixture"]["xml"]).documentElement
stream=b"prefix"+env["framing"](root)+(4).to_bytes(8,"little")+b"".join(env["framing"](c) for c in root.childNodes)+env["full"](root.childNodes[4])
h=0xcbf29ce484222325
for b in stream:h=((h^b)*0x100000001b3)&((1<<64)-1)
expected=f"{h:016x}"
aliases=r'''
extern crate self as semio_plugin;
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_mutations;
pub mod retained_command{pub use crate::ArtifactCommandInputs;}
pub mod retained_clone{pub use crate::RetainedCloneProgress;}
pub mod retirement{pub mod allocation_return{pub use crate::{shared_uninitialized_demand,shared_uninitialized_work_demand,try_uninitialized_arc_into,SharedArcPublication,shared_publication_start,shared_publication_start_demand,shared_allocation_bytes,uninitialized_arc_release_demand,release_uninitialized_arc_from};}}

pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{
pub mod snapshot{pub use crate::XlsxSnapshot;}
pub mod vocabulary{pub mod revision{pub use crate::future::RevisionPollTurn;}}
pub mod mutations{pub mod cell_address{pub use crate::WorksheetAddressCursor;}}
}}}}}
'''
stub=r'''
mod phase14_cut {
use super::*;
pub trait CutIdentity {fn phase(&self)->u8;fn part_and_data(&self)->Option<(usize,usize)>;fn take_stream(&mut self)->RevisionHashStream;fn install_stream_and_continue(&mut self,stream:RevisionHashStream);}
pub trait CutDispatch<S>:CutIdentity{type Turn<'a>;type Output;fn dispatch(&mut self,source:&S,turn:Self::Turn<'_>)->Self::Output;}
pub trait CutSource:Send+Sync{type Key:Copy+Eq+Send;fn key(&self)->Self::Key;fn current(&self)->bool;fn worksheet_root(&self,part:usize)->Option<&XmlNode>;}
}
mod phase14_handoff{use super::*;pub fn admit(cx:&mut StepContext<'_>,d:RetirementDemand,_:bool)->Result<bool,OriginalTurnFailure>{if !cx.admit_work_step(d)?{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,released_bytes:d.release_bytes})?;Ok(true)}}
use future::{RevisionPollTurn,poll_original_revision_seeded_guarded};
mod worksheet_identity{
use super::*;
#[derive(Clone,Copy)] pub struct WorksheetRevisionSelection{pub part:usize,pub child:usize,pub shared:bool}
impl WorksheetRevisionSelection{pub fn root(self,s:&XlsxSnapshot)->Option<&XmlNode>{s.xml_parts.get(self.part)?.document.root.as_ref()}}
impl AsRef<[usize]> for WorksheetRevisionSelection{fn as_ref(&self)->&[usize]{if self.shared{&[]}else{std::slice::from_ref(&self.child)}}}
}
struct Target{part:usize,path:[usize;1]}
impl Target{fn part_index(&self)->usize{self.part}fn path(&self)->[usize;1]{self.path}}
struct Identity{hash:RevisionHashStream,phase:u8}
impl Identity{
fn retained_revision_selection(&self,_:&XlsxSnapshot)->Result<Option<worksheet_identity::WorksheetRevisionSelection>,&'static str>{Ok((self.phase==14).then_some(worksheet_identity::WorksheetRevisionSelection{part:1,child:4,shared:false}))}
fn revision_seed(&self)->RevisionHashStream{self.hash}
fn worksheet_part_index(&self)->Option<usize>{Some(1)}
fn sheet_data_index(&self)->Option<usize>{Some(4)}
fn advance(&mut self,_:&XlsxSnapshot,_:&str,_:WorksheetIdentityPaths<'_>,_:&mut [RevisionTreeFrame],_:usize)->Result<(usize,WorksheetIdentityStatus),&'static str>{Ok((0,WorksheetIdentityStatus))}
fn install_retained_revision(&mut self,_:&XlsxSnapshot,_:worksheet_identity::WorksheetRevisionSelection,hash:RevisionHashStream)->Result<(),&'static str>{if self.phase!=14{return Err("started")};self.hash=hash;self.phase=15;Ok(())}
}
type WorksheetIdentityCursor=Identity;
struct WorksheetIdentityPaths<'a>{_bytes:&'a mut [u8]}
struct WorksheetIdentityStatus;
pub struct WorksheetAddressCursor{identity:Identity,snapshot:Option<Weak<XlsxSnapshot>>,closing:bool,retained_revision_count:u8}
impl WorksheetAddressCursor{
fn check_snapshot(&self,s:&XlsxSnapshot)->Result<(),&'static str>{if self.snapshot.as_ref().is_some_and(|w|std::ptr::eq(w.as_ptr(),s)){Ok(())}else{Err("different owner")}}
METHOD
}
'''.replace("METHOD",method)
main=r'''
use owned::{WorksheetRevisionDriver,WorksheetRevisionBinding,WorksheetRevisionStep};
fn input<'a>(owner:&'a Arc<XlsxSnapshot>,operation:&'a Operation)->ArtifactCommandInputs<'a,App>{ArtifactCommandInputs{snapshot:owner.as_ref(),snapshot_owner:Some(owner),operation}}
fn cx(copy:usize,capacity:usize,release:usize,retirement:bool)->StepContext<'static>{StepContext{funded:true,copy,capacity,release,items:3,total_items:3,fuel:1,charged:0,cancelled:false,retirement,reject_post:false,progress:RetainedCloneProgress::default(),marker:std::marker::PhantomData}}
fn run(mode:u8){
 let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:None}},Part{document:Document{root:Some(FIXTURE)}}]});let valid=Arc::new(AtomicBool::new(true));let op=Operation{generation:12,canonical_base_revision:[7;32]};
 let read=SnapshotRead{owner:Arc::clone(&owner),live:Arc::clone(&valid),generation:12,revision:[7;32],lease:71};
 let source=phase14_adapter::Phase14Source::capture(read,&input(&owner,&op)).ok().unwrap();
 let mut binding=None;assert!(!WorksheetRevisionBinding::capture_metered(&source,&input(&owner,&op),&mut cx(0,0,0,false),&mut binding).unwrap());
 assert!(WorksheetRevisionBinding::capture_metered(&source,&input(&owner,&op),&mut cx(1024,0,0,false),&mut binding).unwrap());let binding=binding.unwrap();
 let mut hash=RevisionHashStream::default();hash.advance(b"prefix",6);
 let cursor=WorksheetAddressCursor{identity:Identity{hash,phase:14},snapshot:Some(Arc::downgrade(&owner)),closing:false,retained_revision_count:0};
 let mut aborted=control_stage::ControlBirth::empty();let(d,_)=aborted.demand().unwrap();assert!(!aborted.step(&mut cx(d.copy_bytes,d.capacity_bytes,0,false)).unwrap());
 assert!(!aborted.close_step(&mut cx(0,0,0,true)).unwrap());
 assert!(!aborted.close_step(&mut cx(1024,0,d.capacity_bytes,true)).unwrap());
 assert!(aborted.close_step(&mut cx(1024,0,0,true)).unwrap());
 let mut control_birth=control_stage::ControlBirth::empty();let(d,_)=control_birth.demand().unwrap();
 assert!(!control_birth.step(&mut cx(d.copy_bytes,d.capacity_bytes-1,0,false)).unwrap());
 assert!(!control_birth.step(&mut cx(d.copy_bytes,d.capacity_bytes,0,false)).unwrap());
 for phase in 0..4{let(d,work)=control_birth.demand().unwrap();assert_eq!(work,1);
 let completed=control_birth.step(&mut cx(d.copy_bytes,d.capacity_bytes,0,false)).unwrap();assert_eq!(completed,phase==3);}
 let mut turns=None;assert!(control_birth.take_output(&mut cx(1024,0,0,false),&mut turns).unwrap());let turns=turns.unwrap();let mut second=None;assert!(control_stage::clone_control(&turns,&mut second,&mut cx(1024,0,0,false)).unwrap());let future_turns=second.unwrap();
 let mut cursor_slot=Some(Box::new(cursor));let mut source_slot=Some(source);let mut turn_slot=Some(future_turns);
 let mut abandoned={let factory=||owned::owned_worksheet_revision(cursor_slot.take().unwrap(),source_slot.take().unwrap(),turn_slot.take().unwrap());birth::FutureBirth::for_factory(&factory)};
 let d=abandoned.allocation_demand().unwrap();assert!(abandoned.allocate(&mut cx(d.copy_bytes,d.capacity_bytes,0,false)).unwrap());
 assert!(!abandoned.close_vacant(&mut cx(1024,0,d.capacity_bytes-1,true)).unwrap());
 assert!(abandoned.close_vacant(&mut cx(1024,0,d.capacity_bytes,true)).unwrap());
 assert!(cursor_slot.is_some()&&source_slot.is_some()&&turn_slot.is_some());
 let mut birth={let factory=||owned::owned_worksheet_revision(cursor_slot.take().unwrap(),source_slot.take().unwrap(),turn_slot.take().unwrap());birth::FutureBirth::for_factory(&factory)};
 let d=birth.allocation_demand().unwrap();assert!(!birth.allocate(&mut cx(d.copy_bytes,d.capacity_bytes-1,0,false)).unwrap());
 let mut refusal=cx(d.copy_bytes,d.capacity_bytes,0,false);refusal.reject_post=true;
 assert!(birth.allocate(&mut refusal).is_err());let mut candidate=None;assert!(!birth.take_output(&mut cx(1024,0,0,false),&mut candidate).unwrap());
 assert!(birth.allocate(&mut cx(d.copy_bytes,d.capacity_bytes,0,false)).unwrap());
 let publish=birth.publication_demand().unwrap();
 assert!(!birth.publish(&mut cx(publish.copy_bytes-1,0,0,false),||owned::owned_worksheet_revision(cursor_slot.take().unwrap(),source_slot.take().unwrap(),turn_slot.take().unwrap())).unwrap());
 assert!(cursor_slot.is_some()&&source_slot.is_some()&&turn_slot.is_some());
 assert!(birth.publish(&mut cx(publish.copy_bytes,0,0,false),||owned::owned_worksheet_revision(cursor_slot.take().unwrap(),source_slot.take().unwrap(),turn_slot.take().unwrap())).unwrap());
 assert!(birth.take_output(&mut cx(1024,0,0,false),&mut candidate).unwrap());let (future,layout)=candidate.unwrap();
 if mode==0 {eprintln!("future allocation {} publication copy quote {} output header {}",d.capacity_bytes,publish.copy_bytes,std::mem::size_of::<Option<owned::WorksheetRevisionOutput>>());}
 let mut driver=WorksheetRevisionDriver::from_prepared(future,layout,turns,binding).ok().unwrap();
 let mut output=None;let mut quoted=false;let mut closing=false;
 let demand=driver.work_demand().unwrap();let mut single=cx(demand.copy_bytes,demand.capacity_bytes,demand.release_bytes,false);single.items=1;
 assert_eq!(driver.step(&input(&owner,&op),&mut single,&mut output).unwrap(),WorksheetRevisionStep::Waiting);assert!(output.is_none());
 for index in 0..100_000{
  if mode==1&&index==50{valid.store(false,Ordering::SeqCst);driver.begin_close();closing=true;}
  let demand=driver.work_demand().unwrap();quoted|=demand.copy_bytes>std::mem::size_of::<Option<owned::WorksheetRevisionOutput>>();
  let mut context=cx(demand.copy_bytes,demand.capacity_bytes,demand.release_bytes,closing);
  match driver.step(&input(&owner,&op),&mut context,&mut output).unwrap(){
   WorksheetRevisionStep::Complete=>break,
   WorksheetRevisionStep::CloseRequired=>{driver.begin_close();closing=true;},
   _=>{}
  }
 }
 let (mut finished,control,mut binding)=driver.into_parts(&output).ok().unwrap();
 let (cursor,source,returned_turns,result)=output.expect("owned cursor did not return");
 let close=finished.close_demand();assert!(!finished.close_step(&mut cx(close.copy_bytes,0,close.release_bytes-1,true)).unwrap());
 assert!(finished.close_step(&mut cx(close.copy_bytes,0,close.release_bytes,true)).unwrap());
 assert!(binding.close_weak(&owner,&mut cx(0,0,0,true)).unwrap());
 let mut controls=control_stage::ControlClose::new(control,returned_turns).ok().unwrap();
 let close=controls.demand();assert!(!controls.step(&mut cx(close.copy_bytes,0,close.release_bytes,true)).unwrap());
 let close=controls.demand();assert!(!controls.step(&mut cx(close.copy_bytes,0,close.release_bytes-1,true)).unwrap());
 assert!(controls.step(&mut cx(close.copy_bytes,0,close.release_bytes,true)).unwrap());
 assert!(quoted);assert!(std::ptr::eq(source.snapshot(),owner.as_ref()));let read=source.into_read();assert_eq!(read.lease,71);
 if mode==0{assert!(result.is_ok());assert_eq!(cursor.identity.phase,15);println!("{}",cursor.identity.hash.revision());}
 else{assert!(result.is_err());assert!(cursor.closing);}

}
fn main(){run(0);run(1);}
'''.replace("FIXTURE",env["fixture_expr"])
driver=ticket/"xlsx-identity-phase14-owned-driver-stage.rs"
mods='\n#[path = "'+str(driver.resolve())+'"] mod owned;\n'
for name,file in (("phase14_adapter","xlsx-identity-phase14-adapter-stage.rs"),("birth","xlsx-identity-phase14-future-birth-stage.rs"),("control_stage","xlsx-identity-phase14-control-stage.rs")):
 mods += '\n#[path = "'+str((ticket/file).resolve())+'"] mod '+name+';\n'
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 source=Path(d)/"owned.rs";binary=Path(d)/"owned";source.write_text(aliases+header+"\nuse owned as owned_driver;\n"+mods+env["address"][env["start"]:env["end"]]+stub+main)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(source),"-o",str(binary)],check=True,timeout=30)
 got=subprocess.check_output([str(binary)],text=True,timeout=30).strip();assert got==expected,(got,expected)
 print("live owned worksheet method, Store-shaped source, paid polls:",got)
