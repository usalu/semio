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
 pub mod snapshot {pub use crate::XlsxSnapshot;} pub mod vocabulary {pub mod rectangle_overlap {pub struct ArrayOverlapSweep;impl ArrayOverlapSweep{pub fn transition_copy_bound()->usize{128}} #[derive(Clone,Copy)] pub enum OverlapStorage{Nodes(usize)} pub mod growth {use crate::*; pub struct OverlapGrowth;impl OverlapGrowth{pub fn is_complete(&self)->bool{true}pub fn terminal_is_empty(&self)->bool{true}pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(Default::default())}pub fn close_step(&mut self,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}}}}}}
 pub mod mutations {pub mod cell_address {pub use crate::cell_address::XlsxWorksheetAuthority; pub mod array_groups {pub use crate::ArrayGroupStatus;}} pub mod recalculation {pub use crate::ArrayCreationPreview;}}
}}}}}
pub mod retained_command {pub mod __job {pub use crate::{OriginalSourceBinding,OriginalTurnFailure,StepContext,receive_original_retained_work};}}
pub mod array_input { use super::*; pub fn paid_input_step(cx:&mut StepContext<'_>,d:RetirementDemand,_:u64,f:impl FnOnce())->Result<bool,OriginalTurnFailure>{if !cx.retained_work_can_enter(d){return Ok(false)} f();if cx.deny{Err(OriginalTurnFailure)}else{Ok(true)}} }
#[derive(Clone,Copy)] pub struct OriginalSourceBinding(u8);impl OriginalSourceBinding{fn borrow(c:&StepContext<'_>)->Self{Self(c.binding)}fn matches(&self,c:&StepContext<'_>)->bool{self.0==c.binding}}
pub mod retained_source {pub use crate::OriginalWorksheetRead;}
pub struct XlsxSnapshot {n:u8}
pub struct XlsxWorksheetAddress {n:u8}
pub struct ArrayCreation {worksheet:XlsxWorksheetAddress,first_row:u32,first_col:u32,last_row:u32,last_col:u32,formula:String}
struct ArrayCreationVacancyCursor((u32,u32,u32,u32)); impl ArrayCreationVacancyCursor {fn new(b:(u32,u32,u32,u32))->Self{Self(b)} fn is_retiring(&self)->bool{false} fn is_complete(&self)->bool{true}}
#[derive(Default)] struct FormulaContentCursor;
#[derive(Clone,Copy,Debug)] pub enum ArrayGroupStatus {Progress,Complete}
pub struct ArrayCreationPreview {snapshot:Arc<XlsxSnapshot>,creation:Option<ArrayCreation>,part_index:usize,vacancy:ArrayCreationVacancyCursor,content:Option<FormulaContentCursor>,refused:bool,anchor_formula:Option<(usize,usize,usize)>}
type Rectangle=(u32,u32,u32,u32); const XLSX_MAX_COLUMN:u32=16383;const XLSX_MAX_ROW:u32=1048576;
pub struct OriginalWorksheetRead {owner:Arc<XlsxSnapshot>,live:bool,binding:u8}
impl OriginalWorksheetRead {fn snapshot(&self)->&XlsxSnapshot{self.owner.as_ref()} fn has_read(&self)->bool{true} fn lease(&self)->Option<(usize,u16,u64)>{Some((9,1,1))} fn matches_turn(&self,cx:&StepContext<'_>)->bool{self.binding==cx.binding} fn matches(&self,g:u64,r:[u8;32],o:&Arc<XlsxSnapshot>)->bool{self.live&&g==3&&r==[4;32]&&Arc::ptr_eq(&self.owner,o)}}
#[derive(Default,Clone,Copy)] pub struct RetirementDemand {copy_bytes:usize,release_bytes:usize,depth:usize}
#[derive(Default,Clone,Copy)] pub struct RetainedCloneProgress {copied_items:usize,copied_bytes:usize,released_bytes:usize}
pub enum RetainedCloneStep {Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
pub struct RetainedWorkOutcome {result:Result<RetainedCloneStep,ValueError>,work:u64}
#[derive(Debug)] pub struct ValueError;impl ValueError{fn invariant(_:&'static str)->Self{Self} fn retained_progress(&self)->RetainedCloneProgress{Default::default()} fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
#[derive(Debug)] pub struct OriginalTurnFailure;impl From<ValueError> for OriginalTurnFailure {fn from(_:ValueError)->Self{Self}}
pub struct Parent;impl Parent{fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),OriginalTurnFailure>{Ok(())}}
pub struct StepContext<'a>{binding:u8,copy:usize,items:usize,fuel:u64,deny:bool,_p:std::marker::PhantomData<&'a()>}
pub struct RetainedAllocationEffect<'a>{_p:std::marker::PhantomData<&'a ()>} impl RetainedAllocationEffect<'_>{fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(1)} fn performed(&mut self,_:u64)->Result<bool,ValueError>{Ok(true)}}
impl StepContext<'_>{fn original_source_parent(&self)->Result<Parent,OriginalTurnFailure>{Ok(Parent)} fn original_retirement_active(&self)->bool{true} fn retirement_should_yield(&self)->bool{false} fn admit_work_step(&self,d:RetirementDemand)->Result<bool,ValueError>{Ok(self.retained_work_can_enter(d))} fn is_cancelled(&self)->bool{false} fn should_yield(&self)->bool{false} fn fuel_remaining(&self)->u64{self.fuel} fn retained_work_can_enter(&self,d:RetirementDemand)->bool{self.items>0&&self.copy>=d.copy_bytes} fn retained_grant(&self){} fn with_original_source_effect<R>(&mut self,_:(),f:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u64)>,ValueError>{Ok(Some((f(self,&mut RetainedAllocationEffect{_p:std::marker::PhantomData}),1)))}}
pub fn receive_original_retained_work(cx:&mut StepContext<'_>,o:RetainedWorkOutcome)->Result<(),OriginalTurnFailure>{if cx.deny{return Err(OriginalTurnFailure)}o.result?;Ok(())}
fn cx(copy:usize)->StepContext<'static>{StepContext{binding:1,copy,items:1,fuel:1,deny:false,_p:std::marker::PhantomData}}
'''
fixture=r'''
mod cell_address {use super::*;
 AUTHORITY
 pub fn fixture(owner:&Arc<XlsxSnapshot>)->XlsxWorksheetAuthority{XlsxWorksheetAuthority{snapshot:Arc::downgrade(owner),address:XlsxWorksheetAddress{n:9},part_index:9}}
}
BOUNDS
impl ArrayCreationPreview {TRANSFER fn anchor_placement(&self)->Result<(),&'static str>{Ok(())} fn select_overlap_growth(&self,_:standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::OverlapStorage)->Result<standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::growth::OverlapGrowth,ValueError>{Ok(standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::growth::OverlapGrowth)} fn overlap_growth_demand(&self,_:&standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::growth::OverlapGrowth)->Result<RetirementDemand,ValueError>{Ok(Default::default())} fn advance_overlap_growth(&mut self,_:&mut standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::growth::OverlapGrowth,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}} fn next_release_bytes(&self)->usize{0} fn next_release_copy_bytes(&self)->usize{0} fn vacancy_complete(&self)->bool{true} fn release_storage(&mut self,_:usize)->usize{0} fn is_retiring(&self)->bool{false} fn begin_retirement(&mut self){} fn retirement_ready(&self)->bool{true} fn take_retirement_diagnostic(&mut self)->Option<&'static str>{None} fn advance(&mut self,_:usize)->Result<(usize,ArrayGroupStatus),&'static str>{Ok((1,ArrayGroupStatus::Progress))}}
#[path="CHILD"] mod paid;
fn main(){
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
 let mut scan=None;let scan_quote=paid::NumericPreview::scan_demand().copy_bytes;
 assert!(!numeric.scan(&read,3,[4;32],&owner,&mut scan,&mut cx(scan_quote-1)).unwrap());assert!(scan.is_none());
 assert!(numeric.scan(&read,3,[4;32],&owner,&mut scan,&mut cx(scan_quote)).unwrap());assert!(matches!(scan.take(),Some(Ok(ArrayGroupStatus::Progress))));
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
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 source=Path(d)/"law.rs";exe=Path(d)/"law"; isolated=Path(d)/"preview.rs"
 child=commands.read_text()
 import re
 child=re.sub(r'#\[path = "numeric-(?:parser|parser-owner|parser-storage|evaluator|program-ingress|reference)\.rs"\]\npub mod [a-z_]+;\n', '', child)
 child=child.replace('pub use semio_s_artifact_stdio_xlsx_base_numeric::lexer;',f'#[path = "{commands.parent.parent / "🔢️numeric/numeric-lexer.rs"}"] pub mod lexer;')
 child=child.replace('pub use semio_s_artifact_stdio_xlsx_base_numeric::parser;','')
 child=child.replace('#[path = "array-formula-loan.rs"]\npub mod formula_loan;\n','')
 start=child.index("fn paid_anchor_placement<")
 end=child.index("fn pay_formula_return(",start)
 child=child[:start]+child[end:]

 start=child.index("    /// 📏 Quotes the borrowed insertion site")
 end=child.index("    /// 📏 Quotes the next completed-scan backing release",start)
 child=child[:start]+child[end:]
 child=child.replace("recalculation::{ArrayAnchorPlacement, ArrayCreationPreview}", "recalculation::ArrayCreationPreview")
 isolated.write_text(child)
 source.write_text(support+fixture.replace(str(commands),str(isolated)))
 subprocess.run([shutil.which("rustc"),"--edition=2021",str(source),"-o",str(exe)],check=True,timeout=30)
 subprocess.run([str(exe)],check=True,timeout=30)
