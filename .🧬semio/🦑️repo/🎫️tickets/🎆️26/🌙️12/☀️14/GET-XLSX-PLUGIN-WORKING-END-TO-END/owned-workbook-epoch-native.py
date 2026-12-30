from pathlib import Path
import subprocess

base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base')
source=(base/'✏️editor/🧵️retained-source/workbook-epoch-owned.rs').read_text().replace('//!','//',1)
pre=r'''
extern crate self as semio_framework_value;
extern crate self as semio_plugin;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_workbook_selection;
#[derive(Clone,Copy,Debug)] pub struct ValueError;
impl ValueError { pub fn invariant(_: &str)->Self{Self} pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self} pub fn literal(_:ValueRefusalKind,_:&str)->Self{Self} }
pub enum ValueRefusalKind { AllocationFailed }
#[derive(Default,Clone,Copy)] pub struct RetirementDemand { pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize }
#[derive(Default,Clone,Copy)] pub struct RetainedCloneProgress { pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize }
pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
pub struct RetainedWorkOutcome { pub result:Result<RetainedCloneStep,ValueError>,pub work:() }
pub mod retained_command { pub mod __job { pub use crate::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext}; } }
#[derive(Debug)] pub struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure {fn from(_:ValueError)->Self{Self}}
pub fn receive_original_retained_work(_: &mut StepContext<'_>,o:RetainedWorkOutcome)->Result<(),OriginalTurnFailure>{o.result?;Ok(())}
#[derive(Clone,Copy)] pub struct OriginalSourceBinding(u8);
impl OriginalSourceBinding {pub fn borrow(cx:&StepContext<'_>)->Self{Self(cx.id)} pub fn matches(self,cx:&StepContext<'_>)->bool{self.0==cx.id}}
pub struct Parent; impl Parent {pub fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())}}
#[derive(Clone,Copy)] pub struct Grant {pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize}
pub struct Effect {actual:Option<usize>,grant:Grant}
impl Effect {pub fn performed(&mut self,_:u64)->Result<bool,ValueError>{Ok(true)} pub fn actual(&mut self)->&mut Option<usize>{&mut self.actual} pub fn grant(&self)->Grant{self.grant}}
pub struct StepContext<'a>{id:u8,paused:bool,retire:bool,grant:Grant,_l:std::marker::PhantomData<&'a()>}
impl StepContext<'_> {
 pub fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)} pub fn is_cancelled(&self)->bool{self.paused} pub fn should_yield(&self)->bool{false} pub fn fuel_remaining(&self)->u64{64}
 pub fn admit_supply(&mut self,_:RetirementDemand)->Result<(),ValueError>{Ok(())} pub fn admit_work_step(&mut self,d:RetirementDemand)->Result<bool,ValueError>{Ok(d.copy_bytes<=self.grant.maximum_copy_bytes&&d.capacity_bytes<=self.grant.maximum_capacity_bytes)}
 pub fn retained_grant(&self)->Grant{self.grant} pub fn original_retirement_active(&self)->bool{self.retire} pub fn retirement_should_yield(&self)->bool{false}
 pub fn with_original_source_effect<F>(&mut self,g:Grant,f:F)->Result<Option<(Result<RetainedCloneStep,ValueError>,())>,OriginalTurnFailure> where F:FnOnce(&mut Self,&mut Effect)->Result<RetainedCloneStep,ValueError>{let r=f(self,&mut Effect{actual:None,grant:g});Ok(Some((r,())))}
}
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
 pub mod snapshot { #[derive(Default)] pub struct XlsxSnapshot {pub root:super::vocabulary::iso_date::XlsxIsoEpoch} }
 pub mod vocabulary {pub mod iso_date {#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum XlsxIsoEpoch {#[default] Calendar1900,Calendar1904}}}
}}}}}
use standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use standards::v_ecma_376::subsets::base::schema::vocabulary::iso_date::XlsxIsoEpoch;
pub struct OriginalWorksheetRead {pub lease:(usize,u16,u64),pub owner:std::sync::Arc<XlsxSnapshot>}
impl OriginalWorksheetRead {pub fn matches_turn(&self,_:&StepContext<'_>)->bool{true} pub fn matches(&self,_:u64,_:[u8;32],o:&std::sync::Arc<XlsxSnapshot>)->bool{std::sync::Arc::ptr_eq(&self.owner,o)} pub fn scratch_issuer(&self,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())} pub fn lease(&self)->Option<(usize,u16,u64)>{Some(self.lease)} pub fn snapshot(&self)->&XlsxSnapshot{&self.owner}}
pub mod workbook_discovery {
 use crate::XlsxSnapshot;
 #[derive(Default)] pub struct WorkbookDiscoveryCursor{phase:u8}
 pub enum WorkbookDiscoveryStep{Progress,NeedPathBytes(usize),Entry,Complete}
 impl WorkbookDiscoveryCursor {pub fn workbook_root<'a>(&self,s:&'a XlsxSnapshot)->Result<Option<&'a XlsxSnapshot>,&'static str>{Ok((self.phase>=2).then_some(s))} pub fn status(&self,_:&XlsxSnapshot,p:&[u8])->Result<WorkbookDiscoveryStep,&'static str>{Ok(if self.phase==1&&p.len()<5{WorkbookDiscoveryStep::NeedPathBytes(5)}else{WorkbookDiscoveryStep::Progress})} pub fn advance(&mut self,_:&XlsxSnapshot,_:&mut[u8])->Result<(),&'static str>{self.phase+=1;Ok(())}}
}
pub mod workbook_epoch {use crate::{XlsxSnapshot,XlsxIsoEpoch};#[derive(Default)] pub struct WorkbookEpochCursor;pub enum WorkbookEpochStep{Ready(XlsxIsoEpoch)}impl WorkbookEpochCursor{pub fn advance(&mut self,s:&XlsxSnapshot,_:usize)->Result<(usize,WorkbookEpochStep),&'static str>{Ok((1,WorkbookEpochStep::Ready(s.root)))}}}
'''
test=r'''
#[test] fn paid_move_wait_refusal_and_close(){
 let owner=std::sync::Arc::new(XlsxSnapshot{root:XlsxIsoEpoch::Calendar1904});let read=OriginalWorksheetRead{lease:(1,2,3),owner:owner.clone()};
 let mut cx=StepContext{id:1,paused:false,retire:false,grant:Grant{maximum_copy_bytes:0,maximum_capacity_bytes:4096},_l:std::marker::PhantomData};
 let mut value=None;assert!(!OwnedWorkbookEpoch::receive(&read,1,[0;32],&owner,&mut value,&mut cx).unwrap());cx.grant.maximum_copy_bytes=4096;
 assert!(OwnedWorkbookEpoch::receive(&read,1,[0;32],&owner,&mut value,&mut cx).unwrap());let mut moved=value.take();
 cx.paused=true;assert_eq!(moved.as_mut().unwrap().advance(&read,&owner,&mut cx).unwrap(),OwnedWorkbookEpochStep::Waiting);cx.paused=false;
 let bad=OriginalWorksheetRead{lease:(1,2,4),owner:owner.clone()};assert!(moved.as_ref().unwrap().epoch(&bad,&owner,&cx).is_err());
 for _ in 0..100 {if moved.as_mut().unwrap().advance(&read,&owner,&mut cx).unwrap()==OwnedWorkbookEpochStep::Ready{break}}
 assert_eq!(moved.as_ref().unwrap().epoch(&read,&owner,&cx).unwrap(),Some(XlsxIsoEpoch::Calendar1904));cx.retire=true;assert!(OwnedWorkbookEpoch::close(&mut moved,&read,&mut cx).unwrap());assert!(moved.is_none());
}
#[test] fn partial_path_cancellation_releases_owner(){
 let owner=std::sync::Arc::new(XlsxSnapshot::default());let read=OriginalWorksheetRead{lease:(1,2,3),owner:owner.clone()};
 let mut cx=StepContext{id:1,paused:false,retire:false,grant:Grant{maximum_copy_bytes:4096,maximum_capacity_bytes:4096},_l:std::marker::PhantomData};
 let mut value=None;assert!(OwnedWorkbookEpoch::receive(&read,1,[0;32],&owner,&mut value,&mut cx).unwrap());
 assert_eq!(value.as_mut().unwrap().advance(&read,&owner,&mut cx).unwrap(),OwnedWorkbookEpochStep::Progress);
 assert_eq!(value.as_mut().unwrap().advance(&read,&owner,&mut cx).unwrap(),OwnedWorkbookEpochStep::Progress);
 cx.paused=true;assert_eq!(value.as_mut().unwrap().advance(&read,&owner,&mut cx).unwrap(),OwnedWorkbookEpochStep::Waiting);cx.retire=true;
 assert!(OwnedWorkbookEpoch::close(&mut value,&read,&mut cx).unwrap());assert!(value.is_none());
}
'''
out=Path(__file__).parent/'🗑️generated/owned-workbook-epoch-native'
r=subprocess.run(['rustc','--crate-name','owned_epoch','--edition','2021','--test','-','-o',str(out)],input=pre+'\nmod actual {\n'+source+'\n}\nuse actual::*;\n'+test,text=True,capture_output=True)
if r.returncode: print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
