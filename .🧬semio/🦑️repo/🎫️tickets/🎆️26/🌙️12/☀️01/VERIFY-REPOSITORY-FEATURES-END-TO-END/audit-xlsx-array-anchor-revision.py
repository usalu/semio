"""🧪 Exercise actual insertion revision scheduling with shaped Store owners."""
import shutil
import subprocess
import tempfile
from pathlib import Path

ticket = Path(__file__).parent
xlsx = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
source = next(xlsx.rglob("array-anchor-revision.rs")).read_text()
start = source.index("use semio_framework_value")
end = source.index("use std::sync::{Arc, Mutex};", start)
source = source[:start] + "use super::*;" + source[end + len("use std::sync::{Arc, Mutex};"):]
shape = r'''
use std::sync::{Arc,Mutex};
type OriginalTurnFailure=&'static str;
#[derive(Debug)]
struct ValueError(&'static str);
impl ValueError { fn invariant(text:&'static str)->Self{Self(text)} }
impl From<ValueError> for &'static str { fn from(error:ValueError)->Self{error.0} }
struct XlsxSnapshot;
struct RevisionPollTurn;
struct OriginalRead;
struct InsertionRevisionTarget;
struct OriginalAnchorStaging;
struct SourceOperation { generation:u64, canonical_base_revision:[u8;32] }
struct ArtifactCommandSnapshotRead<'a,T> { operation:SourceOperation, _value:&'a T }
struct StepContext<'a>(&'a mut u8,bool,bool,bool);
struct Parent;
impl Parent { fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),OriginalTurnFailure>{Ok(())} }
impl StepContext<'_> {
 fn original_source_parent(&self)->Result<Parent,OriginalTurnFailure>{Ok(Parent)}
 fn is_cancelled(&self)->bool{self.2}
 fn original_retirement_active(&self)->bool{self.3}
 fn pay(&mut self, step:u8)->bool {
  if !self.2 { assert_eq!(step,*self.0); }
  if std::mem::replace(&mut self.1,false) { *self.0+=1; true } else { false }
 }
}
#[derive(Default)]
struct InsertionFutureBirth { started:bool, published:bool }
struct InsertionFutureCandidate(Arc<Mutex<RevisionPollTurn>>);
struct InsertionRevisionOutput(Arc<Mutex<RevisionPollTurn>>, bool);
struct InsertionRevisionDriver(Arc<Mutex<RevisionPollTurn>>, bool);
struct InsertionRevisionOwners { future: bool, control: Option<Arc<Mutex<RevisionPollTurn>>> }
#[derive(Default)]
struct RetirementDemand { copy_bytes: usize }
fn quote(copy_bytes:usize)->RetirementDemand { RetirementDemand { copy_bytes } }
fn clone_control_demand()->RetirementDemand{quote(3)}
fn restore_insertion_handback_demand()->RetirementDemand{quote(14)}
type InsertionRevisionParts=InsertionRevisionOutput;
struct InsertionRevisionHandback<'a> {
 target:&'a mut Option<InsertionRevisionTarget>,
 control:&'a mut Option<Arc<Mutex<RevisionPollTurn>>>,
}
impl InsertionRevisionOutput {
 fn handback_demand()->RetirementDemand{quote(13)}
 fn is_published(&self)->bool { self.1 }
 fn handback(input:&mut Option<Self>,out:&mut Option<InsertionRevisionParts>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.pay(13) {return Ok(false);}
  *out=input.take();
  Ok(true)
 }
}
impl InsertionRevisionOwners {
 fn future_close_demand(&self)->RetirementDemand{quote(11)}
 fn take_control_demand()->RetirementDemand{quote(12)}
 fn recovery_demand(&self)->RetirementDemand { RetirementDemand{copy_bytes:0} }
 fn recover_for_close(&mut self,_:&Option<Arc<Mutex<RevisionPollTurn>>>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{panic!("no unsettled receipt")}
 fn future_is_empty(&self)->bool{!self.future}
 fn is_empty(&self)->bool{!self.future&&self.control.is_none()}
 fn close_future(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.pay(11) {return Ok(false);}
  self.future=false;
  Ok(true)
 }
 fn take_control(&mut self,out:&mut Option<Arc<Mutex<RevisionPollTurn>>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.pay(12) {return Ok(false);}
  *out=self.control.take();
  Ok(true)
 }
}
impl InsertionRevisionDriver {
 fn receive_demand()->RetirementDemand{quote(7)}
 fn demand(&self)->Result<RetirementDemand,ValueError>{Ok(quote(88))}
 fn metadata_recovery_demand()->RetirementDemand{quote(80)}
 fn begin_close_demand()->RetirementDemand{quote(21)}
 fn take_parts_demand()->RetirementDemand{quote(10)}
 fn take_parts(&mut self,proof:&Option<InsertionRevisionOutput>,out:&mut Option<InsertionRevisionOwners>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.pay(10) {return Ok(false);}
  assert!(Arc::ptr_eq(&self.0,&proof.as_ref().unwrap().0));
  *out=Some(InsertionRevisionOwners{future:true,control:Some(Arc::clone(&self.0))});
  Ok(true)
 }
}
#[derive(Default)]
struct ControlClose(u8);
impl ControlClose {
 fn demand(&self)->RetirementDemand{quote(16+usize::from(self.0))}
 fn receive_demand()->RetirementDemand{quote(15)}
 fn is_empty(&self)->bool{self.0==2}
 fn receive(_:&mut ControlBirth,_:&OriginalRead,first:&mut Option<Arc<Mutex<RevisionPollTurn>>>,last:&mut Option<Arc<Mutex<RevisionPollTurn>>>,out:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.pay(15) {return Ok(false);}
  let first=first.take().expect("primary alias");
  if let Some(last)=last.take(){assert!(Arc::ptr_eq(&first,&last));}
  *out=Some(Self(0));
  Ok(true)
 }
 fn step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.0<2 && cx.pay(16+self.0) {self.0+=1;}
  Ok(self.0==2)
 }
}

enum WorksheetRevisionStep { Progress, Complete, CloseRequired }
impl InsertionFutureBirth {
 fn allocation_demand()->RetirementDemand{quote(4)}
 fn publication_demand(&self)->Result<RetirementDemand,ValueError>{Ok(quote(5))}
 fn output_demand()->RetirementDemand{quote(6)}
 fn cancel_demand(&self)->Result<RetirementDemand,ValueError>{Ok(quote(20))}
 fn recovery_demand(&self)->RetirementDemand { RetirementDemand{copy_bytes:0} }
 fn recover_for_close(&mut self,_:Option<&InsertionFutureCandidate>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{panic!("no unsettled birth")}
 fn is_vacant(&self)->bool { self.started && !self.published }
 fn cancel(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.pay(20){return Ok(false);}
  self.started=false;
  Ok(true)
 }
 fn is_published(&self)->bool { self.published }
 fn take_output(&mut self,out:&mut Option<InsertionFutureCandidate>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {
  if !cx.pay(6) {return Ok(false);}
  assert!(self.published);
  self.published=false;
  self.started=false;
  *out=Some(InsertionFutureCandidate(Arc::new(Mutex::new(RevisionPollTurn))));
  Ok(true)
 }
}
impl InsertionRevisionDriver {
 fn receive(input:&mut Option<InsertionFutureCandidate>,control:&mut Option<Arc<Mutex<RevisionPollTurn>>>,out:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.pay(7) {return Ok(false);}
  assert!(input.take().is_some());
  *out=Some(Self(control.take().expect("control"),false));
  Ok(true)
 }
 }
impl InsertionRevisionDriver {
 fn needs_metadata_recovery(&self)->bool{false}
 fn recovery_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:0}}
 fn recover_metadata_for_close(&mut self,_:&Option<InsertionRevisionOutput>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{panic!("no unsettled metadata")}
 fn recover_poll_for_close(&mut self,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{panic!("no unsettled poll")}
 fn is_closing(&self)->bool{self.1}
 fn begin_close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.pay(21){return Ok(false);}
  self.1=true;
  Ok(true)
 }
 fn close_step(&mut self,out:&mut Option<InsertionRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
  if !cx.pay(22){return Ok(WorksheetRevisionStep::Progress);}
  *out=Some(InsertionRevisionOutput(Arc::clone(&self.0),false));
  Ok(WorksheetRevisionStep::Complete)
 }
 fn step(&mut self,g:u64,r:[u8;32],_:&Arc<XlsxSnapshot>,out:&mut Option<InsertionRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure> {
  assert_eq!((g,r),(7,[5;32]));
  if cx.2 {return Ok(WorksheetRevisionStep::CloseRequired);}
  if *cx.0==8 {
   cx.pay(8);
   return Ok(WorksheetRevisionStep::Progress);
  }
  if !cx.pay(9) {return Ok(WorksheetRevisionStep::Progress);}
  *out=Some(InsertionRevisionOutput(Arc::clone(&self.0),true));
  Ok(WorksheetRevisionStep::Complete)
 }
}
struct ArrayWorksheetWork(Option<OriginalRead>);
impl ArrayWorksheetWork {
 fn original_read(&self)->Option<&OriginalRead>{self.0.as_ref()}
 fn restore_insertion_handback(&mut self,input:&mut Option<InsertionRevisionParts>,_:&mut OriginalAnchorStaging,output:InsertionRevisionHandback<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.pay(14) {return Ok(false);}
  self.0=Some(OriginalRead);
  *output.target=Some(InsertionRevisionTarget);
  *output.control=Some(input.take().unwrap().0);
  Ok(true)
 }
 fn advance_insertion_birth(&mut self,birth:&mut InsertionFutureBirth,target:&mut Option<InsertionRevisionTarget>,_:&mut OriginalAnchorStaging,control:&mut Option<Arc<Mutex<RevisionPollTurn>>>,_:&ArtifactCommandSnapshotRead<'_,XlsxSnapshot>,_:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {
  if !birth.started {
   if cx.pay(4) { birth.started=true; }
   return Ok(false);
  }
  if !cx.pay(5) {return Ok(false);}
  assert!(self.0.take().is_some() && target.take().is_some() && control.take().is_some());
  birth.published=true;
  Ok(true)
 }
}
struct ControlBirth(bool,bool);
impl ControlBirth {
 fn birth_demand()->RetirementDemand{quote(0)}
 fn output_demand()->RetirementDemand{quote(2)}
 fn demand(&self)->Result<(RetirementDemand,u64),ValueError>{Ok((quote(1),1))}
 fn close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(quote(23))}
 fn is_empty(&self)->bool{!self.0&&!self.1}
 fn recovery_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:0}}
 fn recover_for_close(&mut self,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{panic!("no unsettled control birth")}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  assert!(!self.0);
  if !cx.pay(23){return Ok(false);}
  self.1=false;
  Ok(true)
 }
 fn take_output_for_close(&mut self,read:&OriginalRead,cx:&mut StepContext<'_>,out:&mut Option<Arc<Mutex<RevisionPollTurn>>>)->Result<bool,OriginalTurnFailure>{
  self.take_output(read,cx,out)
 }
 fn receive(_:&OriginalRead,out:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.pay(0) {return Ok(false);}
  *out=Some(Self(false,true));
  Ok(true)
 }
 fn is_published(&self)->bool{self.0}
 fn step(&mut self,_:&OriginalRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.pay(1) {return Ok(false);}
  self.0=true;
  self.1=false;
  Ok(true)
 }
 fn take_output(&mut self,_:&OriginalRead,cx:&mut StepContext<'_>,out:&mut Option<Arc<Mutex<RevisionPollTurn>>>)->Result<bool,OriginalTurnFailure>{
  if !cx.pay(2) {return Ok(false);}
  self.0=false;
  *out=Some(Arc::new(Mutex::new(RevisionPollTurn)));
  Ok(true)
 }
}
fn clone_control(_:&ControlBirth,_:&OriginalRead,control:&Arc<Mutex<RevisionPollTurn>>,out:&mut Option<Arc<Mutex<RevisionPollTurn>>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 if !cx.pay(3) {return Ok(false);}
 *out=Some(Arc::clone(control));
 Ok(true)
}
fn early_close(){
 use work::{ArrayAnchorRevision,ArrayAnchorRevisionStep as Step};
 for cut in 0..10 {
  let mut state=ArrayAnchorRevision::default();
  let owner=Arc::new(XlsxSnapshot);
  let source=ArtifactCommandSnapshotRead{operation:SourceOperation{generation:7,canonical_base_revision:[5;32]},_value:owner.as_ref()};
  let mut worker=ArrayWorksheetWork(Some(OriginalRead));
  let mut target=Some(InsertionRevisionTarget);
  let mut staging=OriginalAnchorStaging;
  let mut paid=0;
  for _ in 0..cut {
   assert_eq!(state.advance(&mut worker,&mut target,&mut staging,&source,&owner,&mut StepContext(&mut paid,true,false,false)).unwrap(),Step::Pending);
  }
  assert_eq!(worker.0.is_some(),cut<6);
  assert_eq!(state.advance(&mut worker,&mut target,&mut staging,&source,&owner,&mut StepContext(&mut paid,true,true,false)).unwrap(),Step::CloseRequired);
  let mut done=false;
  for _ in 0..16 {
   let before=paid;
   assert!(state.proof().is_none());
   state.close(&mut worker,&mut target,&mut staging,&mut StepContext(&mut paid,false,true,true)).unwrap();
   assert_eq!(paid,before);
   done=state.close(&mut worker,&mut target,&mut staging,&mut StepContext(&mut paid,true,true,true)).unwrap();
   assert!(paid-before<=1);
   if done{break;}
  }
  assert!(done&&state.proof().is_none()&&worker.0.is_some()&&target.is_some());
 }
}
fn main(){
 use work::{ArrayAnchorRevision,ArrayAnchorRevisionStep as Step};
 let mut state=ArrayAnchorRevision::default();
 let owner=Arc::new(XlsxSnapshot);
 let source=ArtifactCommandSnapshotRead{operation:SourceOperation{generation:7,canonical_base_revision:[5;32]},_value:owner.as_ref()};
 let mut worker=ArrayWorksheetWork(Some(OriginalRead));
 let mut target=Some(InsertionRevisionTarget);
 let mut staging=OriginalAnchorStaging;
 let mut paid=0;
 for index in 0..10 {
  assert!(state.proof().is_none());
  assert_eq!(state.demand().unwrap().copy_bytes,if index<8 {usize::from(index)}else{88});
  if index==0 || index==8 {
   assert_eq!(state.advance(&mut worker,&mut target,&mut staging,&source,&owner,&mut StepContext(&mut paid,true,true,false)).unwrap(),Step::CloseRequired);
   assert_eq!(paid,index);
  }
  assert_eq!(state.advance(&mut worker,&mut target,&mut staging,&source,&owner,&mut StepContext(&mut paid,false,false,false)).unwrap(),Step::Pending);
  assert_eq!(paid,index);
  let result=state.advance(&mut worker,&mut target,&mut staging,&source,&owner,&mut StepContext(&mut paid,true,false,false)).unwrap();
  assert_eq!(result,if index==9 {Step::Proved}else{Step::Pending});
  assert_eq!(paid,index+1);
  assert_eq!(worker.0.is_some(),index<5);
 }
 assert!(state.proof().is_some() && target.is_none());
 assert!(state.close(&mut worker,&mut target,&mut staging,&mut StepContext(&mut paid,true,false,false)).is_err());
 for index in 10..18 {
  assert_eq!(state.close_demand().unwrap().copy_bytes,usize::from(index));
  assert!(!state.close(&mut worker,&mut target,&mut staging,&mut StepContext(&mut paid,false,false,true)).unwrap());
  assert_eq!(paid,index);
  assert_eq!(state.close(&mut worker,&mut target,&mut staging,&mut StepContext(&mut paid,true,false,true)).unwrap(),index==17);
  assert_eq!(paid,index+1);
  assert_eq!(target.is_some(),index>=14);
  assert_eq!(worker.0.is_some(),index>=14);
 }
 assert!(state.proof().is_none());
 early_close();
 println!("Verified retained revision, exact alias handback, and cancellation at all ten forward cuts.");
}
'''
with tempfile.TemporaryDirectory(prefix="anchor-revision-", dir=ticket / "🗑️generated") as directory:
    root = Path(directory)
    shaped = root / "main.rs"
    binary = root / "law"
    shaped.write_text(shape + "\nmod work {\n" + source + "\n}\n")
    subprocess.run([shutil.which("rustc"), "--edition=2024", "-Awarnings", str(shaped), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
