"""🧪 Exercise live issued scratch effects with shaped Store and host authority."""
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
editor = next(Path('✏️s').glob('**/📕️xlsx/**/🧱️base/✏️editor/🎮️commands')).resolve()
base = editor.parent.parent / '🧬️schema/💡️inferences/🧭️cell-address'

def rust_string(file, start):
    return file.read_text().split(start, 1)[1].split('\n"""', 1)[0]

head = rust_string(ticket / 'audit-xlsx-scratch-funded.py', 'head=r"""').split('#[path =', 1)[0]
head = head.replace('#[derive(Debug,Default)]', '#[derive(Debug,Default,Clone,Copy,PartialEq,Eq)]')
head = re.sub(r'#\[derive\(Debug\)\]pub struct ValueError;impl ValueError\{[^\n]*', '', head)
effect = editor.parent / '📖️worksheet-read/effect.rs'
head += f'\nextern crate self as semio_s_artifact_stdio_xlsx_base_worksheet_source;\npub use crate::retained_source::OriginalWorksheetRead;\n#[path = "{effect}"] pub mod effect;\n'
body = rust_string(ticket / 'audit-xlsx-scratch-selection.py', 'body=r"""').split('fn main(){', 1)[0]
body = body.replace('GROWTH', str(base / '💾️scratch-growth/🦀️.rs')).replace('SELECTION', str(base / '💾️scratch-selection/🦀️.rs'))
body = body.replace('enum WorksheetAddressStatus{','pub enum WorksheetAddressStatus{Progress,NeedOutputCapacity(usize),NeedBudget(usize),NeedOutputCopy(usize),')
body = body.replace('struct XlsxSnapshot;', 'pub struct XlsxSnapshot;').replace('struct WorksheetAddressCursor{','pub struct WorksheetAddressCursor{output:Vec<u8>,lookup_progress:bool,revision_done:bool,retained_revision_count:u8,')
body = body.replace(' use std::sync::Arc;', ' pub use crate::{artifact_retirement_admit_owned,artifact_retirement_box_close_step,artifact_retirement_box_demands,artifact_retirement_owned_birth_demands};\n use std::sync::Arc;')


