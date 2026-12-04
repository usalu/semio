"""🧪 Exercise actual editor command scheduling against shaped Store owner contracts."""
import shutil
import subprocess
import tempfile
from pathlib import Path

ticket = Path(__file__).parent
xlsx = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
source = next(xlsx.rglob("array-creation-work.rs")).read_text()
start = source.index("use super::{")
end = source.index("use std::sync::Arc;", start) + len("use std::sync::Arc;")
source = source[:start] + "use super::*;" + source[end:]
source = source.replace("StepContext<'_>", "StepContext")
adapter = next(xlsx.rglob("array-command-job.rs")).read_text()
start = adapter.index("use super::{")
end = adapter.index("const STAGE", start)
adapter = adapter[:start] + (
    "use super::*; use super::work::{ArrayCreationStep,ArrayCreationWork};"
    "use std::{marker::PhantomData,mem::size_of}; type Command=SnapshotEditingCommand<XlsxEditorCommand>;"
) + adapter[end:]
adapter = adapter.replace("StepContext<'_>", "StepContext")
shape = r'''
use std::sync::Arc;
type OriginalTurnFailure=&'static str;
#[derive(Debug)]
struct ValueError(&'static str);
impl ValueError { fn invariant(text:&'static str)->Self{Self(text)} }
impl From<ValueError> for &'static str { fn from(error:ValueError)->Self{error.0} }
struct StepContext(usize,bool);
impl StepContext {
 fn is_cancelled(&self)->bool { false }
 fn pay(&mut self){ self.0+=1; }
 fn retained_progress(&self)->usize{self.0}
 fn reserved_return_progress(&self)->usize{0}
 fn fresh_retained_progress_since(&self,before:usize,_:usize)->Result<usize,ValueError>{Ok(self.0-before)}

 fn with_original_retirement<T>(&mut self,f:impl FnOnce(&mut Self)->Result<T,OriginalTurnFailure>)->Result<T,OriginalTurnFailure>{
  self.1=true;
  let result=f(self);
  self.1=false;
  result
 }
}
enum XlsxEditorCommand { CreateArrayFormula{bytes:usize}, Other }
enum SnapshotEditingCommand<T> { Native(T) }
struct XlsxSnapshot;
struct XlsxMutation;
struct Operation{generation:u64,canonical_base_revision:[u8;32]}
struct ArtifactCommandSnapshotRead<'a,T>{ operation:Operation, source:&'a T }
struct Emit<T>(T);
struct ArrayCreationPreview;
struct OriginalRead;
#[derive(Clone,Copy)]
struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}
type Demand=RetirementDemand;
fn quote(copy_bytes:usize)->RetirementDemand { RetirementDemand {copy_bytes,capacity_bytes:0,release_bytes:0,depth:1} }
struct ArrayCreationTransfer;
impl ArrayCreationTransfer { fn receive_demand()->RetirementDemand{quote(1)} }

enum ArrayWorksheetStep{InvalidRange,InvalidFormula,Refused(&'static str),PreviewReady}
#[derive(Default)]
struct ArrayWorksheetWork{received:bool,read:Option<OriginalRead>}
impl ArrayWorksheetWork{
 fn demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(quote(1))}
 fn close_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(quote(usize::from(!self.terminal_is_empty())))}
 fn receive(&mut self,_:&mut SnapshotEditingCommand<XlsxEditorCommand>,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{
  cx.pay();self.received=true;Ok(true)
 }
 fn advance(&mut self,_:&ArtifactCommandSnapshotRead<'_,XlsxSnapshot>,_:&Arc<XlsxSnapshot>,out:&mut Option<ArrayCreationPreview>,cx:&mut StepContext)->Result<ArrayWorksheetStep,OriginalTurnFailure>{
  assert!(self.received&&out.is_none());
  cx.pay();self.read=Some(OriginalRead);*out=Some(ArrayCreationPreview);Ok(ArrayWorksheetStep::PreviewReady)
 }
 fn advance_numeric_preview(&self,_:&ArtifactCommandSnapshotRead<'_,XlsxSnapshot>,_:&Arc<XlsxSnapshot>,p:&mut Option<ArrayCreationPreview>,n:&mut Option<NumericPreview>,_:&mut ArrayVacancyScan,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{
  cx.pay();
  if let Some(n)=n { n.ready=true; return Ok(true); }
  *n=Some(NumericPreview{preview:p.take(),ready:false});Ok(false)
 }
 fn original_read(&self)->Option<&OriginalRead>{self.read.as_ref()}
 fn terminal_is_empty(&self)->bool{!self.received&&self.read.is_none()}
 fn close_step(&mut self,cx:&mut StepContext)->Result<(),OriginalTurnFailure>{
  assert!(cx.1);cx.pay();self.read=None;self.received=false;Ok(())
 }
}
#[derive(Default)] struct ArrayVacancyScan;
impl ArrayVacancyScan{
 fn demand(&self,_:&NumericPreview)->Result<RetirementDemand,ValueError>{Ok(quote(1))}
 fn close_demand(&self)->Demand{Demand{copy_bytes:0,capacity_bytes:0,release_bytes:0,depth:1}}
 fn close(&mut self,_:&NumericPreview,_:&OriginalRead,_:&mut StepContext)->Result<bool,OriginalTurnFailure>{panic!("vacancy is empty")}
}
struct NumericPreview{preview:Option<ArrayCreationPreview>,ready:bool}
impl NumericPreview{
 fn receive_demand()->RetirementDemand{quote(1)}
 fn return_preview_demand()->RetirementDemand{quote(1)}
 fn anchor_ready(&self)->bool{self.ready}
 fn has_preview(&self)->bool{self.preview.is_some()}
 fn preview_close_demand(&self)->Result<Demand,ValueError>{Ok(Demand{copy_bytes:0,capacity_bytes:0,release_bytes:0,depth:1})}
 fn close_preview_step(&mut self,_:&OriginalRead,_:&mut StepContext)->Result<bool,OriginalTurnFailure>{panic!("preview demand is empty")}
 fn return_preview(&mut self,_:&OriginalRead,out:&mut Option<ArrayCreationPreview>,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{
  assert!(cx.1);cx.pay();*out=self.preview.take();Ok(true)
 }
}
struct ArrayPreviewRetirement(bool);
impl ArrayPreviewRetirement {
 fn demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(quote(1))}
 fn receive_demand()->RetirementDemand{quote(1)}
 fn retirement_demand()->RetirementDemand{quote(1)}
 fn receive(_:&OriginalRead,p:&mut Option<ArrayCreationPreview>,out:&mut Option<Self>,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{
  assert!(cx.1&&p.take().is_some());cx.pay();*out=Some(Self(false));Ok(true)
 }
 fn is_empty(&self)->bool{self.0}
 fn close_step(&mut self,_:&OriginalRead,cx:&mut StepContext)->Result<(),OriginalTurnFailure>{assert!(cx.1);cx.pay();self.0=true;Ok(())}
 fn retire(p:&mut Option<Self>,_:&OriginalRead,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{assert!(cx.1&&p.take().unwrap().0);cx.pay();Ok(true)}
}
#[derive(Default)]
struct ArrayAnchorWork{staging:bool,target:bool,parts:bool,row:bool}
impl ArrayAnchorWork {
 fn demand(&self,_:&NumericPreview,_:&OriginalRead)->Result<RetirementDemand,ValueError>{Ok(quote(1))}
 fn close_demand(&self,_:&NumericPreview,_:usize)->Result<RetirementDemand,ValueError>{Ok(quote(1))}
 fn has_target(&self)->bool{self.target}
 fn is_staged(&self)->bool{self.staging}
 fn is_retired(&self)->bool{!self.staging&&!self.parts}
 fn insertion_slots(&mut self)->(&mut bool,&mut bool,&mut bool,&mut bool){(&mut self.staging,&mut self.target,&mut self.parts,&mut self.row)}
 fn advance(&mut self,n:&mut NumericPreview,_:&OriginalRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{
  assert!(n.ready);cx.pay();self.staging=self.target;self.parts=self.staging;self.target=true;Ok(self.staging)
 }
 fn close(&mut self,_:&mut NumericPreview,_:&OriginalRead,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{
  assert!(cx.1);cx.pay();self.staging=false;self.parts=false;Ok(true)
 }
}
#[derive(Default)]
struct ArrayAnchorRevision{active:bool,proof:Option<()>,retired:bool}
#[derive(PartialEq)]
enum ArrayAnchorRevisionStep{Pending,CloseRequired,Proved}
impl ArrayAnchorRevision{
 fn demand(&self)->Result<RetirementDemand,ValueError>{Ok(quote(1))}
 fn close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(quote(1))}
 fn proof(&self)->Option<&()>{self.proof.as_ref()}
 fn has_started(&self)->bool{self.active}
 fn is_retired(&self)->bool{!self.active||self.retired}
 fn advance(&mut self,w:&mut ArrayWorksheetWork,target:&mut bool,staging:&mut bool,_:&ArtifactCommandSnapshotRead<'_,XlsxSnapshot>,_:&Arc<XlsxSnapshot>,cx:&mut StepContext)->Result<ArrayAnchorRevisionStep,OriginalTurnFailure>{
  cx.pay();
  if self.active {self.proof=Some(());return Ok(ArrayAnchorRevisionStep::Proved);}
  assert!(*target&&*staging);*target=false;*staging=false;w.read=None;self.active=true;Ok(ArrayAnchorRevisionStep::Pending)
 }
 fn close(&mut self,w:&mut ArrayWorksheetWork,target:&mut bool,staging:&mut bool,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{
  assert!(cx.1&&w.read.is_none());cx.pay();*target=true;*staging=true;self.proof=None;self.retired=true;w.read=Some(OriginalRead);Ok(true)
 }
}
#[derive(Default)]
struct ArrayCreationPublication{proof:bool,rows:usize,alias:bool,sealed:bool}
impl ArrayCreationPublication{
 fn demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(quote(1))}
 fn close_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(quote(1))}
 fn has_proof(&self)->bool{self.proof}
 fn is_retired(&self)->bool{!self.alias}
 fn declared_rows(&self)->usize{self.rows}
 fn is_complete(&self)->bool{self.sealed}
 fn seal_demand()->RetirementDemand{quote(1)}
 fn seal(&mut self,_:&OriginalRead,count:usize,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{
  assert!(!self.sealed&&self.rows==3&&count==1);cx.pay();self.sealed=true;Ok(true)
 }
 fn capture(&mut self,_:&NumericPreview,_:&(),_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{
  assert!(!self.proof);cx.pay();self.proof=true;Ok(true)
 }
 fn advance(&mut self,n:&mut NumericPreview,_:&OriginalRead,_:usize,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{
  assert!(self.proof&&n.preview.take().is_some());cx.pay();self.rows=3;self.alias=true;Ok(true)
 }
 fn finish(&mut self,_:&OriginalRead,out:&mut Option<Emit<XlsxMutation>>,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{
  assert!(self.sealed&&self.rows==3);cx.pay();*out=Some(Emit(XlsxMutation));Ok(true)
 }
 fn close(&mut self,_:&OriginalRead,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>{
  assert!(cx.1&&self.alias);cx.pay();self.alias=false;Ok(true)
 }
}

#[derive(Default)]
struct ArrayCreationWire;
impl ArrayCreationWire{
 fn demand(&self,_:&[u8])->Result<RetirementDemand,ValueError>{Ok(quote(1))}
 fn receive(&mut self,_:&[u8],_:usize,_:&mut StepContext)->Result<Option<SnapshotEditingCommand<XlsxEditorCommand>>,OriginalTurnFailure>{Ok(None)}
 fn retains_source(&self)->bool{false}
 fn is_empty(&self)->bool{true}
 fn close_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(quote(0))}
 fn close(&mut self,_:&mut StepContext)->Result<(),OriginalTurnFailure>{Ok(())}
}
#[derive(Default)]
struct XlsxEditor;
#[derive(Default)]
struct StrictEditor;
struct NoConfigMutation;
struct NoDraftMutation;
trait BoundedNativeEditingEditor:Default {
 type Command;
 type Snapshot;
 type Mutation;
 type ConfigMutation;
 type DraftMutation;
 const NATIVE_MAXIMUM_RAW_BYTES:usize;
 const ROWS:usize;
 fn native_edit_extent(command:&Self::Command,snapshot:&Self::Snapshot,state:&protocol::InteractionState)->Option<usize>;
}
macro_rules! editor {
 ($editor:ident,$bytes:expr,$rows:expr) => {
  impl BoundedNativeEditingEditor for $editor {
   type Command=SnapshotEditingCommand<XlsxEditorCommand>;
   type Snapshot=XlsxSnapshot;
   type Mutation=XlsxMutation;
   type ConfigMutation=NoConfigMutation;
   type DraftMutation=NoDraftMutation;
   const NATIVE_MAXIMUM_RAW_BYTES:usize=$bytes;
   const ROWS:usize=$rows;
   fn native_edit_extent(command:&Self::Command,_:&Self::Snapshot,_:&protocol::InteractionState)->Option<usize>{
    xlsx_native_edit_encoded_size(command).filter(|bytes|*bytes<=Self::NATIVE_MAXIMUM_RAW_BYTES).map(|_|Self::ROWS)
   }
  }
 };
}
editor!(XlsxEditor,4096,65536);
editor!(StrictEditor,32,128);
struct EditorApp<E>(std::marker::PhantomData<E>);
trait ArtifactApp {type Mutation;}
impl<E:BoundedNativeEditingEditor> ArtifactApp for EditorApp<E> {type Mutation=E::Mutation;}
struct ArtifactOwnedToolJobContext<A>(std::marker::PhantomData<A>);
mod protocol {pub struct InteractionState;}
struct ArtifactCommandInputs<'a,A> {
 snapshot_owner:Option<&'a Arc<XlsxSnapshot>>,
 snapshot_read:ArtifactCommandSnapshotRead<'a,XlsxSnapshot>,
 app:std::marker::PhantomData<A>,
}
enum ArtifactCommandWorkStep<A:ArtifactApp>{
 Pending{stage:&'static str,preview:&'static[u8]},
 Progress{stage:&'static str,preview:&'static[u8]},
 Complete(Emit<A::Mutation>),
}
enum InteractiveJobCloseStep{
 Pending{progress:usize},
 Complete{progress:usize},
}
trait ArtifactCommandWork<A:ArtifactApp> {
 fn tool_id(&self)->&'static str;
 fn extent(&self,command:&SnapshotEditingCommand<XlsxEditorCommand>,snapshot:&XlsxSnapshot,interaction:&protocol::InteractionState,context:Option<&ArtifactOwnedToolJobContext<A>>)->Option<usize>;
 fn original_wire_demands(&self,wire:&[u8],maximum_copy_bytes:usize)->Result<Option<RetirementDemand>,ValueError>;
 fn retains_original_wire(&self)->bool;
 fn receive_original_wire(&mut self,wire:&[u8],cx:&mut StepContext)->Result<Option<SnapshotEditingCommand<XlsxEditorCommand>>,OriginalTurnFailure>;
 fn receive_original_command(&mut self,command:&mut SnapshotEditingCommand<XlsxEditorCommand>,cx:&mut StepContext)->Result<bool,OriginalTurnFailure>;
 fn work_demands(&self,input:&ArtifactCommandInputs<'_,A>,maximum_copy_bytes:usize)->Result<RetirementDemand,ValueError>;
 fn step(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut StepContext)->Result<ArtifactCommandWorkStep<A>,OriginalTurnFailure>;
 fn close_step(&mut self,cx:&mut StepContext)->Result<InteractiveJobCloseStep,OriginalTurnFailure>;
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>;
 fn next_close_capacity_byte_demand(&self,maximum_copy_bytes:usize)->Result<usize,ValueError>;
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>;
 fn next_close_depth_demand(&self)->Result<usize,ValueError>;
 fn terminal_is_empty(&self)->bool;
 fn terminal_frame_release_bytes(&self)->Option<usize>;
}
fn xlsx_native_edit_encoded_size(command:&SnapshotEditingCommand<XlsxEditorCommand>)->Option<usize>{
 if let SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula{bytes})=command {Some(*bytes)} else {None}
}
fn adapter_law(){
 use adapter::XlsxArrayCreationCommandWork;
 let owner=Arc::new(XlsxSnapshot);
 let source=ArtifactCommandSnapshotRead{operation:Operation{generation:0,canonical_base_revision:[0;32]},source:owner.as_ref()};
 let mut input=ArtifactCommandInputs::<EditorApp<XlsxEditor>>{snapshot_owner:None,snapshot_read:source,app:std::marker::PhantomData};
 let mut work=XlsxArrayCreationCommandWork::<XlsxEditor>::default();
 let mut cx=StepContext(0,false);
 assert_eq!(work.tool_id(),"create-array-formula");
 assert_eq!(work.extent(&SnapshotEditingCommand::Native(XlsxEditorCommand::Other),&owner,&protocol::InteractionState,None),None);
 assert_eq!(work.extent(&SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula{bytes:5000}),&owner,&protocol::InteractionState,None),None);
 let mut command=SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula{bytes:24});
 assert_eq!(work.extent(&command,&owner,&protocol::InteractionState,None),Some(65_536));
 let strict=XlsxArrayCreationCommandWork::<StrictEditor>::default();
 assert_eq!(strict.extent(&command,&owner,&protocol::InteractionState,None),Some(128));
 assert!(strict.original_wire_demands(&[0;33],32).is_err());
 assert!(work.original_wire_demands(&[0;33],32).is_ok());
 assert!(work.step(&input,&mut cx).is_err());
 assert_eq!(cx.retained_progress(),0);
 input.snapshot_owner=Some(&owner);
 assert!(work.receive_original_command(&mut command,&mut cx).unwrap());
 let mut emitted=false;
 for _ in 0..20 {
  let demand=work.work_demands(&input,usize::MAX).unwrap();
  let before=cx.0;
  let step=work.step(&input,&mut cx).unwrap();
  assert_eq!(cx.0-before,demand.copy_bytes);
  if let ArtifactCommandWorkStep::Complete(_)=step{emitted=true;break;}
 }
 assert!(emitted);
 let mut closed=false;
 for _ in 0..20 {
  let copy=work.next_close_copy_byte_demand().unwrap();
  let before=cx.0;
  let step=work.close_step(&mut cx).unwrap();
  let progress=match step {
   InteractiveJobCloseStep::Pending{progress}=>progress,
   InteractiveJobCloseStep::Complete{progress}=>{closed=true;progress}
  };
  assert_eq!(cx.0-before,progress);
  assert_eq!(progress,copy);
  if closed{break;}
 }
 assert!(closed&&work.terminal_is_empty());
 assert_eq!(work.terminal_frame_release_bytes(),Some(std::mem::size_of::<XlsxArrayCreationCommandWork<XlsxEditor>>()));
}

fn main(){
 use work::{ArrayCreationStep,ArrayCreationWork};
 let snapshot=Arc::new(XlsxSnapshot);
 let source=ArtifactCommandSnapshotRead{operation:Operation{generation:0,canonical_base_revision:[0;32]},source:snapshot.as_ref()};
 for cut in 0..=13 {
  let mut work=ArrayCreationWork::default();
  let mut cx=StepContext(0,false);
  assert!(work.receive(&mut SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula{bytes:24}),&mut cx).unwrap());
  let mut emission=None;
  for _ in 0..cut {
   let before=cx.0;
   let demand=work.demand(usize::MAX).unwrap();
   let step=work.advance(&source,&snapshot,&mut emission,&mut cx).unwrap();
   assert_eq!(cx.0-before,demand.copy_bytes);
   if step==ArrayCreationStep::Emitted{break;}
  }
  assert_eq!(emission.is_some(),cut==13);
   if cut==13 { assert_eq!(work.declared_rows(),3); }
  let mut closed=false;
  for _ in 0..20 {
   let before=cx.0;
   let demand=work.close_demand(usize::MAX).unwrap();
   closed=cx.with_original_retirement(|cx|work.close(cx)).unwrap();
   assert_eq!(cx.0-before,demand.copy_bytes);
   if closed{break;}
  }
  assert!(closed&&work.terminal_is_empty());
 }
 adapter_law();
 println!("Verified original command composition, emitted Store rows and retirement across every shaped phase.");
}
'''
with tempfile.TemporaryDirectory(prefix="creation-work-", dir=ticket / "🗑️generated") as directory:
    root = Path(directory)
    shaped = root / "main.rs"
    binary = root / "law"
    shaped.write_text(shape + "\nmod work {\n" + source + "\n}\nmod adapter {\n" + adapter + "\n}\n")
    subprocess.run([shutil.which("rustc"), "--edition=2024", "-Awarnings", str(shaped), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
