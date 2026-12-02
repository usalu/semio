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
mod phase14_handoff{use super::*;pub fn admit(cx:&mut StepContext<'_>,d:RetirementDemand,_:bool)->Result<bool,OriginalTurnFailure>{cx.admit_work_step(d).map_err(Into::into)}}
use future::{RevisionPollTurn,poll_original_revision_seeded_guarded};
struct Target{part:usize,path:[usize;1]}
impl Target{fn part_index(&self)->usize{self.part}fn path(&self)->[usize;1]{self.path}}
struct Identity{hash:RevisionHashStream,phase:u8}
impl Identity{
fn unstarted_revision_target(&self,_:&XlsxSnapshot)->Result<Option<Target>,&'static str>{Ok((self.phase==14).then_some(Target{part:1,path:[4]}))}
fn revision_seed(&self)->RevisionHashStream{self.hash}
fn worksheet_part_index(&self)->Option<usize>{Some(1)}
fn sheet_data_index(&self)->Option<usize>{Some(4)}
fn advance(&mut self,_:&XlsxSnapshot,_:&str,_:WorksheetIdentityPaths<'_>,_:&mut [RevisionTreeFrame],_:usize)->Result<(usize,WorksheetIdentityStatus),&'static str>{Ok((0,WorksheetIdentityStatus))}
fn install_retained_revision(&mut self,hash:RevisionHashStream)->Result<(),&'static str>{if self.phase!=14{return Err("started")};self.hash=hash;self.phase=15;Ok(())}
}
type WorksheetIdentityCursor=Identity;
struct WorksheetIdentityPaths<'a>{_bytes:&'a mut [u8]}
struct WorksheetIdentityStatus;
pub struct WorksheetAddressCursor{identity:Identity,snapshot:Option<Weak<XlsxSnapshot>>,closing:bool}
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
 let binding=WorksheetRevisionBinding::from_prepared(&source,&input(&owner,&op)).unwrap();
 let mut hash=RevisionHashStream::default();hash.advance(b"prefix",6);
 let cursor=WorksheetAddressCursor{identity:Identity{hash,phase:14},snapshot:Some(Arc::downgrade(&owner)),closing:false};
 let turns=Arc::new(std::sync::Mutex::new(RevisionPollTurn::default()));
 let future=owned::owned_worksheet_revision(Box::new(cursor),source,Arc::clone(&turns));
 let mut birth=birth::FutureBirth::from_prepared(future);let demand=birth.demand().unwrap();
 assert!(!birth.step(&mut cx(demand.copy_bytes,demand.capacity_bytes-1,0,false)).unwrap());
 let mut refusal=cx(demand.copy_bytes,demand.capacity_bytes,0,false);refusal.reject_post=true;
 assert!(birth.step(&mut refusal).is_err());assert!(birth.take_output().is_none());
 assert!(birth.step(&mut cx(demand.copy_bytes,demand.capacity_bytes,0,false)).unwrap());
 let (future,layout)=birth.take_output().unwrap();
 if mode==0 {eprintln!("future allocation {} copy quote {} output header {}",demand.capacity_bytes,demand.copy_bytes,std::mem::size_of::<Option<owned::WorksheetRevisionOutput>>());}
 let mut driver=WorksheetRevisionDriver::from_prepared(future,layout,turns,binding).ok().unwrap();
 let mut output=None;let mut quoted=false;let mut closing=false;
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
 assert!(binding.close_weak(&owner,&mut cx(0,0,0,true)).unwrap());drop(control);
 assert!(quoted);assert_eq!(Arc::strong_count(&returned_turns),1);assert!(std::ptr::eq(source.snapshot(),owner.as_ref()));let read=source.into_read();assert_eq!(read.lease,71);
 if mode==0{assert!(result.is_ok());assert_eq!(cursor.identity.phase,15);println!("{}",cursor.identity.hash.revision());}
 else{assert!(result.is_err());assert!(cursor.closing);}

}
fn main(){run(0);run(1);}
'''.replace("FIXTURE",env["fixture_expr"])
driver=ticket/"xlsx-identity-phase14-owned-driver-stage.rs"
mods='\n#[path = "'+str(driver.resolve())+'"] mod owned;\n'
for name,file in (("phase14_adapter","xlsx-identity-phase14-adapter-stage.rs"),("birth","xlsx-identity-phase14-future-birth-stage.rs")):
 mods += '\n#[path = "'+str((ticket/file).resolve())+'"] mod '+name+';\n'
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 source=Path(d)/"owned.rs";binary=Path(d)/"owned";source.write_text(aliases+header+"\nuse owned as owned_driver;\n"+mods+env["address"][env["start"]:env["end"]]+stub+main)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(source),"-o",str(binary)],check=True,timeout=30)
 got=subprocess.check_output([str(binary)],text=True,timeout=30).strip();assert got==expected,(got,expected)
 print("live owned worksheet method, Store-shaped source, paid polls:",got)