host = r'''
extern crate self as semio_plugin;
extern crate self as semio_os_kernel;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_mutations;
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod snapshot { pub use crate::XlsxSnapshot; } pub mod mutations { pub mod cell_address {
 pub use crate::{WorksheetAddressCursor, WorksheetAddressStatus,WorksheetDiscoveryStatus, XlsxWorksheetAddress, XlsxWorksheetAuthority};
 pub use crate::selection::{WorksheetScratchSelection,WorksheetScratchFailure,WorksheetScratchPhase};
}}}}}}}
#[derive(Debug)]pub struct ValueError(RetainedCloneProgress);
pub enum ValueRefusalKind{AllocationFailed,InvariantViolated}
impl ValueError{
 pub fn invariant(_:&str)->Self{Self(Default::default())}
 pub fn literal(_kind:ValueRefusalKind,message:&str)->Self{Self::invariant(message)}
 pub fn with_retained_progress(self,progress:RetainedCloneProgress)->Self{Self(progress)}
}
impl RetainedAllocationEffect<'_>{pub fn performed_work(&self)->u128{u128::from(self.work)}}
impl WorksheetAddressCursor{
 pub fn fresh_output_demand(&self,n:usize)->Option<usize>{(self.output.capacity()==0&&n>0).then_some(n)}
 pub fn storage_demand(&self,status:WorksheetAddressStatus)->Storage{
  let capacity_bytes=if let WorksheetAddressStatus::NeedOutputCapacity(n)=status{n.saturating_sub(self.output.capacity())}else{0};
  Storage{capacity_bytes}
 }
 pub fn retained_revision_count(&self)->u8{self.retained_revision_count}
 pub fn retained_revision_pending(&self,_:&std::sync::Arc<XlsxSnapshot>)->Result<bool,&'static str>{Ok(!self.revision_done)}
 pub fn discover(&mut self,_:&std::sync::Arc<XlsxSnapshot>,_:&str,_:usize)->Result<(usize,usize,WorksheetDiscoveryStatus),&'static str>{
  use WorksheetAddressStatus as A;
  use WorksheetDiscoveryStatus as S;
  if !self.lookup_progress{self.lookup_progress=true;return Ok((1,0,S::Address(A::Progress)))}
  if self.workbook.len()<8{return Ok((0,0,S::Address(A::NeedWorkbookBytes(8))))}
  if !self.revision_done{return Ok((0,0,S::Revision))}
  if self.output.capacity()<8{return Ok((0,0,S::Address(A::NeedOutputCapacity(8))))}
  self.output.push(1);
  Ok((1,1,S::Address(A::Complete)))
 }
 pub fn snapshot_binding_matches(&self,s:&XlsxSnapshot)->Option<bool>{self.snapshot.as_ref().map(|w|std::ptr::eq(w.as_ptr(),s))}
 pub fn reserve(&mut self, status:WorksheetAddressStatus)->Result<Storage,&'static str>{
  let WorksheetAddressStatus::NeedOutputCapacity(n)=status else{return Err("wrong")};
  self.output.try_reserve_exact(n).map_err(|_|"allocation")?;Ok(Storage{capacity_bytes:self.output.capacity()})
 }
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum WorksheetDiscoveryStatus{Revision,Address(WorksheetAddressStatus)}
pub struct Storage{capacity_bytes:usize}
pub struct XlsxWorksheetAddress(Vec<u8>);
pub struct XlsxWorksheetAuthority(std::sync::Weak<XlsxSnapshot>,XlsxWorksheetAddress);
impl XlsxWorksheetAuthority{
 pub fn matches_snapshot(&self,s:&XlsxSnapshot)->bool{std::ptr::eq(self.0.as_ptr(),s)}
 pub fn into_parts(self,s:&XlsxSnapshot)->Result<(XlsxWorksheetAddress,usize),&'static str>{
  if !self.matches_snapshot(s){return Err("snapshot")}
  Ok((self.1,0))
 }
}
impl WorksheetAddressCursor {
 pub fn finish_authority(&mut self,owner:&std::sync::Arc<XlsxSnapshot>)->Result<XlsxWorksheetAuthority,&'static str>{
  let source=self.snapshot.as_ref().filter(|w|std::ptr::eq(w.as_ptr(),owner.as_ref())).ok_or("snapshot")?;
  if self.output.is_empty(){return Err("no output")}
  Ok(XlsxWorksheetAuthority(source.clone(),XlsxWorksheetAddress(std::mem::take(&mut self.output))))
 }
}
pub trait ErasedSnapshotRetirement{}
impl ErasedSnapshotRetirement for XlsxWorksheetAddress{}
pub fn artifact_retirement_owned_birth_demands<T>(x:&Option<T>)->Result<RetirementDemand,ValueError>{
 Ok(RetirementDemand{depth:usize::from(x.is_some()),..Default::default()})
}
pub fn artifact_retirement_box_demands(_:&Box<dyn ErasedSnapshotRetirement>,_:usize)->Result<RetirementDemand,ValueError>{
 Ok(RetirementDemand{depth:1,..Default::default()})
}
pub fn artifact_retirement_admit_owned(x:&mut Option<XlsxWorksheetAddress>,p:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
 *p=x.take().map(|value|Box::new(value) as Box<dyn ErasedSnapshotRetirement>);
 RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}
}
pub fn artifact_retirement_box_close_step(p:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:usize,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll{
 p.take();
 RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0})
}
#[derive(Clone,Copy)]pub struct OriginalSourceBinding(u8);
impl OriginalSourceBinding{
 pub fn borrow(cx:&StepContext<'_>)->Self{Self(cx.identity)}
 pub fn matches(&self,cx:&StepContext<'_>)->bool{self.0==cx.identity}
}

pub mod retained_source {
 use super::*;
 pub struct OriginalWorksheetRead(pub SnapshotRead<XlsxSnapshot>,pub u64,pub u8);
 impl OriginalWorksheetRead{
  pub fn retained_scratch_read(&self)->Result<&SnapshotRead<XlsxSnapshot>,ValueError>{Ok(&self.0)}
  pub fn snapshot(&self)->&XlsxSnapshot{self.0.get()}
  pub fn current(&self)->bool{self.0.generation==self.1}
  pub fn matches_turn(&self,cx:&StepContext<'_>)->bool{self.2==cx.identity}

  pub fn scratch_issuer(&self,cx:&StepContext<'_>)->Result<(&SnapshotRead<XlsxSnapshot>,u64,[u8;32]),ValueError>{
   if self.2!=cx.identity||(!cx.retiring&&self.1!=self.0.generation){return Err(ValueError::invariant("source"))}
   Ok((&self.0,self.1,self.0.revision))
  }
 }
}
pub mod ingress {
 use super::*;
 pub struct ArrayWorksheetIngress(pub usize,pub (usize,u16,u64),array_input::lifecycle::RetainedArrayInput);
 #[derive(Default)]pub struct WorksheetLookupOwners{pub cursor:Option<Box<WorksheetAddressCursor>>,pub read:Option<retained_source::OriginalWorksheetRead>}
 impl ArrayWorksheetIngress {
  pub fn from_issued(cursor:&WorksheetAddressCursor,read:&retained_source::OriginalWorksheetRead)->Self{
   Self(std::ptr::from_ref(cursor) as usize,read.0.lease.unwrap(),array_input::lifecycle::RetainedArrayInput)
  }
  pub fn input(&self)->Option<&array_input::lifecycle::RetainedArrayInput>{Some(&self.2)}
  pub fn check_cursor(&self,cursor:&WorksheetAddressCursor,read:&retained_source::OriginalWorksheetRead)->Result<(),ValueError>{
   if self.0!=std::ptr::from_ref(cursor) as usize||Some(self.1)!=read.0.lease{return Err(ValueError::invariant("issued"))}
   Ok(())
  }
 }
}
#[derive(Debug)]pub struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure{fn from(_:ValueError)->Self{Self}}
pub enum RetainedWorkPoll{Complete(RetainedWorkOutcome)}
pub enum InteractiveJobCloseStep{Complete{progress:RetainedCloneProgress},Pending{progress:RetainedCloneProgress}}
pub struct Parent;
impl Parent{pub fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),OriginalTurnFailure>{Ok(())}}
pub struct StepContext<'a>{grant:RetainedCloneGrant,identity:u8,retiring:bool,receipt:RetainedCloneProgress,marker:Option<usize>,lifetime:std::marker::PhantomData<&'a()>}
impl StepContext<'_>{
 fn retained_progress(&self)->RetainedCloneProgress{self.receipt}
 fn original_source_parent(&self)->Result<Parent,OriginalTurnFailure>{Ok(Parent)}
 fn original_retirement_active(&self)->bool{self.retiring}
 fn should_yield(&self)->bool{false}
 fn is_cancelled(&self)->bool{false}
 fn fuel_remaining(&self)->u64{1}
 fn retained_grant(&self)->RetainedCloneGrant{self.grant}
 fn retained_work_can_enter(&self,d:RetirementDemand)->bool{
  let g=self.grant;g.maximum_items==1&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth
 }
 fn with_original_source_effect<R>(&mut self,g:RetainedCloneGrant,f:impl FnOnce(&mut StepContext<'_>,&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{
  let mut marker=None;let mut turn=effect(g,1,&mut marker);let r=f(self,&mut turn);let w=turn.performed_work();self.marker=marker;Ok(Some((r,w)))
 }
}
fn progress(step:&RetainedCloneStep)->RetainedCloneProgress{match step{RetainedCloneStep::Complete(p)|RetainedCloneStep::Progress(p)=>*p}}
pub fn receive_original_retained_work(cx:&mut StepContext<'_>,turn:RetainedWorkOutcome)->Result<RetainedCloneStep,OriginalTurnFailure>{
 assert!(turn.work<=1);let step=turn.result?;
 let p=progress(&step);let g=cx.grant;
 assert!(p.copied_items<=1&&p.copied_bytes<=g.maximum_copy_bytes&&p.retained_capacity_bytes<=g.maximum_capacity_bytes&&p.released_bytes<=g.maximum_release_bytes);
 if let Some(marker)=cx.marker{assert_eq!(p.retained_capacity_bytes,marker);}
 cx.receipt=p;Ok(step)
}
pub fn close_original_source_effect_step(cx:&mut StepContext<'_>,d:RetirementDemand,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
 let mut p=RetainedCloneProgress::default();
 if cx.retained_work_can_enter(d){
  let Some((RetainedWorkPoll::Complete(turn),work))=cx.with_original_source_effect(cx.grant,|_,effect|f(effect))? else{unreachable!()};
  assert!(work<=1);p=progress(&receive_original_retained_work(cx,turn)?);
 }
 Ok(InteractiveJobCloseStep::Pending{progress:p})
}
pub mod array_input {
 use super::*;
 pub mod lifecycle {
  use super::*;
  pub struct RetainedArrayInput;
  impl RetainedArrayInput {pub fn sheet_name_for(&self,_:&StepContext<'_>)->Option<&str>{Some("Sheet")}}
 }
 pub fn paid_input_step(cx:&mut StepContext<'_>,d:RetirementDemand,_:u64,f:impl FnOnce())->Result<bool,OriginalTurnFailure>{
  if !cx.retained_work_can_enter(d){return Ok(false)}
  f();cx.receipt=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};Ok(true)
 }
}
pub mod retained_command{pub mod __job{pub use crate::{InteractiveJobCloseStep,OriginalSourceBinding,OriginalTurnFailure,StepContext,close_original_source_effect_step,receive_original_retained_work};}}
'''
law = r'''
fn test_turn(g:RetainedCloneGrant, retiring:bool)->StepContext<'static>{
 StepContext{grant:g,identity:1,retiring,receipt:Default::default(),marker:None,lifetime:std::marker::PhantomData}
}
fn fixture()->(WorksheetAddressCursor,retained_source::OriginalWorksheetRead){
 let owner=std::sync::Arc::new(XlsxSnapshot);
 let cursor=WorksheetAddressCursor{output:Vec::new(),lookup_progress:false,revision_done:false,retained_revision_count:0,snapshot:Some(std::sync::Arc::downgrade(&owner)),closing:false,workbook:vec![2,4,6],worksheet:Vec::new(),shared_strings:Vec::new(),frames:Vec::new()};
 let source=retained_source::OriginalWorksheetRead(SnapshotRead{owner,lease:Some((13,2,7)),generation:11,revision:[3;32]},11,1);
 (cursor,source)
}
#[test]
fn seat_each_scratch_cut_and_release_the_uninstalled_or_old_allocation(){
 for cut in 0..16 {
  let (mut cursor,mut source)=fixture();
  let issued=ingress::ArrayWorksheetIngress::from_issued(&cursor,&source);
  let mut work=scratch::WorksheetScratchWork::default();
  let original=cursor.workbook.capacity();
  let mut retained=0;
  let mut released=0;
  let status=WorksheetAddressStatus::NeedWorkbookBytes(8);
  let mut foreign=test_turn(grant(),false);foreign.identity=2;
  assert!(work.capture(&issued,&cursor,&source,status,&mut foreign).is_err());
  let mut other=fixture().0;
  other.snapshot=Some(std::sync::Arc::downgrade(&source.0.owner));
  assert!(work.capture(&issued,&other,&source,status,&mut test_turn(grant(),false)).is_err());

  assert!(work.capture(&issued,&cursor,&source,status,&mut test_turn(grant(),false)).unwrap());

  for _ in 0..cut {
   if work.terminal_is_empty(){break}
   let q=work.demand(&cursor,&source).unwrap();
   let mut narrow=grant();narrow.maximum_copy_bytes=q.copy_bytes-1;
   let mut turn=test_turn(narrow,false);
   assert!(!work.advance(&mut cursor,&source,&mut turn).unwrap());
   assert_eq!(turn.receipt,Default::default());
   let mut turn=test_turn(grant(),false);
   work.advance(&mut cursor,&source,&mut turn).unwrap();
   retained+=turn.receipt.retained_capacity_bytes; released+=turn.receipt.released_bytes;
  }
  source.0.generation=12;
  for _ in 0..16 {
   if work.terminal_is_empty(){break}
   let q=work.close_demand(&cursor,&source).unwrap();
   assert!(q.depth>0);
   let mut turn=test_turn(grant(),true);
   work.close_step(&cursor,&source,&mut turn).unwrap();
   released+=turn.receipt.released_bytes;
  }
  assert!(work.terminal_is_empty());assert_eq!(cursor.workbook[..3],[2,4,6]);
  assert_eq!(original+retained,released+cursor.workbook.capacity());
  if cut==15{assert_eq!(cursor.workbook.len(),8);}
 }
}
#[test]
fn output_requires_fresh_capacity_and_reports_the_actual_allocation(){
 let (mut cursor,source)=fixture();
 let issued=ingress::ArrayWorksheetIngress::from_issued(&cursor,&source);
 let demand=scratch::worksheet_output_demand(&cursor,8).unwrap();
 let mut short=grant();short.maximum_capacity_bytes=demand.capacity_bytes-1;
 assert!(!scratch::reserve_worksheet_output(&issued,&mut cursor,&source,8,&mut test_turn(short,false)).unwrap());
 assert_eq!(cursor.output.capacity(),0);
 let mut turn=test_turn(grant(),false);
 assert!(scratch::reserve_worksheet_output(&issued,&mut cursor,&source,8,&mut turn).unwrap());
 assert_eq!(turn.marker,Some(cursor.output.capacity()));
 assert!(scratch::worksheet_output_demand(&cursor,9).is_err());
}
#[test]
fn worksheet_authority_moves_original_address_and_closes_after_stale_epoch(){
 let (mut cursor,mut source)=fixture();
 cursor.output=vec![2,4,6,8];
 let address=cursor.output.as_ptr();
 let owner=std::sync::Arc::clone(&source.0.owner);
 let mut output=authority::WorksheetAuthorityWork::default();
 let issued=ingress::ArrayWorksheetIngress::from_issued(&cursor,&source);
 let quote=authority::WorksheetAuthorityWork::finish_demand();
 let mut short=grant();short.maximum_copy_bytes=quote.copy_bytes-1;
 assert!(!output.finish(&issued,&mut cursor,&source,&owner,&mut test_turn(short,false)).unwrap());
 assert_eq!(cursor.output.as_ptr(),address);
 assert!(output.finish(&issued,&mut cursor,&source,&owner,&mut test_turn(grant(),false)).unwrap());
 assert_eq!(output.preview_input(&source,&test_turn(grant(),false)).unwrap().as_ref().unwrap().1.0.as_ptr(),address);
 source.0.generation+=1;
 assert!(output.preview_input(&source,&test_turn(grant(),false)).is_err());
 for _ in 0..4 {
  if output.terminal_is_empty(){break}
  assert!(output.close_demand(4096).unwrap().depth>0);
  output.close_step(&source,&mut test_turn(grant(),true)).unwrap();
 }
 assert!(output.terminal_is_empty());
 assert_eq!(std::sync::Arc::weak_count(&owner),1);
}

#[test]
fn discovery_stops_at_revision_then_materializes_the_original_address(){
 use lookup::discovery::{WorksheetDiscoveryStep as S,WorksheetDiscoveryWork};
 let (cursor,source)=fixture();
 let owner=std::sync::Arc::clone(&source.0.owner);
 let mut owners=ingress::WorksheetLookupOwners{cursor:Some(Box::new(cursor)),read:Some(source)};
 let issued=ingress::ArrayWorksheetIngress::from_issued(owners.cursor.as_deref().unwrap(),owners.read.as_ref().unwrap());
 let mut discovery=WorksheetDiscoveryWork::default();
 let mut saw_revision=false;
 let mut done=false;
 let mut allocations=0;
 for _ in 0..64 {
  let quote=discovery.demand(&issued,&owners).unwrap();
  if quote.copy_bytes!=0 {
   let mut narrow=grant();narrow.maximum_copy_bytes=quote.copy_bytes-1;
   assert_eq!(discovery.advance(&issued,&mut owners,&owner,&mut test_turn(narrow,false)).unwrap(),S::Waiting);
  }
  let mut cx=test_turn(grant(),false);
  let progress=discovery.advance(&issued,&mut owners,&owner,&mut cx).unwrap();
  allocations+=cx.receipt.retained_capacity_bytes;
  match progress {
   S::Revision=>{
    assert!(!saw_revision);
    assert!(discovery.acknowledge_revision(&issued,&owners,&owner,&mut test_turn(grant(),false)).is_err());
    owners.cursor.as_mut().unwrap().revision_done=true;
    assert!(discovery.acknowledge_revision(&issued,&owners,&owner,&mut test_turn(grant(),false)).is_err());
    owners.cursor.as_mut().unwrap().retained_revision_count=1;
    assert!(discovery.acknowledge_revision(&issued,&owners,&owner,&mut test_turn(grant(),false)).unwrap());
    saw_revision=true;
   }
   S::Complete=>{done=true;break;}
   S::Waiting|S::Progress|S::Traversal=>{}
   S::Refused(r)=>panic!("{r}"),
  }
 }
 assert!(saw_revision&&done&&allocations>=16);
 assert!(!discovery.terminal_is_empty());
 for _ in 0..8 {
  if discovery.terminal_is_empty(){break;}
  discovery.close_step(&issued,&owners,&mut test_turn(grant(),true)).unwrap();
 }
 assert!(discovery.terminal_is_empty());
}

'''

with tempfile.TemporaryDirectory(prefix='issued-scratch-', dir=ticket / '🗑️generated') as work:
    place = Path(work)
    scratch = editor / '🔎️lookup/scratch.rs'
    authority = editor / '🔎️lookup/authority.rs'
    source = place / 'law.rs'
    discovery = editor / '🔎️lookup/discovery.rs'
    raw = (editor / '🔎️lookup/🦀️.rs').read_text()
    raw = re.sub(r'^#\[path = ".*"\]\npub mod \w+;\n', '', raw, flags=re.MULTILINE)
    lookup = f'\nmod lookup {{\n{raw}\n pub use crate::{{authority,ingress,scratch}};\n#[path = "{discovery}"] pub mod discovery;\n}}\n'
    source.write_text(head + body + host + f'\n#[path = "{scratch}"] pub mod scratch;\n#[path = "{authority}"] pub mod authority;\n' + lookup + law)
    executable = place / ('law.exe' if sys.platform == 'win32' else 'law')
    subprocess.run([shutil.which('rustc'), '--edition=2021', '--test', '-Awarnings', str(source), '-o', str(executable)], check=True, timeout=30)
    subprocess.run([str(executable)], check=True, timeout=10)
