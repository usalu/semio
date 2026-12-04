"""🧪 Exercise the actual worksheet work coordinator with shaped host and domain fixtures."""
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
parts = runpy.run_path(str(ticket / 'audit-xlsx-store-scratch-wrapper.py'))
host = parts['host']
body = parts['body']
head = parts['head']
editor = parts['editor']
lookup = parts['lookup']
host = host.replace('pub mod retained_command{pub mod __job{', 'pub mod retained_command{pub use crate::ArtifactCommandSnapshotRead;pub mod __job{')
host = host.replace('pub fn current(&self)->bool',
    'pub fn has_read(&self)->bool{true}\n'
    '  pub fn matches(&self,g:u64,r:[u8;32],owner:&std::sync::Arc<XlsxSnapshot>)->bool{'
    'self.0.commit_authority_matches(g,r)&&std::sync::Arc::ptr_eq(owner,&self.0.owner)}\n'
    '  pub fn current(&self)->bool')
host = host.replace('pub mod mutations { pub mod cell_address {',
    'pub mod mutations { pub mod recalculation { pub use crate::ArrayCreationPreview; } pub mod cell_address {')
host = host.replace('fn retained_progress(&self)->RetainedCloneProgress{self.receipt}',
    'fn retained_progress(&self)->RetainedCloneProgress{self.receipt}\n'
    ' fn reserved_return_progress(&self)->RetainedCloneProgress{Default::default()}\n'
    ' fn fresh_retained_progress_since(&self,_:RetainedCloneProgress,_:RetainedCloneProgress)->Result<RetainedCloneProgress,ValueError>{Ok(self.receipt)}\n'
    ' fn with_original_retirement<T>(&mut self,f:impl FnOnce(&mut StepContext<\'_>)->Result<T,OriginalTurnFailure>)->Result<T,OriginalTurnFailure>{'
    'let old=self.retiring;self.retiring=true;let result=f(self);self.retiring=old;result}')
host = host.replace('impl ErasedSnapshotRetirement for XlsxWorksheetAddress{}',
    'impl ErasedSnapshotRetirement for XlsxWorksheetAddress{}\nimpl ErasedSnapshotRetirement for String{}')
host = host.replace('pub fn artifact_retirement_admit_owned(x:&mut Option<XlsxWorksheetAddress>',
    "pub fn artifact_retirement_admit_owned<T:ErasedSnapshotRetirement+'static>(x:&mut Option<T>")
host = host.replace('pub struct ArrayWorksheetIngress(pub usize,pub (usize,u16,u64),array_input::lifecycle::RetainedArrayInput);',
    'pub enum ArrayWorksheetIngressStep{Waiting,Progress,Ready,InvalidRange,InvalidFormula}\n'
    '#[derive(Default)]pub struct ArrayWorksheetIngress(pub usize,pub (usize,u16,u64),array_input::lifecycle::RetainedArrayInput,pub Option<String>);')
host = host.replace('read.0.lease.unwrap(),array_input::lifecycle::RetainedArrayInput)',
    'read.0.lease.unwrap(),array_input::lifecycle::RetainedArrayInput,None)')
host = host.replace('pub struct RetainedArrayInput;',
    '#[derive(Default)]pub struct RetainedArrayInput;')
host = host.replace('impl RetainedArrayInput {pub fn sheet_name_for',
    'impl RetainedArrayInput {pub fn ready_bounds(&self)->Option<(u32,u32,u32,u32)>{Some((2,1,4,1))}pub fn sheet_name_for')
host = host.replace('pub mod array_input {',
    'pub mod array_input {\n pub mod formula { use super::*;pub struct ArrayFormulaTransfer;'
    'impl ArrayFormulaTransfer {pub fn take_demand()->RetirementDemand {quote()}}}\n')
host = host.replace(' pub struct OriginalWorksheetRead(pub SnapshotRead<XlsxSnapshot>,pub u64,pub u8);',
    ' pub struct OriginalWorksheetRead(pub SnapshotRead<XlsxSnapshot>,pub u64,pub u8);\n pub use crate::session;')

