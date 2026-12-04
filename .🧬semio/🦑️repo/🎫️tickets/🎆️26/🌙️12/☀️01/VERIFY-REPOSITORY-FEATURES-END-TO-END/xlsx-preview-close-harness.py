"""🧪 Compile and exercise the live XLSX Store-read owner with API-shaped fixtures."""
from pathlib import Path
import subprocess,shutil,tempfile,os
ticket=Path(__file__).parent
live=next(Path("✏️s").glob("**/📕️xlsx/**/🧱️base/✏️editor/📖️worksheet-read/🦀️.rs")).resolve()
header=r'''
#![feature(allocator_api)]
#![allow(dead_code,private_interfaces)]
extern crate self as semio_os_kernel;
extern crate self as semio_plugin;
extern crate self as semio_framework_value;
extern crate self as semio_framework_value_control_contract;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_mutations;
use std::{sync::{Arc,atomic::{AtomicBool,Ordering}},cell::RefCell};
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{pub mod snapshot{pub use crate::XlsxSnapshot;}pub mod vocabulary{pub mod revision{pub use crate::RevisionPollTurn;}}pub mod mutations{pub mod cell_address{pub use crate::WorksheetAddressCursor;}pub mod create_array_formula{pub use crate::CreateArrayFormula;}pub mod recalculation{pub use crate::ArrayCreationPreview;}}}}}}}
pub mod retained_clone{pub use crate::RetainedCloneProgress;}
pub mod retirement{pub mod allocation_return{pub use crate::shared::{SharedArcPublication,shared_publication_start,shared_publication_start_demand,shared_uninitialized_demand,shared_uninitialized_work_demand,try_uninitialized_arc_into,uninitialized_arc_release_demand,release_uninitialized_arc_from,shared_allocation_bytes};}}
pub mod retained_command{pub use crate::ArtifactCommandSnapshotRead;pub mod __job{pub use crate::{close_original_source_effect_step,receive_original_retained_work,InteractiveJobCloseStep,OriginalSourceBinding,OriginalTurnFailure,StepContext};}}
pub mod os_store{pub mod snapshot_read{pub use crate::{SnapshotRead,artifact_retirement_owned_birth_demands,artifact_retirement_admit_owned,artifact_retirement_box_demands,artifact_retirement_box_close_step,artifact_retirement_admit_shared_lease,artifact_retirement_shared_lease_birth_demands};}}
#[derive(Default)] pub struct RevisionPollTurn{funded:bool,cancel:bool,copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,work:usize,copied:usize,reserved:usize,released:usize,copy_required:usize,return_copy_bytes:usize,capacity_required:usize,release_required:usize,page_allocation:Option<usize>}
pub struct WorksheetAddressCursor{marker:u8}
impl WorksheetAddressCursor{
fn revision_target(&self,_:&Arc<XlsxSnapshot>)->Result<Option<()>,&'static str>{Ok(Some(()))}
fn retained_revision_pending(&self,_:&Arc<XlsxSnapshot>)->Result<bool,&'static str>{Ok(true)}
async fn into_retained_revision<S:Send+Sync>(self:Box<Self>,source:S,_:impl for<'a> Fn(&'a S)->&'a XlsxSnapshot+Send+Sync,control:&std::sync::Mutex<RevisionPollTurn>,current:impl Fn(&S)->bool+Send+Sync)->(Box<Self>,S,Result<(),&'static str>){
 let mut announced=false;let result=std::future::poll_fn(|_|{let mut t=control.lock().unwrap();if !t.funded{return std::task::Poll::Pending}t.funded=false;
 if !announced{t.work=1;t.page_allocation=Some(0);t.return_copy_bytes=8;announced=true;return std::task::Poll::Pending}
 t.page_allocation=None; if t.copy_bytes<8{t.work=0;t.copy_required=8;return std::task::Poll::Pending}
 t.work=1;t.copied=8;t.return_copy_bytes=0;std::task::Poll::Ready(if t.cancel||!current(&source){Err("stale")}else{Ok(())})
 }).await;(self,source,result)}
}

pub struct XlsxSnapshot{value:u8}
pub struct SnapshotRead<T>{owner:Arc<T>,live:Arc<AtomicBool>,generation:u64,revision:[u8;32],lease:u64}
impl<T> SnapshotRead<T>{fn get(&self)->&T{self.owner.as_ref()} fn lease_identity(&self)->Option<(usize,u16,u64)>{Some((self.lease as usize,1,1))} fn commit_authority_matches(&self,g:u64,r:[u8;32])->bool{self.live.load(Ordering::SeqCst)&&g==self.generation&&r==self.revision}}
pub struct Operation{generation:u64,canonical_base_revision:[u8;32]}
pub struct ArtifactCommandSnapshotRead<'a,T>{original:Option<&'a RefCell<Option<SnapshotRead<T>>>>,operation:&'a Operation,source:Option<OriginalSourceBinding>}
impl<T> ArtifactCommandSnapshotRead<'_,T>{fn take_current(&self,g:u64,r:[u8;32],cx:&mut StepContext<'_>)->Result<Option<SnapshotRead<T>>,OriginalTurnFailure>{if !cx.funded||cx.fuel==0{return Ok(None)};let mut v=self.original.unwrap().borrow_mut();if !v.as_ref().is_some_and(|x|x.commit_authority_matches(g,r)){return Err(OriginalTurnFailure)}cx.fuel-=1;cx.charged+=1;Ok(v.take())}}
#[derive(Default,Clone,Copy)] pub struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}
#[derive(Default,Clone,Copy)] pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}
#[derive(Debug)] pub struct ValueError;pub enum ValueRefusalKind{WorkLimit,AllocationFailed,OwnershipLimit,DepthLimit}impl ValueError{fn invariant(_:&'static str)->Self{Self}fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self}fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
#[derive(Debug)] pub struct OriginalTurnFailure;impl From<ValueError> for OriginalTurnFailure{fn from(_:ValueError)->Self{Self}}
#[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceBinding(u8);impl OriginalSourceBinding{fn borrow(cx:&StepContext<'_>)->Self{Self(cx.identity)}fn matches(&self,cx:&StepContext<'_>)->bool{self.0==cx.identity}}
pub struct Parent;impl Parent{fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),OriginalTurnFailure>{Ok(())}}
static RECORDED:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
#[derive(Clone,Copy)] pub struct Grant{maximum_items:usize,maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_release_bytes:usize,maximum_depth:usize}
pub type RetainedCloneGrant=Grant;
pub fn retained_clone_grant_admits(g:Grant,d:RetirementDemand)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth}
pub struct Effect{work:u128,actual:Option<usize>}impl Effect{fn actual(&mut self)->&mut Option<usize>{&mut self.actual}
fn performed_boundary(&self)->u128{self.work}
fn performed_since(&self,b:u128)->Option<u128>{Some(self.work-b)}
fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(1u64.saturating_sub(self.work as u64))}
fn performed_work(&self)->u128{self.work}fn performed(&mut self,n:u64)->Result<bool,ValueError>{self.work+=n as u128;Ok(true)}fn grant(&self)->Grant{Grant{maximum_items:3,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:8}}}
pub struct StepContext<'a>{identity:u8,items:usize,funded:bool,copy:usize,capacity:usize,release:usize,fuel:u64,charged:usize,retiring:bool,reject:bool,marker:std::marker::PhantomData<&'a()>}
impl StepContext<'_>{
fn original_source_parent(&self)->Result<Parent,OriginalTurnFailure>{Ok(Parent)}
fn is_cancelled(&self)->bool{false}fn should_yield(&self)->bool{!self.funded}fn retirement_should_yield(&self)->bool{!self.funded}fn original_retirement_active(&self)->bool{self.retiring}fn fuel_remaining(&self)->u64{self.fuel}
fn retained_grant(&self)->Grant{Grant{maximum_items:self.items,maximum_copy_bytes:self.copy,maximum_capacity_bytes:self.capacity,maximum_release_bytes:self.release,maximum_depth:8}}
fn original_source_total_grant(&self)->Grant{Grant{maximum_items:3,maximum_copy_bytes:self.copy,maximum_capacity_bytes:self.capacity,maximum_release_bytes:self.release,maximum_depth:8}}
fn retained_work_can_enter(&self,d:RetirementDemand)->bool{self.items>0&&self.copy>=d.copy_bytes&&self.capacity>=d.capacity_bytes&&self.release>=d.release_bytes}
fn admit_work_step(&self,d:RetirementDemand)->Result<bool,ValueError>{Ok(self.funded&&self.items>0&&self.fuel>0&&self.copy>=d.copy_bytes&&self.capacity>=d.capacity_bytes&&self.release>=d.release_bytes)}
fn consume_retained(&mut self,p:RetainedCloneProgress)->Result<(),OriginalTurnFailure>{if self.copy<p.copied_bytes||self.capacity<p.retained_capacity_bytes||self.release<p.released_bytes{return Err(OriginalTurnFailure)}self.charged+=p.copied_bytes;Ok(())}
fn with_original_source_effect<R>(&mut self,_:Grant,f:impl FnOnce(&mut Self,&mut Effect)->R)->Result<Option<(R,u128)>,ValueError>{let mut e=Effect{work:0,actual:None};let r=f(self,&mut e);if let Some(value)=e.actual{RECORDED.store(value+1,Ordering::SeqCst)}Ok(Some((r,e.work)))}
fn consume_fuel(&mut self,n:u64){self.fuel-=n}
}
pub trait ErasedSnapshotRetirement:Send{}struct Closing;impl ErasedSnapshotRetirement for Closing{}
#[derive(Default,Clone,Copy)] pub enum RetainedCloneStep{#[default] Empty,Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
impl RetainedCloneStep{fn progress(self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>p,_=>Default::default()}}}
pub enum RetainedWorkPoll{Complete(RetainedWorkOutcome)}
pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{result:Result<T,E>,work:u128}
pub fn receive_original_retained_work(cx:&mut StepContext<'_>,turn:RetainedWorkOutcome)->Result<RetainedCloneStep,OriginalTurnFailure>{if cx.reject{return Err(OriginalTurnFailure)}cx.consume_fuel(turn.work as u64);let value=turn.result?;match &value{RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p)=>cx.charged+=p.copied_bytes,_=>{}}Ok(value)}
pub enum InteractiveJobCloseStep{Progress,Complete{progress:RetainedCloneProgress}}
pub struct CreateArrayFormula{data:String}
pub struct ArrayCreationPreview{snapshot:Arc<XlsxSnapshot>,creation:Option<CreateArrayFormula>,sealed:bool,scratch:usize,diagnostic:bool,detached:bool}
impl ArrayCreationPreview{
 fn matches_snapshot_ref(&self,s:&XlsxSnapshot)->bool{std::ptr::eq(self.snapshot.as_ref(),s)}
 fn anchor_formula_transferred(&self)->bool{self.detached}
 fn is_retiring(&self)->bool{self.sealed}
 fn next_release_bytes(&self)->usize{self.scratch}
 fn next_release_copy_bytes(&self)->usize{if self.scratch==0{0}else{24}}
 fn retirement_ready(&self)->bool{self.sealed&&self.scratch==0&&!self.diagnostic}
 fn begin_retirement(&mut self){self.sealed=true;}
 fn release_storage(&mut self,n:usize)->usize{if n!=self.scratch{return 0;}self.scratch=0;n}
 fn take_retirement_diagnostic(&mut self)->Option<&'static str>{if self.diagnostic{self.diagnostic=false;Some("error")}else{None}}
 fn into_retirement_parts(self)->Result<(Arc<XlsxSnapshot>,Option<CreateArrayFormula>),Self>{if self.retirement_ready(){Ok((self.snapshot,self.creation))}else{Err(self)}}
}
pub fn artifact_retirement_shared_lease_birth_demands<T>(x:&Option<Arc<T>>)->Result<RetirementDemand,ValueError>{artifact_retirement_owned_birth_demands(x)}
pub fn artifact_retirement_admit_shared_lease<T>(x:&mut Option<Arc<T>>,out:&mut Option<Box<dyn ErasedSnapshotRetirement>>,effect:&mut Effect)->RetainedWorkOutcome{artifact_retirement_admit_owned(x,out,effect)}
pub fn artifact_retirement_owned_birth_demands<T>(_:&Option<T>)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
pub fn artifact_retirement_box_demands(_:&Box<dyn ErasedSnapshotRetirement>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
pub fn artifact_retirement_admit_owned<T>(v:&mut Option<T>,out:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:&mut Effect)->RetainedWorkOutcome{assert!(v.take().is_some());*out=Some(Box::new(Closing));RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:1}}
pub fn artifact_retirement_box_close_step(v:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:usize,_:&mut Effect)->RetainedWorkPoll{drop(v.take());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:1})}
pub fn close_original_source_effect_step(cx:&mut StepContext<'_>,d:RetirementDemand,f:impl FnOnce(&mut Effect)->RetainedWorkPoll)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{if !cx.admit_work_step(d)?{return Ok(InteractiveJobCloseStep::Progress);}let RetainedWorkPoll::Complete(out)=f(&mut Effect{work:0,actual:None});out.result.map_err(|_|OriginalTurnFailure)?;Ok(InteractiveJobCloseStep::Progress)}
'''
main=r'''
fn cx(copy:usize,retiring:bool)->StepContext<'static>{StepContext{identity:1,items:3,funded:true,copy,capacity:usize::MAX,release:usize::MAX,fuel:1,charged:0,retiring,reject:false,marker:std::marker::PhantomData}}
fn cancelled_worker(cut:usize){
 let live=Arc::new(AtomicBool::new(true));let owner=Arc::new(XlsxSnapshot{value:9});
 let original=RefCell::new(Some(SnapshotRead{owner:Arc::clone(&owner),live:Arc::clone(&live),generation:12,revision:[7;32],lease:88}));
 let op=Operation{generation:12,canonical_base_revision:[7;32]};let input=ArtifactCommandSnapshotRead{original:Some(&original),operation:&op,source:Some(OriginalSourceBinding(1))};
 let mut capture=source::WorksheetReadCapture::default();let mut result=None;
 assert!(capture.prepare(&input,12,[7;32],&owner,&mut cx(usize::MAX,false)).unwrap());assert!(capture.take(&input,12,[7;32],&owner,&mut result,&mut cx(usize::MAX,false)).unwrap());
 let held=result.unwrap();let mut authority=None;assert!(source::revision::WorksheetRevisionAuthority::receive(&held,12,[7;32],&owner,&mut authority,&mut cx(usize::MAX,false)).unwrap());
 let cursor=Box::new(WorksheetAddressCursor{marker:3});let cursor_id=std::ptr::from_ref(cursor.as_ref()) as usize;
 let control=Arc::new(std::sync::Mutex::new(RevisionPollTurn::default()));let control_id=Arc::as_ptr(&control) as usize;
 let future=Box::pin(source::revision::run(cursor,held,Arc::clone(&control)));let layout=std::alloc::Layout::for_value(future.as_ref().get_ref());
 let lease=(88,1,1);let mut driver=source::revision::WorksheetRevisionDriver::from_admitted(future,layout,cursor_id,control_id,lease,OriginalSourceBinding(1),control,authority.unwrap()).ok().unwrap();
 let mut output=None;for _ in 0..cut{let d=driver.demand().unwrap();let mut turn=cx(d.copy_bytes,false);turn.items=1;assert_ne!(driver.step(12,[7;32],&owner,&mut output,&mut turn).unwrap(),source::revision::WorksheetRevisionStep::Complete);assert!(output.is_none());}assert!(driver.begin_close(&mut cx(usize::MAX,true)).unwrap());
 for _ in 0..10{let d=driver.demand().unwrap();let mut turn=cx(d.copy_bytes,true);turn.items=1;if driver.step(12,[7;32],&owner,&mut output,&mut turn).unwrap()==source::revision::WorksheetRevisionStep::Complete{break}}
 let mut owners=None;assert!(driver.take_parts(&output,&mut owners,&mut cx(usize::MAX,true)).unwrap());
 let (_,mut held,returned,result)=output.unwrap();if cut<4{assert!(result.is_err())}else{assert!(result.is_ok())}assert_eq!(held.lease(),Some(lease));
 let mut owners=owners.unwrap();let d=owners.future_close_demand();assert!(owners.close_future(&mut cx(d.copy_bytes,true)).unwrap());
 let mut control=None;assert!(owners.take_control(&mut control,&mut cx(usize::MAX,true)).unwrap());assert!(Arc::ptr_eq(control.as_ref().unwrap(),&returned));drop(control);drop(returned);
 let mut close=None;assert!(held.begin_close(&mut close,&mut cx(usize::MAX,true)).unwrap());assert!(held.scratch_issuer(&cx(usize::MAX,true)).is_err());
 let mut close=close.unwrap();close.close_step(&mut cx(usize::MAX,true)).unwrap();close.close_step(&mut cx(usize::MAX,true)).unwrap();assert!(close.is_empty());
}
fn session_law(cut:Option<usize>){
 let live=Arc::new(AtomicBool::new(true));let owner=Arc::new(XlsxSnapshot{value:7});
 let original=RefCell::new(Some(SnapshotRead{owner:Arc::clone(&owner),live:Arc::clone(&live),generation:12,revision:[7;32],lease:71}));
 let op=Operation{generation:12,canonical_base_revision:[7;32]};let input=ArtifactCommandSnapshotRead{original:Some(&original),operation:&op,source:Some(OriginalSourceBinding(1))};
 let mut capture=source::WorksheetReadCapture::default();assert!(capture.prepare(&input,12,[7;32],&owner,&mut cx(usize::MAX,false)).unwrap());
 let mut held=None;assert!(capture.take(&input,12,[7;32],&owner,&mut held,&mut cx(usize::MAX,false)).unwrap());
 let mut cursor=Some(Box::new(WorksheetAddressCursor{marker:0}));let mut outcome=None;
 let mut session=None;
 assert!(source::session::WorksheetRevisionSession::receive(held.as_ref().unwrap(),&mut session,&mut cx(usize::MAX,false)).unwrap());
 let mut closing=false;let mut done=false;
 for turn in 0..200{
  if cut==Some(turn){closing=true;live.store(false,Ordering::SeqCst);}
  if closing{
   let d=session.as_ref().unwrap().close_demand(&cursor,&held).unwrap();
   let mut foreign=cx(d.copy_bytes,true);foreign.identity=2;assert!(session.as_mut().unwrap().close_step(&mut cursor,&mut held,&mut outcome,&mut foreign).is_err());
   let mut denied=cx(d.copy_bytes,true);denied.items=0;
   if d.depth!=0{assert!(!session.as_mut().unwrap().close_step(&mut cursor,&mut held,&mut outcome,&mut denied).unwrap());}
   let mut paid=cx(d.copy_bytes,true);paid.items=1;paid.capacity=d.capacity_bytes;paid.release=d.release_bytes;
   if session.as_mut().unwrap().close_step(&mut cursor,&mut held,&mut outcome,&mut paid).unwrap(){done=true;break;}
  }else{
   let (d,retiring)=session.as_ref().unwrap().demand(&cursor,&held).unwrap();
   let mut denied=cx(d.copy_bytes,retiring);denied.items=0;
   if session.as_ref().unwrap().phase(&cursor,&held)!=source::session::WorksheetRevisionSessionPhase::Complete{assert!(!session.as_mut().unwrap().advance(&mut cursor,&mut held,&mut outcome,12,[7;32],&owner,&mut denied).unwrap());}
   let mut paid=cx(d.copy_bytes,retiring);paid.items=1;paid.capacity=d.capacity_bytes;paid.release=d.release_bytes;
   if session.as_mut().unwrap().advance(&mut cursor,&mut held,&mut outcome,12,[7;32],&owner,&mut paid).unwrap(){done=true;break;}
  }
 }
 assert!(done,"session did not finish, closing={closing}");assert!(cursor.is_some()&&held.is_some());
 if !closing{assert_eq!(outcome,Some(Ok(())));}
 assert!(source::session::WorksheetRevisionSession::retire(&mut session,&cursor,&held,&mut cx(usize::MAX,true)).unwrap());assert!(session.is_none());
 let mut read=held.take().unwrap();let mut close=None;assert!(read.begin_close(&mut close,&mut cx(usize::MAX,true)).unwrap());
 let mut close=close.unwrap();close.close_step(&mut cx(usize::MAX,true)).unwrap();close.close_step(&mut cx(usize::MAX,true)).unwrap();assert!(close.is_empty());
}
fn preview_close_law(){
 let live=Arc::new(AtomicBool::new(true));let owner=Arc::new(XlsxSnapshot{value:7});
 let original=RefCell::new(Some(SnapshotRead{owner:Arc::clone(&owner),live:Arc::clone(&live),generation:12,revision:[7;32],lease:71}));
 let op=Operation{generation:12,canonical_base_revision:[7;32]};let input=ArtifactCommandSnapshotRead{original:Some(&original),operation:&op,source:Some(OriginalSourceBinding(1))};
 let mut capture=source::WorksheetReadCapture::default();assert!(capture.prepare(&input,12,[7;32],&owner,&mut cx(usize::MAX,false)).unwrap());
 let mut held=None;assert!(capture.take(&input,12,[7;32],&owner,&mut held,&mut cx(usize::MAX,false)).unwrap());let mut held=held.unwrap();
 let mut preview=Some(ArrayCreationPreview{snapshot:Arc::clone(&owner),creation:Some(CreateArrayFormula{data:"=1".into()}),sealed:false,scratch:80,diagnostic:true,detached:false});
 let mut retire=None;let mut denied=cx(usize::MAX,true);denied.items=0;
 assert!(!preview_close::ArrayPreviewRetirement::receive(&held,&mut preview,&mut retire,&mut denied).unwrap());assert!(preview.is_some());
 let foreign=Arc::new(XlsxSnapshot{value:7});let mut wrong=Some(ArrayCreationPreview{snapshot:foreign,creation:None,sealed:false,scratch:0,diagnostic:false,detached:false});
 assert!(preview_close::ArrayPreviewRetirement::receive(&held,&mut wrong,&mut retire,&mut cx(usize::MAX,true)).is_err());assert!(wrong.is_some());
 live.store(false,Ordering::SeqCst);
 assert!(preview_close::ArrayPreviewRetirement::receive(&held,&mut preview,&mut retire,&mut cx(usize::MAX,true)).unwrap());
 let mut retire=retire.unwrap();let mut saw_scratch=false;
 for _ in 0..50{
  if retire.is_empty(){break;}
  let d=retire.demand(usize::MAX).unwrap();let mut foreign=cx(d.copy_bytes,true);foreign.identity=2;assert!(retire.close_step(&held,&mut foreign).is_err());
  let mut denied=cx(d.copy_bytes,true);denied.items=0;retire.close_step(&held,&mut denied).unwrap();
  if d.release_bytes>0{let mut short=cx(d.copy_bytes,true);short.release=d.release_bytes-1;retire.close_step(&held,&mut short).unwrap();assert_eq!(retire.demand(usize::MAX).unwrap().release_bytes,d.release_bytes);saw_scratch=true;}
  let mut paid=cx(d.copy_bytes,true);paid.items=1;paid.capacity=d.capacity_bytes;paid.release=d.release_bytes;retire.close_step(&held,&mut paid).unwrap();
 }
 assert!(retire.is_empty()&&saw_scratch);let mut retire=Some(retire);
 assert!(preview_close::ArrayPreviewRetirement::retire(&mut retire,&held,&mut cx(usize::MAX,true)).unwrap());
 let mut close=None;assert!(held.begin_close(&mut close,&mut cx(usize::MAX,true)).unwrap());let mut close=close.unwrap();close.close_step(&mut cx(usize::MAX,true)).unwrap();close.close_step(&mut cx(usize::MAX,true)).unwrap();assert!(close.is_empty());
}
fn main(){
 preview_close_law();
 session_law(None);for cut in 0..25{session_law(Some(cut));}
 for cut in 0..=4{cancelled_worker(cut);}
 let live=Arc::new(AtomicBool::new(true));let owner=Arc::new(XlsxSnapshot{value:7});let original=RefCell::new(Some(SnapshotRead{owner:Arc::clone(&owner),live:Arc::clone(&live),generation:12,revision:[7;32],lease:71}));let op=Operation{generation:12,canonical_base_revision:[7;32]};let input=ArtifactCommandSnapshotRead{original:Some(&original),operation:&op,source:Some(OriginalSourceBinding(1))};
 let mut unsettled=source::WorksheetReadCapture::default();let mut refused=cx(usize::MAX,false);refused.reject=true;
 assert!(unsettled.prepare(&input,12,[7;32],&owner,&mut refused).is_err());let mut denied_output=None;
 assert!(unsettled.take(&input,12,[7;32],&owner,&mut denied_output,&mut cx(usize::MAX,false)).is_err());
 assert!(unsettled.cancel(&mut cx(usize::MAX,true)).unwrap());assert!(original.borrow().is_some());
 let mut abandoned=source::WorksheetReadCapture::default();assert!(abandoned.prepare(&input,12,[7;32],&owner,&mut cx(usize::MAX,false)).unwrap());
 assert!(!abandoned.cancel(&mut cx(0,true)).unwrap());assert!(abandoned.cancel(&mut cx(usize::MAX,true)).unwrap());assert!(original.borrow().is_some());
 let mut capture=source::WorksheetReadCapture::default();let mut result=None;
 assert!(!capture.prepare(&input,12,[7;32],&owner,&mut cx(0,false)).unwrap());assert!(original.borrow().is_some());
 let mut one=cx(usize::MAX,false);one.items=1;assert!(capture.prepare(&input,12,[7;32],&owner,&mut one).unwrap());assert!(original.borrow().is_some());
 let other_original=RefCell::new(None);let other_input=ArtifactCommandSnapshotRead{original:Some(&other_original),operation:&op,source:Some(OriginalSourceBinding(1))};
 assert!(capture.take(&other_input,12,[7;32],&owner,&mut result,&mut cx(usize::MAX,false)).is_err());assert!(original.borrow().is_some());
 let other_owner=Arc::new(XlsxSnapshot{value:7});assert!(capture.take(&input,12,[7;32],&other_owner,&mut result,&mut cx(usize::MAX,false)).is_err());

 let mut foreign=cx(usize::MAX,false);foreign.identity=2;assert!(capture.take(&input,12,[7;32],&owner,&mut result,&mut foreign).is_err());assert!(original.borrow().is_some());
 assert!(capture.take(&input,12,[7;32],&owner,&mut result,&mut cx(usize::MAX,false)).unwrap());let held=result.unwrap();
 let mut auth=None;assert!(source::revision::WorksheetRevisionAuthority::receive(&held,12,[7;32],&owner,&mut auth,&mut cx(usize::MAX,false)).unwrap());
 let mut pending=None;let mut one=cx(usize::MAX,false);one.items=1;assert!(auth.as_ref().unwrap().pending(&WorksheetAddressCursor{marker:0},12,[7;32],&owner,&mut pending,&mut one).unwrap());assert_eq!(pending,Some(true));
 for cut in 0..=5{
  let mut partial=None;let mut one=cx(usize::MAX,false);one.items=1;
  assert!(source::control::ControlBirth::receive(&held,&mut partial,&mut one).unwrap());let mut partial=partial.unwrap();
  for _ in 0..cut{let(d,_)=partial.demand().unwrap();let mut turn=cx(d.copy_bytes,false);turn.items=1;partial.step(&held,&mut turn).unwrap();}
  if cut==5{
   live.store(false,Ordering::SeqCst);let mut one=cx(usize::MAX,false);one.items=1;let mut only=None;assert!(partial.take_output(&held,&mut one,&mut only).is_err());
   let mut one=cx(usize::MAX,true);one.items=1;assert!(partial.take_output_for_close(&held,&mut one,&mut only).unwrap());
   let mut second=None;let mut close=None;let mut one=cx(usize::MAX,true);one.items=1;assert!(source::control::ControlClose::receive(&mut partial,&held,&mut only,&mut second,&mut close,&mut one).unwrap());
   let mut close=close.unwrap();let mut one=cx(usize::MAX,true);one.items=1;assert!(close.step(&mut one).unwrap());live.store(true,Ordering::SeqCst);
  }else{
   for _ in 0..10{let mut one=cx(usize::MAX,true);one.items=1;if partial.close_step(&mut one).unwrap(){break}}
  }
 }
 let mut control_birth=None;let mut one=cx(usize::MAX,false);one.items=1;
 assert!(source::control::ControlBirth::receive(&held,&mut control_birth,&mut one).unwrap());let mut control_birth=control_birth.unwrap();
 for _ in 0..10{let(d,_)=control_birth.demand().unwrap();let mut turn=cx(d.copy_bytes,false);turn.items=1;if control_birth.step(&held,&mut turn).unwrap(){break}}
 let mut control=None;assert!(control_birth.take_output(&held,&mut cx(usize::MAX,false),&mut control).unwrap());let control=control.unwrap();
 let mut turn_slot=None;assert!(source::control::clone_control(&control_birth,&held,&control,&mut turn_slot,&mut cx(usize::MAX,false)).unwrap());
 let mut cursor=Some(Box::new(WorksheetAddressCursor{marker:0}));let mut source_slot=Some(held);
 let mut cancelled=source::future_birth::WorksheetFutureBirth::default();
 let d=source::future_birth::WorksheetFutureBirth::allocation_demand(&cursor,&source_slot,&turn_slot).unwrap();
 fn legacy_layout<F:std::future::Future<Output=source::revision::WorksheetRevisionOutput>+Send+'static>(_:&impl FnOnce()->F)->std::alloc::Layout{std::alloc::Layout::new::<F>()}
 let factory=||source::revision::run(cursor.take().unwrap(),source_slot.take().unwrap(),turn_slot.take().unwrap());
 let old_layout=legacy_layout(&factory);assert_eq!(d.capacity_bytes,old_layout.size());drop(factory);
 let mut short=cx(d.copy_bytes,false);short.capacity=d.capacity_bytes-1;
 assert!(!cancelled.allocate(&mut cursor,&mut source_slot,&mut turn_slot,12,[7;32],&owner,&mut short).unwrap());
 assert!(cancelled.allocate(&mut cursor,&mut source_slot,&mut turn_slot,12,[7;32],&owner,&mut cx(d.copy_bytes,false)).unwrap());
 let mut short=cx(usize::MAX,true);short.release=d.capacity_bytes-1;assert!(!cancelled.cancel(&mut short).unwrap());
 assert!(cancelled.cancel(&mut cx(usize::MAX,true)).unwrap());assert!(cursor.is_some()&&source_slot.is_some()&&turn_slot.is_some());
 let mut birth=source::future_birth::WorksheetFutureBirth::default();
 let mut one=cx(d.copy_bytes,false);one.items=1;assert!(birth.allocate(&mut cursor,&mut source_slot,&mut turn_slot,12,[7;32],&owner,&mut one).unwrap());
 let publication=birth.publication_demand().unwrap(); eprintln!("future allocation {} publication copy {}",d.capacity_bytes,publication.copy_bytes);
 let saved=turn_slot.replace(Arc::new(std::sync::Mutex::new(RevisionPollTurn::default()))).unwrap();
 assert!(birth.publish(&mut cursor,&mut source_slot,&mut turn_slot,12,[7;32],&owner,&mut cx(publication.copy_bytes,false)).is_err());drop(turn_slot.replace(saved));
 let saved=cursor.replace(Box::new(WorksheetAddressCursor{marker:1})).unwrap();
 assert!(birth.publish(&mut cursor,&mut source_slot,&mut turn_slot,12,[7;32],&owner,&mut cx(publication.copy_bytes,false)).is_err());drop(cursor.replace(saved));

 assert!(!birth.publish(&mut cursor,&mut source_slot,&mut turn_slot,12,[7;32],&owner,&mut cx(publication.copy_bytes-1,false)).unwrap());
 assert!(cursor.is_some()&&source_slot.is_some()&&turn_slot.is_some());
 let mut one=cx(publication.copy_bytes,false);one.items=1;assert!(birth.publish(&mut cursor,&mut source_slot,&mut turn_slot,12,[7;32],&owner,&mut one).unwrap());
 let mut made=None;assert!(birth.take_output(&mut made,&mut cx(usize::MAX,false)).unwrap());
 assert_eq!(source::test_candidate_layout(made.as_ref().unwrap()),old_layout);
 let mut control=Some(control);let mut driver=None;
 let mut wrong=Some(Arc::new(std::sync::Mutex::new(RevisionPollTurn::default())));
 assert!(source::revision::WorksheetRevisionDriver::receive(&mut made,&mut wrong,&mut auth,&mut driver,&mut cx(usize::MAX,false)).is_err());assert!(made.is_some()&&auth.is_some());drop(wrong);
 let mut denied=cx(0,false);denied.items=1;assert!(!source::revision::WorksheetRevisionDriver::receive(&mut made,&mut control,&mut auth,&mut driver,&mut denied).unwrap());assert!(made.is_some()&&control.is_some()&&auth.is_some());
 let mut one=cx(usize::MAX,false);one.items=1;assert!(source::revision::WorksheetRevisionDriver::receive(&mut made,&mut control,&mut auth,&mut driver,&mut one).unwrap());assert!(made.is_none()&&control.is_none()&&auth.is_none());
 let mut driver=driver.unwrap();let mut output=None;
 RECORDED.store(0,Ordering::SeqCst);
 let d=driver.demand().unwrap();let mut first=cx(d.copy_bytes,false);first.items=1;
 assert_eq!(driver.step(12,[7;32],&owner,&mut output,&mut first).unwrap(),source::revision::WorksheetRevisionStep::Progress);
 assert_eq!(RECORDED.load(Ordering::SeqCst),0);
 let d=driver.demand().unwrap();let mut short=cx(d.copy_bytes,false);short.items=0;
 assert_eq!(driver.step(12,[7;32],&owner,&mut output,&mut short).unwrap(),source::revision::WorksheetRevisionStep::Waiting);assert!(output.is_none());
 let mut one=cx(d.copy_bytes,false);one.items=1;assert_eq!(driver.step(12,[7;32],&owner,&mut output,&mut one).unwrap(),source::revision::WorksheetRevisionStep::Progress);
 assert_eq!(RECORDED.load(Ordering::SeqCst),1);
 for _ in 0..10{let d=driver.demand().unwrap();let mut turn=cx(d.copy_bytes,false);turn.items=1;match driver.step(12,[7;32],&owner,&mut output,&mut turn).unwrap(){source::revision::WorksheetRevisionStep::Complete=>break,_=>{}}}
 let mut owners=None;assert!(!driver.take_parts(&output,&mut owners,&mut cx(0,true)).unwrap());
 assert!(driver.take_parts(&output,&mut owners,&mut cx(usize::MAX,true)).unwrap());
 let mut owners=owners.unwrap();let (_,mut held,returned,result)=output.unwrap();assert!(result.is_ok());
 let demand=owners.future_close_demand();let mut short=cx(demand.copy_bytes,true);short.release=demand.release_bytes-1;assert!(!owners.close_future(&mut short).unwrap());
 assert!(owners.close_future(&mut cx(demand.copy_bytes,true)).unwrap());
 let mut alias=None;assert!(owners.take_control(&mut alias,&mut cx(usize::MAX,true)).unwrap());assert!(owners.is_empty());assert!(Arc::ptr_eq(alias.as_ref().unwrap(),&returned));
 let mut returned=Some(returned);let mut control_close=None;
 let foreign=Arc::clone(alias.as_ref().unwrap());
 assert!(source::control::ControlClose::receive(&mut control_birth,&held,&mut alias,&mut returned,&mut control_close,&mut cx(usize::MAX,true)).is_err());assert!(alias.is_some()&&returned.is_some());drop(foreign);
 let mut wrong=cx(usize::MAX,true);wrong.identity=2;assert!(source::control::ControlClose::receive(&mut control_birth,&held,&mut alias,&mut returned,&mut control_close,&mut wrong).is_err());
 assert!(source::control::ControlClose::receive(&mut control_birth,&held,&mut alias,&mut returned,&mut control_close,&mut cx(usize::MAX,true)).unwrap());
 let mut control_close=control_close.unwrap();assert!(!control_close.step(&mut cx(usize::MAX,true)).unwrap());
 let demand=control_close.demand();let mut short=cx(usize::MAX,true);short.release=demand.release_bytes-1;assert!(!control_close.step(&mut short).unwrap());
 assert!(control_close.step(&mut cx(usize::MAX,true)).unwrap());
 assert!(original.borrow().is_none());assert!(held.matches(12,[7;32],&owner));assert!(!held.matches(13,[7;32],&owner));assert_eq!(held.lease(),Some((71,1,1)));assert!(std::ptr::eq(held.snapshot(),owner.as_ref()));
 let (issued,generation,revision)=held.scratch_issuer(&cx(usize::MAX,false)).unwrap();
 assert!(std::ptr::eq(issued.get(),owner.as_ref()));assert_eq!((generation,revision),(12,[7;32]));
 let mut foreign_turn=cx(usize::MAX,false);foreign_turn.identity=2;assert!(held.scratch_issuer(&foreign_turn).is_err());
 live.store(false,Ordering::SeqCst);assert!(!held.current());
 assert!(held.scratch_issuer(&cx(usize::MAX,false)).is_err());assert!(held.scratch_issuer(&cx(usize::MAX,true)).is_ok());
 let mut wrong=cx(usize::MAX,true);wrong.identity=2;assert!(!held.matches_turn(&wrong));let mut close=None;assert!(held.begin_close(&mut close,&mut wrong).is_err());assert!(close.is_none());assert!(!held.begin_close(&mut close,&mut cx(0,true)).unwrap());assert!(held.lease().is_some());assert!(held.begin_close(&mut close,&mut cx(usize::MAX,true)).unwrap());
 let mut close=close.unwrap();close.close_step(&mut cx(usize::MAX,true)).unwrap();assert!(!close.is_empty());close.close_step(&mut cx(usize::MAX,true)).unwrap();assert!(close.is_empty());
 println!("live source module: grant, issuer, identity, stale and retirement matched");
}
'''
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 source=Path(d)/"source.rs";exe=Path(d)/"source"
 shared=Path("🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️allocation-return/🔗️shared/🦀️.rs").read_text().replace("crate::RetainedAllocationEffect<'_>","crate::Effect")
 shared_file=Path(d)/"shared.rs";shared_file.write_text(shared)
 root=Path(d)/"retained-source.rs"
 module=live.read_text()
 for omitted in ("effect.rs","worksheet-cursor.rs","preview-close.rs"):
  module=module.replace('#[path = "'+omitted+'"]\npub mod '+omitted.removesuffix(".rs").replace("-","_")+';\n',"")
 for name in ("revision.rs","future-birth.rs","control.rs","session.rs"):
  module=module.replace('#[path = "'+name+'"]','#[path = "'+str(live.parent/name)+'"]')
 if "pub mod session;" not in module: module+='\n#[path = "'+str(live.parent/"session.rs")+'"] pub mod session;\n'
 module+='\npub fn test_candidate_layout(c:&future_birth::WorksheetFutureCandidate)->std::alloc::Layout{c.layout}\n'
 root.write_text(module)
 source.write_text(header+'\n#[path = "'+str(shared_file)+'"] mod shared;\n'+'\n#[path = "'+str(root)+'"] pub mod source;\npub use source as retained_source;\npub use source::OriginalWorksheetRead;\n#[path = "'+str(live.parent/'preview-close.rs')+'"] mod preview_close;\n'+main)
 env=dict(os.environ);env["RUSTC_BOOTSTRAP"]="1"
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(source),"-o",str(exe)],check=True,timeout=30,env=env)
 subprocess.run([str(exe)],check=True,timeout=10)
