"""🧪 Exercise actual Post preflight reply mapping with pending native equality."""
from pathlib import Path
import runpy,subprocess,tempfile,shutil
ticket=Path(__file__).parent
base=runpy.run_path(str(ticket/"audit-xlsx-workbook-post-gate.py"))
h=base["h"].split("fn run(decision:bool){",1)[0]
h=h.replace("pub use retained::conclude as retained_conclude;","")
h=h.replace("pub fn idle(&self)->bool{self.key.is_none()}","pub fn idle(&self)->bool{self.key.is_none()}pub fn route(&self)->Option<u8>{self.key.map(|x|x.1)}pub fn body(&self)->Option<usize>{self.key.map(|x|x.2)}",1)
h+=r'''
use workbook_source::{WorkbookPartStorage,StoreWorkbookSource};
use retained::Done;use retained_clone::retained_clone_grant_admits;
pub use retained::slot as retained_slot;
pub fn retained_conclude<'r,T>(_:&mut RetainedAllocationEffect<'_>,_:u128,result:Result<T,RetirementPollExit>,_:u128,_:impl FnOnce(&T)->RetainedCloneProgress,reply:retained::Reply<'r,T>)->Result<retained::Done<'r,T>,ValueError>{
 Ok(match result{Ok(value)=>reply.complete(Ok(value)),Err(RetirementPollExit::Pending(_))=>reply.pending(),Err(RetirementPollExit::Failed(error))=>reply.complete(Err(error))})
}
pub enum RetainedDiffPreflightAdvance{Progress(RetainedCloneProgress),Ready(RetainedCloneProgress,bool)}
impl RetainedDiffPreflightAdvance{pub fn progress(&self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Ready(p,_)=>*p}}}
pub struct WorkbookPhysicalCommit{closing:bool,post_flight:retained::Flight,workbook:Option<workbook_source::StoreWorkbookSource>,post_gate:post_gate::WorkbookPostGate}
#[derive(PartialEq,Eq)]pub enum WorkbookCloseStage{PostGate,Complete}
impl WorkbookPhysicalCommit{fn candidate_is_ready(&self)->bool{true}fn close_stage(&self)->Option<WorkbookCloseStage>{Some(if self.post_gate.terminal_is_empty(){WorkbookCloseStage::Complete}else{WorkbookCloseStage::PostGate})}}
fn changed()->ValueError{ValueError}
#[path="CLOSE"] mod post_close;
#[path="SOURCE"] mod post_preflight;
fn run(decision:bool){
 let original=Snapshot(XmlNode(1));let post=Snapshot(XmlNode(2));
 let before=RetainedCloneRef{data:&original,id:(4,0,0,0)};let after=RetainedCloneRef{data:&post,id:(5,0,0,0)};
 let mut owner=WorkbookPhysicalCommit{closing:false,post_flight:Default::default(),workbook:Some(Default::default()),post_gate:Default::default()};
 let mut state=State{left:10000,done:0,issuer:OriginalSourceTurnIdentity(5),invocation:42,recover:false,decision};
 let mut pending=false;let mut loan=OriginalRetirementCloseLoan(PhantomData);
 for _ in 0..50 {
  state.left=10000;
  let mut result=None;
  let grant=if pending{100_000}else{let(d,_)=owner.post_preflight_quote(before,after,4096,100).unwrap();d.copy_bytes};
  let loan_arg=if owner.post_preflight_control().original_control{Some(&mut loan)}else{None};
  drop(owner.post_preflight_into(before,after,4096,100,&mut effect(&mut state,grant),loan_arg,Reply(&mut result),pending).unwrap());
  if result.is_none(){pending=true;state.recover=true;continue}
  pending=false;state.recover=false;
  match result.unwrap().unwrap(){RetainedDiffPreflightAdvance::Progress(_)=>{},RetainedDiffPreflightAdvance::Ready(_,accepted)=>{
   assert_eq!(accepted,decision);owner.closing=true;state.recover=false;
   for _ in 0..10 {if owner.close_stage()==Some(WorkbookCloseStage::Complete){println!("actual central Post reply and close mapped");return}
    let q=owner.post_close_quote(4096).unwrap();state.left=10000;
    let loan_arg=if q.original_control{Some(&mut loan)}else{None};
    drop(owner.post_close_into(loan_arg,4096,100,&mut effect(&mut state,q.demand.copy_bytes),Reply(&mut None),false).unwrap());
   }panic!("post close stalled")
  }}
 }
 panic!("Post preflight stalled")
}
fn cancel_pending(){
 let original=Snapshot(XmlNode(1));let post=Snapshot(XmlNode(2));
 let before=RetainedCloneRef{data:&original,id:(4,0,0,0)};let after=RetainedCloneRef{data:&post,id:(5,0,0,0)};
 let mut owner=WorkbookPhysicalCommit{closing:false,post_flight:Default::default(),workbook:Some(Default::default()),post_gate:Default::default()};
 let mut state=State{left:10000,done:0,issuer:OriginalSourceTurnIdentity(5),invocation:42,recover:false,decision:true};
 let mut loan=OriginalRetirementCloseLoan(PhantomData);let mut interrupted=false;
 for _ in 0..50 {state.left=10000;let mut result=None;let(d,_)=owner.post_preflight_quote(before,after,4096,100).unwrap();
  let loan_arg=if owner.post_preflight_control().original_control{Some(&mut loan)}else{None};
  drop(owner.post_preflight_into(before,after,4096,100,&mut effect(&mut state,d.copy_bytes),loan_arg,Reply(&mut result),false).unwrap());
  if result.is_none(){interrupted=true;break}assert!(matches!(result.unwrap().unwrap(),RetainedDiffPreflightAdvance::Progress(_)));
 }
 assert!(interrupted);assert!(owner.post_preflight_pending());owner.closing=true;state.recover=true;state.left=10000;let mut result=None;
 let loan_arg=if owner.post_preflight_control().original_control{Some(&mut loan)}else{None};
 drop(owner.post_preflight_into(before,after,4096,100,&mut effect(&mut state,100_000),loan_arg,Reply(&mut result),true).unwrap());
 assert!(result.unwrap().is_ok());assert!(!owner.post_preflight_pending());state.recover=false;
 let mut pending=false;let mut grant=0;
 for _ in 0..30 {if owner.close_stage()==Some(WorkbookCloseStage::Complete){println!("pending Post preflight recovered and closed");return}
  state.left=10000;let q=owner.post_close_quote(4096).unwrap();if !pending{grant=q.demand.copy_bytes}let mut result=None;
  let loan_arg=if q.original_control{Some(&mut loan)}else{None};
  drop(owner.post_close_into(loan_arg,4096,100,&mut effect(&mut state,grant),Reply(&mut result),pending).unwrap());
  pending=result.is_none();state.recover=pending;if let Some(result)=result{result.unwrap();}
 }panic!("interrupted close stalled")
}
fn main(){run(true);run(false);cancel_pending()}
'''.replace("SOURCE",str(next(Path("✏️s").rglob("🧳️workbook-commit/post-preflight.rs")).resolve())).replace("CLOSE",str(next(Path("✏️s").rglob("🧳️workbook-commit/post-close.rs")).resolve()))
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 src=Path(d)/"law.rs";src.write_text(h)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(src),"-o",str(Path(d)/"law")],check=True)
 subprocess.run([str(Path(d)/"law")],check=True)