more = r'''
extern crate self as semio_s_artifact_stdio_contract;
pub mod editing { pub enum SnapshotEditingCommand<C> {Native(C)} }
pub enum XlsxEditorCommand{CreateArrayFormula(String)}
pub struct Operation{pub generation:u64,pub canonical_base_revision:[u8;32]}
pub struct ArtifactCommandSnapshotRead<'a,T>{pub operation:&'a Operation,pub original:&'a std::cell::RefCell<Option<SnapshotRead<T>>>}
fn quote()->RetirementDemand{RetirementDemand{copy_bytes:8,depth:1,..Default::default()}}
pub struct ArrayCreationPreview{formula:String,worksheet:XlsxWorksheetAuthority}
pub mod array_preview{
 use super::*;
 pub fn array_preview_birth_demand()->RetirementDemand{quote()}
 pub fn receive_array_preview(
  read:&retained_source::OriginalWorksheetRead,_:u64,_:[u8;32],owner:&std::sync::Arc<XlsxSnapshot>,
  worksheet:&mut Option<XlsxWorksheetAuthority>,_:(u32,u32,u32,u32),formula:&mut Option<String>,
  output:&mut Option<ArrayCreationPreview>,cx:&mut StepContext<'_>,
 )->Result<bool,OriginalTurnFailure>{
  assert!(read.matches_turn(cx)&&read.current());
  assert!(worksheet.as_ref().unwrap().matches_snapshot(owner));
  array_input::paid_input_step(cx,quote(),1,||*output=Some(ArrayCreationPreview{
   formula:formula.take().unwrap(),worksheet:worksheet.take().unwrap(),
  }))
 }
}
pub mod session{
 use super::*;
 use retained_source::OriginalWorksheetRead;
 type Cursor=Option<Box<WorksheetAddressCursor>>;
 type Source=Option<OriginalWorksheetRead>;
 #[derive(Clone,Copy,PartialEq,Eq)]
 pub enum WorksheetRevisionSessionPhase{Complete,Working}
 pub struct WorksheetRevisionSession{done:bool}
 impl WorksheetRevisionSession{
  pub fn birth_demand()->RetirementDemand{quote()}
  pub fn retirement_demand()->RetirementDemand{quote()}
  pub fn phase(&self,_:&Cursor,_:&Source)->WorksheetRevisionSessionPhase{
   if self.done{WorksheetRevisionSessionPhase::Complete}else{WorksheetRevisionSessionPhase::Working}
  }
  pub fn demand(&self,_:&Cursor,_:&Source)->Result<(RetirementDemand,bool),ValueError>{Ok((quote(),false))}
  pub fn receive(_:&OriginalWorksheetRead,slot:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
   array_input::paid_input_step(cx,quote(),1,||*slot=Some(Self{done:false}))
  }
  pub fn advance(&mut self,cursor:&mut Cursor,source:&mut Source,result:&mut Option<Result<(),&'static str>>,
   generation:u64,revision:[u8;32],_:&std::sync::Arc<XlsxSnapshot>,cx:&mut StepContext<'_>,
  )->Result<bool,OriginalTurnFailure>{
   assert!(source.as_ref().unwrap().0.commit_authority_matches(generation,revision));
   array_input::paid_input_step(cx,quote(),1,||{
    let cursor=cursor.as_mut().unwrap();
    cursor.revision_done=true;cursor.retained_revision_count+=1;
    *result=Some(Ok(()));self.done=true;
   })
  }
  pub fn retire(slot:&mut Option<Self>,_:&Cursor,_:&Source,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
   assert!(cx.retiring&&slot.as_ref().unwrap().done);
   array_input::paid_input_step(cx,quote(),1,||{slot.take();})
  }
  pub fn close_demand(&self,_:&Cursor,_:&Source)->Result<RetirementDemand,ValueError>{Ok(quote())}
  pub fn close_step(&mut self,_:&mut Cursor,_:&mut Source,_:&mut Option<Result<(),&'static str>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
   assert!(cx.retiring);array_input::paid_input_step(cx,quote(),1,||self.done=true)
  }
 }
}
impl ingress::ArrayWorksheetIngress{
 pub fn receive(&mut self,command:&mut editing::SnapshotEditingCommand<XlsxEditorCommand>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let editing::SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula(ref mut formula))=command;
  array_input::paid_input_step(cx,quote(),1,||self.3=Some(std::mem::take(formula)))
 }
 pub fn demand(&self,_:&ingress::WorksheetLookupOwners,_:usize)->Result<RetirementDemand,ValueError>{Ok(quote())}
 pub fn advance(&mut self,source:&ArtifactCommandSnapshotRead<'_,XlsxSnapshot>,snapshot:&std::sync::Arc<XlsxSnapshot>,
  owners:&mut ingress::WorksheetLookupOwners,cx:&mut StepContext<'_>,
 )->Result<ingress::ArrayWorksheetIngressStep,OriginalTurnFailure>{
  if !array_input::paid_input_step(cx,quote(),1,||{
   let read=source.original.borrow_mut().take().unwrap();
   let cursor=Box::new(WorksheetAddressCursor{
    output:Vec::new(),lookup_progress:false,revision_done:false,retained_revision_count:0,
    snapshot:Some(std::sync::Arc::downgrade(snapshot)),closing:false,workbook:vec![2,4,6],worksheet:Vec::new(),shared_strings:Vec::new(),frames:Vec::new()
   });
   self.0=std::ptr::from_ref(cursor.as_ref()) as usize;self.1=read.lease.unwrap();
   owners.read=Some(retained_source::OriginalWorksheetRead(read,source.operation.generation,cx.identity));
   owners.cursor=Some(cursor);
  })?{return Ok(ingress::ArrayWorksheetIngressStep::Waiting)}
  Ok(ingress::ArrayWorksheetIngressStep::Ready)
 }
 pub fn take_formula(&mut self,out:&mut Option<String>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  array_input::paid_input_step(cx,quote(),1,||*out=self.3.take())
 }
 pub fn terminal_is_empty(&self,owners:&ingress::WorksheetLookupOwners)->bool{
  self.3.is_none()&&owners.cursor.is_none()&&owners.read.is_none()
 }
 pub fn close_demand(&self,_:&ingress::WorksheetLookupOwners,_:usize)->Result<RetirementDemand,ValueError>{Ok(quote())}
 pub fn close_step(&mut self,owners:&mut ingress::WorksheetLookupOwners,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  array_input::paid_input_step(cx,quote(),1,||{
   if owners.cursor.is_some(){owners.cursor.take();}
   else if owners.read.is_some(){owners.read.take();}
   else{self.3.take();}
  })?;
  Ok(InteractiveJobCloseStep::Pending{progress:cx.receipt})
 }
}

#[test]
fn worksheet_worker_delivers_the_preview_and_closes_at_each_short_granted_prefix(){
 use worksheet_work::{ArrayWorksheetStep as S,ArrayWorksheetWork};
 for cut in 0..64 {
  let (_,original)=fixture();
  let snapshot=std::sync::Arc::clone(&original.0.owner);
  let operation=Operation{generation:11,canonical_base_revision:[3;32]};
  let input=std::cell::RefCell::new(Some(original.0));
  let carrier=ArtifactCommandSnapshotRead{operation:&operation,original:&input};
  let mut worker=ArrayWorksheetWork::default();
  let mut preview=None;
  let formula=String::from("1+2");
  let pointer=formula.as_ptr();
  let mut command=editing::SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula(formula));
  assert!(worker.receive(&mut command,&mut test_turn(grant(),false)).unwrap());

  let mut done=false;
  let mut traversal=0;
  for _ in 0..cut {
   if worker.original_read().is_some(){
    let mut foreign=test_turn(grant(),false);foreign.identity=2;
    assert!(worker.advance(&carrier,&snapshot,&mut preview,&mut foreign).is_err());
   }
   let d=worker.demand(4096).unwrap();
   if d.copy_bytes>0 {
    let mut less=grant();less.maximum_copy_bytes=d.copy_bytes-1;
    assert_eq!(worker.advance(&carrier,&snapshot,&mut preview,&mut test_turn(less,false)).unwrap(),S::Waiting);
   }
   let state=worker.advance(&carrier,&snapshot,&mut preview,&mut test_turn(grant(),false)).unwrap();
   match state{
    S::PreviewReady=>{done=true;break;}
    S::WorksheetProgress=>traversal+=1,
    S::InputProgress|S::PreparationProgress|S::Waiting=>{}
    _=>panic!("{state:?}"),
   }
  }
  if cut==63{assert!(done&&traversal==1)}
  if let Some(preview)=preview.take(){
   assert_eq!(preview.formula.as_ptr(),pointer);
   assert!(preview.worksheet.matches_snapshot(&snapshot));
   assert_eq!(worker.original_read().unwrap().0.lease,Some((13,2,7)));
   drop(preview);
  }
  for _ in 0..64 {
   if worker.terminal_is_empty(){break}
   assert!(worker.close_demand(4096).unwrap().depth>0);
   worker.close_step(&mut test_turn(grant(),true)).unwrap();
  }
  assert!(worker.terminal_is_empty());
 }
}
'''
more = more.replace('  if !array_input::paid_input_step(cx,quote(),1,||{\n   let read=',
    '  let identity=cx.identity;\n  if !array_input::paid_input_step(cx,quote(),1,||{\n   let read=')
more = more.replace('source.operation.generation,cx.identity','source.operation.generation,identity')
with tempfile.TemporaryDirectory(prefix='worksheet-work-', dir=ticket / '🗑️generated') as work:
    place = Path(work)
    code = editor / 'worksheet-work.rs'
    scratch = editor / '🔎️lookup/scratch.rs'
    authority = editor / '🔎️lookup/authority.rs'
    source = place / 'law.rs'
    source.write_text(head + body + host + f'\n#[path = "{scratch}"] pub mod scratch;\n#[path = "{authority}"] pub mod authority;\n' +
        lookup.replace('mod lookup {','pub mod lookup {') + parts['law'] + more + f'\n#[path = "{code}"] mod worksheet_work;\n')
    executable = place / ('law.exe' if sys.platform == 'win32' else 'law')
    subprocess.run([shutil.which('rustc'), '--edition=2021', '--test', '-Awarnings', str(source), '-o', str(executable)], check=True, timeout=30)
    subprocess.run([str(executable)], check=True, timeout=10)
