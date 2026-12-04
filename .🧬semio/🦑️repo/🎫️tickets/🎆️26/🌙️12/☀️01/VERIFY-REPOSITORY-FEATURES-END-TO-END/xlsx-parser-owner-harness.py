"""🧪 Exercise paid preview birth against the extracted live preview and authority."""
from pathlib import Path
import shutil, subprocess, tempfile
ticket=Path(__file__).parent
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
commands=next(root.rglob("🎮️commands/array-preview.rs")).resolve()
address=next(p.read_text() for p in root.rglob("🧭️cell-address/🦀️.rs") if "pub struct XlsxWorksheetAuthority" in p.read_text())
authority=address[address.index("pub struct XlsxWorksheetAuthority"):address.index("/// 📦️ Owns all traversal state")]
vacancy=next(p.read_text() for p in root.rglob("*.rs") if "pub fn validate_array_creation_bounds" in p.read_text())
bounds=vacancy[vacancy.index("pub fn validate_array_creation_bounds"):vacancy.index("/// 🛡️ Checks merge")]
preview=next(root.rglob("🧭️canonical-edit/🦀️.rs")).read_text()
transfer=preview[preview.index("    pub fn take_from_worksheet"):preview.index("    /// ⏭️ Advances formula content")]
support=r'''
#![allow(dead_code,private_interfaces)]
extern crate self as semio_framework_value;
extern crate self as semio_plugin;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_mutations;
use std::sync::Arc;
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
 pub mod calculation {pub use crate::calc_support::{NumericScalar,NumericScalarFailure,numeric_scalar_binary,numeric_scalar_unary};} pub mod snapshot {pub use crate::XlsxSnapshot;} pub mod vocabulary {pub mod rectangle_overlap {pub struct ArrayOverlapSweep;impl ArrayOverlapSweep {pub fn transition_copy_bound()->usize{0}} #[derive(Clone,Copy)] pub struct OverlapStorage;pub mod growth {use crate::*;pub struct OverlapGrowth;impl OverlapGrowth{pub fn is_complete(&self)->bool{true}pub fn terminal_is_empty(&self)->bool{true}pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(Default::default())}pub fn close_step(&mut self,_:&mut Effect)->RetainedWorkOutcome{RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}}}}}
 pub mod mutations {pub mod cell_address {pub use crate::cell_address::XlsxWorksheetAuthority; pub mod array_groups {pub use crate::ArrayGroupStatus;}} pub mod recalculation {pub use crate::{ArrayCreationPreview,ArrayAnchorPlacement};}}
}}}}}
pub mod retained_command {pub mod __job {pub use crate::{OriginalSourceBinding,OriginalTurnFailure,StepContext,receive_original_retained_work};}}
pub mod lookup {pub mod scratch {use crate::*;pub fn run_work(cx:&mut StepContext<'_>,_:RetirementDemand,f:impl FnOnce(&mut Effect)->RetainedWorkOutcome)->Result<(),OriginalTurnFailure>{let mut e=Effect{actual:None,_p:std::marker::PhantomData};receive_original_retained_work(cx,f(&mut e))}}}
pub mod array_input { use super::*; pub fn paid_input_step(cx:&mut StepContext<'_>,d:RetirementDemand,_:u64,f:impl FnOnce())->Result<bool,OriginalTurnFailure>{if !cx.retained_work_can_enter(d){return Ok(false)} f();if cx.deny{Err(OriginalTurnFailure)}else{Ok(true)}} }
#[derive(Clone,Copy)] pub struct OriginalSourceBinding(u8);impl OriginalSourceBinding{fn borrow(c:&StepContext<'_>)->Self{Self(c.binding)}fn matches(&self,c:&StepContext<'_>)->bool{self.0==c.binding}}
pub mod retained_source {pub use crate::OriginalWorksheetRead;}
pub struct XlsxSnapshot {n:u8}
pub struct XlsxWorksheetAddress {n:u8}
pub struct ArrayCreation {worksheet:XlsxWorksheetAddress,first_row:u32,first_col:u32,last_row:u32,last_col:u32,formula:String}
struct ArrayCreationVacancyCursor((u32,u32,u32,u32)); impl ArrayCreationVacancyCursor {fn new(b:(u32,u32,u32,u32))->Self{Self(b)} fn is_retiring(&self)->bool{false} fn is_complete(&self)->bool{true}}
#[derive(Default)] struct FormulaContentCursor;
#[derive(Clone,Copy,Debug)] pub enum ArrayGroupStatus {Progress,Complete}
pub type ArrayAnchorPlacement<'a>=&'a ();
pub struct ArrayCreationPreview {snapshot:Arc<XlsxSnapshot>,creation:Option<ArrayCreation>,part_index:usize,vacancy:ArrayCreationVacancyCursor,content:Option<FormulaContentCursor>,refused:bool,anchor_formula:Option<(usize,usize,usize)>}
type Rectangle=(u32,u32,u32,u32); const XLSX_MAX_COLUMN:u32=16383;const XLSX_MAX_ROW:u32=1048576;
pub struct OriginalWorksheetRead {owner:Arc<XlsxSnapshot>,live:bool,binding:u8}
impl OriginalWorksheetRead {fn lease(&self)->Option<(usize,u16,u64)>{Some((9,1,1))} fn has_read(&self)->bool{true} fn snapshot(&self)->&XlsxSnapshot{self.owner.as_ref()} fn matches_turn(&self,cx:&StepContext<'_>)->bool{self.binding==cx.binding} fn matches(&self,g:u64,r:[u8;32],o:&Arc<XlsxSnapshot>)->bool{self.live&&g==3&&r==[4;32]&&Arc::ptr_eq(&self.owner,o)}}
#[derive(Default,Clone,Copy)] pub struct RetirementDemand {copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}
#[derive(Default,Clone,Copy)] pub struct RetainedCloneProgress {copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}
pub enum RetainedCloneStep {Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
pub struct RetainedWorkOutcome {result:Result<RetainedCloneStep,ValueError>,work:u64}
#[derive(Debug)] pub struct ValueError;pub enum ValueRefusalKind{AllocationFailed}impl ValueError{fn invariant(_:&'static str)->Self{Self} fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self} fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self} fn retained_progress(&self)->RetainedCloneProgress{Default::default()}}
#[derive(Debug)] pub struct OriginalTurnFailure;impl From<ValueError> for OriginalTurnFailure {fn from(_:ValueError)->Self{Self}}
pub struct Parent;impl Parent{fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),OriginalTurnFailure>{Ok(())}}
pub struct StepContext<'a>{binding:u8,copy:usize,capacity:usize,release:usize,items:usize,fuel:u64,deny:bool,_p:std::marker::PhantomData<&'a()>}
static LAST_MARKER:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
pub struct RetainedAllocationEffect<'a>{actual:Option<usize>,_p:std::marker::PhantomData<&'a ()>} type Effect=RetainedAllocationEffect<'static>;impl RetainedAllocationEffect<'_>{fn actual(&mut self)->&mut Option<usize>{&mut self.actual} fn performed_work(&self)->u64{1}fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(1)} fn performed(&mut self,_:u64)->Result<bool,ValueError>{Ok(true)}}
impl StepContext<'_>{fn original_source_parent(&self)->Result<Parent,OriginalTurnFailure>{Ok(Parent)} fn original_retirement_active(&self)->bool{true} fn retirement_should_yield(&self)->bool{false} fn admit_work_step(&self,d:RetirementDemand)->Result<bool,ValueError>{Ok(self.retained_work_can_enter(d))} fn is_cancelled(&self)->bool{false} fn should_yield(&self)->bool{false} fn fuel_remaining(&self)->u64{self.fuel} fn retained_work_can_enter(&self,d:RetirementDemand)->bool{self.items>0&&self.copy>=d.copy_bytes&&self.capacity>=d.capacity_bytes&&self.release>=d.release_bytes} fn retained_grant(&self){} fn with_original_source_effect<R>(&mut self,_:(),f:impl FnOnce(&mut Self,&mut Effect)->R)->Result<Option<(R,u64)>,ValueError>{let mut e=Effect{actual:None,_p:std::marker::PhantomData};let r=f(self,&mut e);if let Some(actual)=e.actual{LAST_MARKER.store(actual+1,std::sync::atomic::Ordering::SeqCst);}Ok(Some((r,1)))}}
pub fn receive_original_retained_work(cx:&mut StepContext<'_>,o:RetainedWorkOutcome)->Result<(),OriginalTurnFailure>{if cx.deny{return Err(OriginalTurnFailure)}o.result?;Ok(())}
fn cx(copy:usize)->StepContext<'static>{StepContext{binding:1,copy,capacity:usize::MAX,release:usize::MAX,items:1,fuel:1,deny:false,_p:std::marker::PhantomData}}
'''
fixture=r'''
mod cell_address {use super::*;
 AUTHORITY
 pub fn fixture(owner:&Arc<XlsxSnapshot>)->XlsxWorksheetAuthority{XlsxWorksheetAuthority{snapshot:Arc::downgrade(owner),address:XlsxWorksheetAddress{n:9},part_index:9}}
}
BOUNDS
impl ArrayCreationPreview {TRANSFER fn anchor_placement(&self)->Result<ArrayAnchorPlacement<'_>,&'static str>{Ok(&())} fn select_overlap_growth(&self,_:standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::OverlapStorage)->Result<standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::growth::OverlapGrowth,ValueError>{Ok(standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::growth::OverlapGrowth)} fn overlap_growth_demand(&self,_:&standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::growth::OverlapGrowth)->Result<RetirementDemand,ValueError>{Ok(Default::default())} fn advance_overlap_growth(&mut self,_:&mut standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::growth::OverlapGrowth,_:&mut Effect)->RetainedWorkOutcome{RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}} fn next_release_copy_bytes(&self)->usize{0} fn vacancy_complete(&self)->bool{true} fn release_storage(&mut self,_:usize)->usize{0} fn is_retiring(&self)->bool{false} fn retirement_ready(&self)->bool{true} fn begin_retirement(&mut self){} fn take_retirement_diagnostic(&mut self)->Option<&'static str>{None} fn next_release_bytes(&self)->usize{0} fn advance(&mut self,_:usize)->Result<(usize,ArrayGroupStatus),&'static str>{Ok((1,ArrayGroupStatus::Progress))}}
#[path="CHILD"] mod paid;
fn parser_owner_law(cut:Option<usize>,reject_receipt:bool){
 use paid::parser::{NumericInstruction as I,NumericValue as V};use paid::parser_owner::{NumericParserOwner,NumericCompileStatus};use paid::parser_storage::NumericParserStorage;
 let owner=Arc::new(XlsxSnapshot{n:1});let mut read=OriginalWorksheetRead{owner:Arc::clone(&owner),live:true,binding:1};
 let mut worksheet=Some(cell_address::fixture(&owner));let mut formula=Some(String::from("1+2*3"));let mut preview=None;
 assert!(paid::receive_array_preview(&read,3,[4;32],&owner,&mut worksheet,(2,1,3,1),&mut formula,&mut preview,&mut cx(usize::MAX)).unwrap());
 let mut numeric=None;assert!(paid::NumericPreview::receive(&read,3,[4;32],&owner,&mut preview,&mut numeric,&mut cx(usize::MAX)).unwrap());
 let mut storage=None;let mut denied=cx(usize::MAX);denied.items=0;
 assert!(!NumericParserStorage::receive(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut storage,&mut denied).unwrap());assert!(storage.is_none());
 assert!(NumericParserStorage::receive(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut storage,&mut cx(usize::MAX)).unwrap());
 for _ in 0..2{let d=storage.as_ref().unwrap().demand().unwrap();let mut denied=cx(d.copy_bytes);denied.items=0;assert!(!storage.as_mut().unwrap().allocate_step(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut denied).unwrap());let mut short=cx(d.copy_bytes);short.capacity=d.capacity_bytes-1;assert!(!storage.as_mut().unwrap().allocate_step(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut short).unwrap());let mut exact=cx(d.copy_bytes);exact.capacity=d.capacity_bytes;storage.as_mut().unwrap().allocate_step(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut exact).unwrap();assert_eq!(LAST_MARKER.load(std::sync::atomic::Ordering::SeqCst),d.capacity_bytes+1);}
 let mut parser=None;assert!(storage.as_mut().unwrap().publish(&read,3,[4;32],&owner,&mut numeric,&mut parser,&mut cx(usize::MAX)).unwrap());
 assert!(NumericParserStorage::retire(&mut storage,&read,&mut cx(usize::MAX)).unwrap());
 for turn in 0..200{
  if cut==Some(turn){break;}
  let parser=parser.as_mut().unwrap();if parser.status()!=NumericCompileStatus::Progress{break;}
  let d=parser.demand();let mut denied=cx(d.copy_bytes);denied.items=0;assert!(!parser.advance(&read,3,[4;32],&owner,&mut denied).unwrap());
  assert!(parser.advance(&read,3,[4;32],&owner,&mut cx(d.copy_bytes)).unwrap());
 }
 let mut ingress=None;
 if cut.is_none(){
  use paid::program_ingress::NumericProgramIngress;
  assert_eq!(parser.as_ref().unwrap().status(),NumericCompileStatus::Ready);
  assert!(NumericProgramIngress::receive(&read,3,[4;32],&owner,&mut ingress,&mut cx(usize::MAX)).unwrap());
  assert!(ingress.as_mut().unwrap().capture(parser.as_mut().unwrap(),&read,3,[4;32],&owner,&mut cx(usize::MAX)).unwrap());
  let mut seen=Vec::new();while !ingress.as_ref().unwrap().complete(){let mut output=None;let mut denied=cx(usize::MAX);denied.items=0;assert!(!ingress.as_mut().unwrap().next(&read,3,[4;32],&owner,&mut output,&mut denied).unwrap());assert!(output.is_none());
   if reject_receipt&&seen.len()==2{let mut rejected=cx(usize::MAX);rejected.deny=true;assert!(ingress.as_mut().unwrap().next(&read,3,[4;32],&owner,&mut output,&mut rejected).is_err());assert!(output.is_some());let mut other=None;assert!(ingress.as_mut().unwrap().next(&read,3,[4;32],&owner,&mut other,&mut cx(usize::MAX)).is_err());break;}
   assert!(ingress.as_mut().unwrap().next(&read,3,[4;32],&owner,&mut output,&mut cx(usize::MAX)).unwrap());seen.push(output.unwrap());}
  if !reject_receipt{assert_eq!(seen,vec![I::Push(V::Number(1.0)),I::Push(V::Number(2.0)),I::Push(V::Number(3.0)),I::Binary('*'),I::Binary('+')]);}
 }
 read.live=false;
 if ingress.is_some(){use paid::program_ingress::NumericProgramIngress;for _ in 0..20{let d=ingress.as_ref().unwrap().close_demand().unwrap();let mut denied=cx(d.copy_bytes);denied.items=0;assert!(!ingress.as_mut().unwrap().close_step(&read,&mut denied).unwrap());let mut paid=cx(d.copy_bytes);paid.release=d.release_bytes;if ingress.as_mut().unwrap().close_step(&read,&mut paid).unwrap(){break;}}assert!(NumericProgramIngress::retire(&mut ingress,&read,&mut cx(usize::MAX)).unwrap());}
assert!(parser.as_mut().unwrap().begin_close(&read,&mut cx(usize::MAX)).unwrap());let mut returned=None;
 for _ in 0..100{
  let d=parser.as_ref().unwrap().close_demand().unwrap();let mut denied=cx(d.copy_bytes);denied.items=0;assert!(!parser.as_mut().unwrap().close_step(&read,&mut returned,&mut denied).unwrap());
  if d.release_bytes>0{let mut short=cx(d.copy_bytes);short.release=d.release_bytes-1;assert!(!parser.as_mut().unwrap().close_step(&read,&mut returned,&mut short).unwrap());}
  let mut paid=cx(d.copy_bytes);paid.release=d.release_bytes;if parser.as_mut().unwrap().close_step(&read,&mut returned,&mut paid).unwrap(){break;}
 }
 assert!(returned.is_some());assert!(NumericParserOwner::retire(&mut parser,&read,&mut cx(usize::MAX)).unwrap());
 let mut returned=returned.unwrap();let mut preview=None;assert!(returned.return_preview(&read,&mut preview,&mut cx(usize::MAX)).unwrap());
}
fn storage_cancel_law(cut:usize){
 use paid::parser_storage::NumericParserStorage;
 let owner=Arc::new(XlsxSnapshot{n:1});let mut read=OriginalWorksheetRead{owner:Arc::clone(&owner),live:true,binding:1};
 let mut worksheet=Some(cell_address::fixture(&owner));let mut formula=Some(String::from("1+2*3"));let mut preview=None;
 assert!(paid::receive_array_preview(&read,3,[4;32],&owner,&mut worksheet,(2,1,3,1),&mut formula,&mut preview,&mut cx(usize::MAX)).unwrap());
 let mut numeric=None;assert!(paid::NumericPreview::receive(&read,3,[4;32],&owner,&mut preview,&mut numeric,&mut cx(usize::MAX)).unwrap());
 let mut storage=None;assert!(NumericParserStorage::receive(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut storage,&mut cx(usize::MAX)).unwrap());
 if cut==3{let d=storage.as_ref().unwrap().demand().unwrap();let mut rejected=cx(d.copy_bytes);rejected.capacity=d.capacity_bytes;rejected.deny=true;assert!(storage.as_mut().unwrap().allocate_step(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut rejected).is_err());assert!(storage.as_mut().unwrap().allocate_step(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut cx(usize::MAX)).is_err());}
 else{for _ in 0..cut{let d=storage.as_ref().unwrap().demand().unwrap();let mut exact=cx(d.copy_bytes);exact.capacity=d.capacity_bytes;storage.as_mut().unwrap().allocate_step(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut exact).unwrap();}}
 read.live=false;
 for _ in 0..4{if storage.as_ref().unwrap().is_empty(){break;}let d=storage.as_ref().unwrap().close_demand().unwrap();let mut short=cx(d.copy_bytes);short.release=d.release_bytes-1;assert!(!storage.as_mut().unwrap().close_step(&read,&mut short).unwrap());let mut exact=cx(d.copy_bytes);exact.release=d.release_bytes;storage.as_mut().unwrap().close_step(&read,&mut exact).unwrap();}
 assert!(storage.as_ref().unwrap().is_empty());assert!(NumericParserStorage::retire(&mut storage,&read,&mut cx(usize::MAX)).unwrap());
 let mut preview=None;assert!(numeric.as_mut().unwrap().return_preview(&read,&mut preview,&mut cx(usize::MAX)).unwrap());
}
fn evaluator_law(expr:&str,expected:Option<Result<f64,&'static str>>,cut:Option<usize>){
 use paid::parser::NumericValue;use paid::parser_owner::{NumericParserOwner,NumericCompileStatus};use paid::parser_storage::NumericParserStorage;
 use paid::program_ingress::NumericProgramIngress;use paid::numeric_evaluator::{NumericEvaluator,NumericEvaluationStatus};
 let owner=Arc::new(XlsxSnapshot{n:1});let mut read=OriginalWorksheetRead{owner:Arc::clone(&owner),live:true,binding:1};
 let mut worksheet=Some(cell_address::fixture(&owner));let mut formula=Some(expr.to_owned());let mut preview=None;
 assert!(paid::receive_array_preview(&read,3,[4;32],&owner,&mut worksheet,(2,1,3,1),&mut formula,&mut preview,&mut cx(usize::MAX)).unwrap());
 let mut numeric=None;assert!(paid::NumericPreview::receive(&read,3,[4;32],&owner,&mut preview,&mut numeric,&mut cx(usize::MAX)).unwrap());
 let mut storage=None;assert!(NumericParserStorage::receive(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut storage,&mut cx(usize::MAX)).unwrap());
 for _ in 0..2{let d=storage.as_ref().unwrap().demand().unwrap();let mut turn=cx(d.copy_bytes);turn.capacity=d.capacity_bytes;storage.as_mut().unwrap().allocate_step(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut turn).unwrap();}
 let mut parser=None;assert!(storage.as_mut().unwrap().publish(&read,3,[4;32],&owner,&mut numeric,&mut parser,&mut cx(usize::MAX)).unwrap());assert!(NumericParserStorage::retire(&mut storage,&read,&mut cx(usize::MAX)).unwrap());
 for _ in 0..1000{let parser=parser.as_mut().unwrap();if parser.status()!=NumericCompileStatus::Progress{break;}let d=parser.demand();assert!(parser.advance(&read,3,[4;32],&owner,&mut cx(d.copy_bytes)).unwrap());}
 if expected.is_none(){assert!(matches!(parser.as_ref().unwrap().status(),NumericCompileStatus::NeedGeneral|NumericCompileStatus::Invalid));}
 let mut ingress=None;let mut evaluator=None;
 if expected.is_some(){
  assert_eq!(parser.as_ref().unwrap().status(),NumericCompileStatus::Ready);
  assert!(NumericProgramIngress::receive(&read,3,[4;32],&owner,&mut ingress,&mut cx(usize::MAX)).unwrap());assert!(ingress.as_mut().unwrap().capture(parser.as_mut().unwrap(),&read,3,[4;32],&owner,&mut cx(usize::MAX)).unwrap());
  assert!(NumericEvaluator::receive(&read,3,[4;32],&owner,&mut ingress,&mut evaluator,&mut cx(usize::MAX)).unwrap());
  for turn in 0..1000{if cut==Some(turn){break;}let eval=evaluator.as_mut().unwrap();if eval.status()!=NumericEvaluationStatus::Progress{break;}
   let d=eval.demand().unwrap();let mut denied=cx(d.copy_bytes);denied.items=0;assert!(!eval.advance(&read,3,[4;32],&owner,&mut denied).unwrap());
   if cut==Some(1000)&&d.capacity_bytes==0&&d.copy_bytes!=NumericProgramIngress::next_demand().copy_bytes{let mut rejected=cx(d.copy_bytes);rejected.deny=true;assert!(eval.advance(&read,3,[4;32],&owner,&mut rejected).is_err());assert!(eval.advance(&read,3,[4;32],&owner,&mut cx(d.copy_bytes)).is_err());break;}
   let mut paid=cx(d.copy_bytes);paid.capacity=d.capacity_bytes;assert!(eval.advance(&read,3,[4;32],&owner,&mut paid).unwrap());}
  if cut.is_none(){match (expected.unwrap(),evaluator.as_ref().unwrap().status()){
    (Ok(want),NumericEvaluationStatus::Value(NumericValue::Number(actual)))=>assert!((actual-want).abs()<1e-9),
    (Err(want),NumericEvaluationStatus::Failure(calc_support::NumericScalarFailure::Excel(actual)))=>assert_eq!(actual,want),
    (want,actual)=>panic!("numeric evaluator mismatch: {want:?} {actual:?}"),
  }}
 }
 read.live=false;
 if evaluator.is_some(){for _ in 0..1000{let d=evaluator.as_ref().unwrap().close_demand().unwrap();let mut denied=cx(d.copy_bytes);denied.items=0;assert!(!evaluator.as_mut().unwrap().close_step(&read,&mut ingress,&mut denied).unwrap());let mut paid=cx(d.copy_bytes);paid.release=d.release_bytes;if evaluator.as_mut().unwrap().close_step(&read,&mut ingress,&mut paid).unwrap(){break;}}assert!(NumericEvaluator::retire(&mut evaluator,&read,&mut cx(usize::MAX)).unwrap());}
 if ingress.is_some(){for _ in 0..1000{let d=ingress.as_ref().unwrap().close_demand().unwrap();let mut paid=cx(d.copy_bytes);paid.release=d.release_bytes;if ingress.as_mut().unwrap().close_step(&read,&mut paid).unwrap(){break;}}assert!(NumericProgramIngress::retire(&mut ingress,&read,&mut cx(usize::MAX)).unwrap());}
 assert!(parser.as_mut().unwrap().begin_close(&read,&mut cx(usize::MAX)).unwrap());let mut returned=None;
 for _ in 0..1000{let d=parser.as_ref().unwrap().close_demand().unwrap();let mut paid=cx(d.copy_bytes);paid.release=d.release_bytes;if parser.as_mut().unwrap().close_step(&read,&mut returned,&mut paid).unwrap(){break;}}
 assert!(NumericParserOwner::retire(&mut parser,&read,&mut cx(usize::MAX)).unwrap());let mut returned=returned.unwrap();let mut preview=None;assert!(returned.return_preview(&read,&mut preview,&mut cx(usize::MAX)).unwrap());
}
fn reference_law(text:&str,cut:Option<usize>){
 use paid::numeric_reference::{ReferenceCursor,ReferenceStatus};
 let owner=Arc::new(XlsxSnapshot{n:1});let mut read=OriginalWorksheetRead{owner:Arc::clone(&owner),live:true,binding:1};
 let mut worksheet=Some(cell_address::fixture(&owner));let mut formula=Some(text.to_owned());let mut preview=None;
 assert!(paid::receive_array_preview(&read,3,[4;32],&owner,&mut worksheet,(2,1,3,1),&mut formula,&mut preview,&mut cx(usize::MAX)).unwrap());
 let mut numeric=None;assert!(paid::NumericPreview::receive(&read,3,[4;32],&owner,&mut preview,&mut numeric,&mut cx(usize::MAX)).unwrap());
 let mut cursor=None;let mut denied=cx(usize::MAX);denied.items=0;assert!(!ReferenceCursor::receive(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut cursor,&mut denied).unwrap());
 assert!(ReferenceCursor::receive(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut cursor,&mut cx(usize::MAX)).unwrap());
 let mut other_ws=Some(cell_address::fixture(&owner));let mut other_formula=Some(text.to_owned());let mut other_preview=None;
 assert!(paid::receive_array_preview(&read,3,[4;32],&owner,&mut other_ws,(2,1,3,1),&mut other_formula,&mut other_preview,&mut cx(usize::MAX)).unwrap());
 let mut other_numeric=None;assert!(paid::NumericPreview::receive(&read,3,[4;32],&owner,&mut other_preview,&mut other_numeric,&mut cx(usize::MAX)).unwrap());
 if !text.is_empty(){assert!(cursor.as_mut().unwrap().advance(&read,3,[4;32],&owner,other_numeric.as_ref().unwrap(),&mut cx(usize::MAX)).is_err());}
 for turn in 0..200{if cut==Some(turn){break;}let cursor=cursor.as_mut().unwrap();if cursor.status()!=ReferenceStatus::Progress{break;}
  let d=ReferenceCursor::demand();let mut denied=cx(d.copy_bytes);denied.items=0;assert!(!cursor.advance(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut denied).unwrap());
  let mut foreign=cx(d.copy_bytes);foreign.binding=2;assert!(cursor.advance(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut foreign).is_err());
  assert!(cursor.advance(&read,3,[4;32],&owner,numeric.as_ref().unwrap(),&mut cx(d.copy_bytes)).unwrap());
 }
 if cut.is_none(){match (cursor.as_ref().unwrap().status(),reference_oracle::formula::parse_formula(text)){
  (ReferenceStatus::Reference{row,col,absolute_row,absolute_col},Some(reference_oracle::formula::Expr::Cell(expected)))=>{assert_eq!((row,col,absolute_row,absolute_col),(expected.row,expected.col,expected.absolute_row,expected.absolute_col));assert!(expected.sheet.is_none());},
  (ReferenceStatus::General,Some(reference_oracle::formula::Expr::Cell(_)))=>panic!("missed reference {text}"),
  (ReferenceStatus::General,_)=>{},(actual,_)=>panic!("reference mismatch {text}: {actual:?}"),
 }}
 read.live=false;assert!(ReferenceCursor::retire(&mut cursor,&read,&mut cx(usize::MAX)).unwrap());let mut preview=None;assert!(numeric.as_mut().unwrap().return_preview(&read,&mut preview,&mut cx(usize::MAX)).unwrap());let mut other_preview=None;assert!(other_numeric.as_mut().unwrap().return_preview(&read,&mut other_preview,&mut cx(usize::MAX)).unwrap());
}
fn main(){
 for text in ["A1","$b$2","AA10","XFD1048576","A01"," A1 ","A0","XFE1","A1:B2","SUM(A1)","A1+1","TRUE"]{reference_law(text,None);}
 for cut in 0..12{reference_law("$XFD$1048576",Some(cut));}
 assert_eq!(calc_support::numeric_scalar_binary('+',calc_support::NumericScalar::Empty,calc_support::NumericScalar::Number(3.0)),Ok(3.0));
 assert_eq!(calc_support::numeric_scalar_binary('/',calc_support::NumericScalar::Number(1.0),calc_support::NumericScalar::Empty),Err(calc_support::NumericScalarFailure::Excel("#DIV/0!")));
 assert_eq!(calc_support::numeric_scalar_unary(false,calc_support::NumericScalar::Empty),Ok(-0.0));
 EVAL_ROWS
 evaluator_law("TRUE+2",Some(Ok(3.0)),None);evaluator_law("-TRUE",Some(Ok(-1.0)),None);evaluator_law("50%",Some(Ok(0.5)),None);
 evaluator_law("1/0",Some(Err("#DIV/0!")),None);evaluator_law("0^0",Some(Err("#NUM!")),None);evaluator_law("A1",None,None);evaluator_law("1+",None,None);
 for cut in 0..50{evaluator_law("1+2*3",Some(Ok(7.0)),Some(cut));}
 evaluator_law("1+2*3",Some(Ok(7.0)),Some(1000));
 for cut in 0..=3{storage_cancel_law(cut);}
 parser_owner_law(None,false);parser_owner_law(None,true);for cut in 0..60{parser_owner_law(Some(cut),false);}
 let owner=Arc::new(XlsxSnapshot{n:1});let foreign=Arc::new(XlsxSnapshot{n:1});
 let read=OriginalWorksheetRead{owner:Arc::clone(&owner),live:true,binding:1};
 let mut worksheet=Some(cell_address::fixture(&owner));let mut formula=Some(String::from("SUM(A1:A2)"));let ptr=formula.as_ref().unwrap().as_ptr();let mut out=None;
 let quote=paid::array_preview_birth_demand().copy_bytes;
 assert!(!paid::receive_array_preview(&read,3,[4;32],&owner,&mut worksheet,(2,1,3,1),&mut formula,&mut out,&mut cx(quote-1)).unwrap());
 assert!(paid::receive_array_preview(&read,3,[4;32],&foreign,&mut worksheet,(2,1,3,1),&mut formula,&mut out,&mut cx(quote)).is_err());
 assert!(paid::receive_array_preview(&read,3,[4;32],&owner,&mut worksheet,(0,1,3,1),&mut formula,&mut out,&mut cx(quote)).is_err());
 assert!(worksheet.is_some() && formula.as_ref().unwrap().as_ptr()==ptr);
 assert!(paid::receive_array_preview(&read,3,[4;32],&owner,&mut worksheet,(2,1,3,1),&mut formula,&mut out,&mut cx(quote)).unwrap());
 assert!(worksheet.is_none()&&formula.is_none());
 assert!(Arc::ptr_eq(&owner,&out.as_ref().unwrap().snapshot));assert_eq!(out.as_ref().unwrap().formula().unwrap().as_ptr(),ptr);
 let mut numeric=None;assert!(paid::NumericPreview::receive(&read,3,[4;32],&owner,&mut out,&mut numeric,&mut cx(usize::MAX)).unwrap());
 assert!(out.is_none());let mut numeric=numeric.unwrap();let mut token=None;
 for _ in 0..30 {assert!(numeric.step(&read,3,[4;32],&owner,&mut token,&mut cx(usize::MAX)).unwrap());if matches!(token.take().unwrap().unwrap(),paid::lexer::LexerStatus::NeedGeneral){break}}
 let quote=paid::NumericPreview::anchor_formula_demand().copy_bytes;
 assert!(!numeric.take_anchor_formula(&read,3,[4;32],&owner,&mut cx(quote-1)).unwrap());
 assert!(numeric.take_anchor_formula(&read,3,[4;32],&owner,&mut cx(quote)).unwrap());
 assert!(numeric.return_preview(&read,&mut out,&mut cx(usize::MAX)).is_err());
 assert!(!numeric.restore_anchor_formula(&read,&mut cx(quote-1)).unwrap());
 assert!(numeric.restore_anchor_formula(&read,&mut cx(quote)).unwrap());
 assert!(numeric.take_anchor_formula(&read,3,[4;32],&owner,&mut cx(quote)).unwrap());
 let mut refusal=cx(quote);refusal.deny=true;assert!(numeric.restore_anchor_formula(&read,&mut refusal).is_err());
 assert!(numeric.finish_preview(&read,3,[4;32],&owner,&token,&mut out,&mut cx(usize::MAX)).is_err());
 assert!(numeric.return_preview(&read,&mut out,&mut cx(usize::MAX)).unwrap());
 let p=out.take().unwrap();assert_eq!(p.formula().unwrap(),"SUM(A1:A2)");assert_eq!(p.formula().unwrap().as_ptr(),ptr);drop(p);
 let mut ws=Some(cell_address::fixture(&owner));let mut formula=Some(String::from("1+2*3"));let original=formula.as_ref().unwrap().as_ptr();
 assert!(paid::receive_array_preview(&read,3,[4;32],&owner,&mut ws,(2,1,3,1),&mut formula,&mut out,&mut cx(usize::MAX)).unwrap());
 let mut numeric=None;assert!(paid::NumericPreview::receive(&read,3,[4;32],&owner,&mut out,&mut numeric,&mut cx(usize::MAX)).unwrap());let mut numeric=numeric.unwrap();
 let mut statuses=Vec::new();let mut result=None;
 for _ in 0..50{assert!(numeric.step(&read,3,[4;32],&owner,&mut result,&mut cx(usize::MAX)).unwrap());let status=result.take().unwrap().unwrap();if let paid::lexer::LexerStatus::Token(t)=status {statuses.push(t)} if status==paid::lexer::LexerStatus::Complete{break}}
 use paid::lexer::NumericToken as T;
 assert_eq!(statuses,vec![T::Number(1.0),T::Plus,T::Number(2.0),T::Multiply,T::Number(3.0)]);
 assert!(numeric.finish_preview(&read,3,[4;32],&owner,&result,&mut out,&mut cx(usize::MAX)).unwrap());assert_eq!(out.as_ref().unwrap().formula().unwrap().as_ptr(),original);
 let mut numeric=None;assert!(paid::NumericPreview::receive(&read,3,[4;32],&owner,&mut out,&mut numeric,&mut cx(usize::MAX)).unwrap());let mut numeric=numeric.unwrap();
 let mut rejected=cx(usize::MAX);rejected.deny=true;assert!(numeric.step(&read,3,[4;32],&owner,&mut result,&mut rejected).is_err());assert!(result.take().is_some());
 assert!(numeric.step(&read,3,[4;32],&owner,&mut result,&mut cx(usize::MAX)).is_err());
 assert!(numeric.return_preview(&read,&mut out,&mut cx(usize::MAX)).unwrap());assert_eq!(out.as_ref().unwrap().formula().unwrap().as_ptr(),original);
 let preview=out.as_mut().unwrap();let mut original_formula=None;preview.take_anchor_formula(&mut original_formula).unwrap();assert!(preview.formula().is_none());assert_eq!(original_formula.as_ref().unwrap().as_ptr(),original);
 let mut foreign_formula=Some(String::from("1+2*3"));assert!(preview.restore_anchor_formula(&mut foreign_formula).is_err());assert!(foreign_formula.is_some());
 preview.restore_anchor_formula(&mut original_formula).unwrap();assert_eq!(preview.formula().unwrap().as_ptr(),original);
 println!("actual preview and authority: paid admission, refusal and original ownership matched");
}
'''.replace("AUTHORITY",authority).replace("BOUNDS",bounds).replace("TRANSFER",transfer).replace("CHILD",str(commands))
formula_file=next(root.rglob("🗣️vocabulary/🧮️formula/🦀️.rs")).resolve()
vocabulary=next(root.rglob("🗣️vocabulary/🦀️.rs")).read_text()
column=vocabulary[vocabulary.index("pub fn column_index("):vocabulary.index("/// 🔤️ Splits an A1-style cell reference")]
support+="\nmod reference_oracle { const XLSX_MAX_ROW:u32=1048576;const XLSX_MAX_COLUMN:u32=16383;\n"+column+"\n#[path = "+chr(34)+str(formula_file)+chr(34)+"] pub mod formula; }\n"
calculation=next(root.rglob("🧮️calculation/🦀️.rs")).read_text()
values=calculation[calculation.index("#[derive(Clone, Debug, PartialEq)]\nenum Val"):calculation.index("//#endregion 🔖️Values")]
arithmetic=calculation[calculation.index("fn binary_value("):calculation.index("fn compare_value(")]
import json
cases=json.loads((ticket/"xlsx-numeric-evaluation-cases.json").read_text())["cases"]
rows="".join("evaluator_law("+json.dumps(case["expression"].removeprefix("="))+",Some(Ok("+repr(float(case["expected"]))+"f64)),None);" for case in cases)
fixture=fixture.replace("EVAL_ROWS",rows)
support+="\nmod calc_support { #[allow(dead_code)] enum XlsxCellValue { Number(f64), InlineString(String), Boolean(bool) }\n"+values+arithmetic+"\n}\n"
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 source=Path(d)/"law.rs";exe=Path(d)/"law"
 source.write_text(support+fixture)
 subprocess.run([shutil.which("rustc"),"--edition=2021",str(source),"-o",str(exe)],check=True,timeout=30)
 subprocess.run([str(exe)],check=True,timeout=30)
