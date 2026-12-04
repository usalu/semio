"""🧪 Compose paid preview scan with extracted live worksheet and overlap cursors."""
from pathlib import Path
import runpy,sys,shutil,subprocess,tempfile
ticket=Path(__file__).parent
before=sys.argv
try:
 sys.argv=[str(ticket/"audit-xlsx-array-one-unit-real.py")]
 scanner=runpy.run_path(sys.argv[0])
 sys.argv=[str(ticket/"xlsx-paid-preview-birth-harness.py")]
 paid=runpy.run_path(sys.argv[0])
finally:sys.argv=before
support=paid["support"]
support=support.replace("#![allow(dead_code,private_interfaces)]","")
start=support.index("pub mod vocabulary {pub mod rectangle_overlap")
end=support.index("pub mod mutations {",start)
support=support[:start]+"pub mod vocabulary {pub mod rectangle_overlap {pub use crate::{ArrayOverlapSweep,OverlapStorage}; pub mod growth {pub use crate::growth::OverlapGrowth;}}}"+support[end:]
support=support.replace("pub struct XlsxSnapshot {n:u8}","pub struct XlsxSnapshot {n:u8,xml_parts:Vec<Part>}\nstruct Part{document:Document} struct Document{root:Option<XmlNode>}")
support=support.replace("struct ArrayCreationVacancyCursor((u32,u32,u32,u32)); impl ArrayCreationVacancyCursor {fn new(b:(u32,u32,u32,u32))->Self{Self(b)} fn is_retiring(&self)->bool{false} fn is_complete(&self)->bool{true}}","")
support=support.replace("vacancy:ArrayCreationVacancyCursor", "vacancy:group::vacancy::ArrayCreationVacancyCursor")
support=support.replace("#[derive(Default)] struct FormulaContentCursor;","")
support=support.replace("#[derive(Clone,Copy,Debug)] pub enum ArrayGroupStatus {Progress,Complete}","pub use group::ArrayGroupStatus;")
support=support.replace("type Rectangle=(u32,u32,u32,u32); const XLSX_MAX_COLUMN:u32=16383;const XLSX_MAX_ROW:u32=1048576;","")
support=support.replace("binding:u8,copy:usize,items:usize", "binding:u8,copy:usize,capacity:usize,release:usize,items:usize")
support=support.replace("binding:1,copy,items:1", "binding:1,copy,capacity:usize::MAX,release:usize::MAX,items:1")
support=support.replace("pub struct RetirementDemand {copy_bytes:usize,release_bytes:usize,depth:usize}", "pub struct RetirementDemand {copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}")
support=support.replace("#[derive(Default,Clone,Copy)] pub struct RetainedCloneProgress", "#[derive(Default,Clone,Copy,Debug)] pub struct RetainedCloneProgress")
support=support.replace("pub struct RetainedCloneProgress {copied_items:usize,copied_bytes:usize,released_bytes:usize}", "pub struct RetainedCloneProgress {copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}")
support=support.replace("#[derive(Debug)] pub struct ValueError;impl ValueError{fn invariant(_:&'static str)->Self{Self} fn retained_progress(&self)->RetainedCloneProgress{Default::default()} fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}", "#[derive(Debug)] pub struct ValueError(RetainedCloneProgress);pub enum ValueRefusalKind{AllocationFailed} impl ValueError{fn invariant(_:&'static str)->Self{Self(Default::default())} fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self(Default::default())} fn retained_progress(&self)->RetainedCloneProgress{self.0} fn with_retained_progress(mut self,p:RetainedCloneProgress)->Self{self.0=p;self}}")
support=support.replace("pub struct RetainedWorkOutcome {result:Result<RetainedCloneStep,ValueError>,work:u64}", "pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError> {result:Result<T,E>,work:u128}")
start=support.index("pub struct RetainedAllocationEffect")
end=support.index("pub fn receive_original_retained_work",start)
support=support[:start]+r'''
#[derive(Clone,Copy)] pub struct RetainedCloneGrant {maximum_items:usize,maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_release_bytes:usize,maximum_depth:usize}
pub struct RetainedAllocationEffect<'a>{g:RetainedCloneGrant,actual:&'a mut Option<usize>,work:u128}
impl RetainedAllocationEffect<'_>{fn grant(&self)->RetainedCloneGrant{self.g}fn actual(&mut self)->&mut Option<usize>{self.actual}fn performed_boundary(&self)->u128{self.work}fn performed_since(&self,b:u128)->Result<u128,ValueError>{Ok(self.work-b)}fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(1u64.saturating_sub(self.work as u64))}fn performed(&mut self,n:u64)->Result<bool,ValueError>{if self.work+n as u128>1{return Ok(false)}self.work+=n as u128;Ok(true)}}
impl StepContext<'_>{fn original_source_parent(&self)->Result<Parent,OriginalTurnFailure>{Ok(Parent)} fn original_retirement_active(&self)->bool{true} fn retirement_should_yield(&self)->bool{false} fn admit_work_step(&self,d:RetirementDemand)->Result<bool,ValueError>{Ok(self.retained_work_can_enter(d))} fn is_cancelled(&self)->bool{false} fn should_yield(&self)->bool{false} fn fuel_remaining(&self)->u64{self.fuel} fn retained_work_can_enter(&self,d:RetirementDemand)->bool{self.items>0&&self.copy>=d.copy_bytes&&self.capacity>=d.capacity_bytes&&self.release>=d.release_bytes} fn retained_grant(&self)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:self.items,maximum_copy_bytes:self.copy,maximum_capacity_bytes:self.capacity,maximum_release_bytes:self.release,maximum_depth:8}} fn with_original_source_effect<R>(&mut self,g:RetainedCloneGrant,f:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{let mut actual=None;let mut e=RetainedAllocationEffect{g,actual:&mut actual,work:0};let r=f(self,&mut e);Ok(Some((r,e.work)))}}
'''+support[end:]
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
preview=next(root.rglob("🧭️canonical-edit/🦀️.rs")).read_text()
advance=preview[preview.index("    pub fn advance(&mut self, grant:"):preview.index("    /// 📤️ Transfers both remaining owners")]
advance=advance.replace("xlsx_model::","semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::")
content=next(root.rglob("🧮️formula/🔎️content/🦀️.rs")).read_text()
content=content[content.index("#[derive(Default)]"):content.index("/// 🔎️ Checks formula content")]
fixture=r'''
mod cell_address {use super::*; AUTHORITY
 pub fn fixture(owner:&Arc<XlsxSnapshot>)->XlsxWorksheetAuthority{XlsxWorksheetAuthority{snapshot:Arc::downgrade(owner),address:XlsxWorksheetAddress{n:9},part_index:0}}
}
BOUNDS
impl ArrayCreationPreview {TRANSFER ADVANCE}
#[path="CHILD"] mod paid;
fn element(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode {
 XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(k,v)|XmlAttr{name:(*k).into(),value:(*v).into()}).collect(),children}
}
fn main(){
 for case in 0..6 {
  let ns=SPREADSHEETML_NAMESPACES[0];
  let formula_node=if case>=2{vec![element("f",&[("t","array"),("ref",if case==5{"A2:A3"}else{"A1:A1"})],vec![])]}else{vec![]};
  let cells=if case!=0{vec![element("row",&[("r","1")],vec![element("c",&[("r","A1")],formula_node)])]}else{vec![]};
  let target=if case>=2{(3,1,3,1)}else{(1,0,1,0)};
  let root=element("worksheet",&[("xmlns",ns)],vec![element("sheetData",&[],cells)]);
  let owner=Arc::new(XlsxSnapshot{n:1,xml_parts:vec![Part{document:Document{root:Some(root)}}]});
  let read=OriginalWorksheetRead{owner:Arc::clone(&owner),live:true,binding:1};
  let mut worksheet=Some(cell_address::fixture(&owner));let mut formula=Some(String::from("1+2"));let mut preview=None;
  assert!(paid::receive_array_preview(&read,3,[4;32],&owner,&mut worksheet,target,&mut formula,&mut preview,&mut cx(usize::MAX)).unwrap());
  let mut numeric=None;assert!(paid::NumericPreview::receive(&read,3,[4;32],&owner,&mut preview,&mut numeric,&mut cx(usize::MAX)).unwrap());
  let mut numeric=numeric.unwrap();assert!(numeric.return_preview(&read,&mut preview,&mut cx(usize::MAX)).is_err());let mut result=None;let mut completed=false;let mut canceled=false;
  for _ in 0..10000 {assert!(numeric.scan(&read,3,[4;32],&owner,&mut result,&mut cx(usize::MAX)).unwrap());
   match result.take().unwrap(){Ok(ArrayGroupStatus::Complete)=>{assert!(case!=1&&case!=5);completed=true;break},Err(reason)=>{assert!(case==1||case==5);assert_eq!(reason,if case==1{"array rectangle contains an occupied cell"}else{"invalid array formula anchor or range"});completed=true;break},Ok(ArrayGroupStatus::NeedStorage(d))=>{
    assert!(case>=2);assert!(numeric.select_overlap_growth(&read,3,[4;32],&owner,d,&mut cx(usize::MAX)).unwrap());
    if case==3 {
     let mut refusal=cx(usize::MAX);refusal.deny=true;assert!(numeric.advance_overlap_growth(&read,3,[4;32],&owner,&mut refusal).is_err());
     assert!(numeric.scan(&read,3,[4;32],&owner,&mut result,&mut cx(usize::MAX)).is_err());
     for _ in 0..100 {if numeric.close_preview_step(&read,&mut cx(usize::MAX)).unwrap(){break}}
     assert!(numeric.return_preview(&read,&mut preview,&mut cx(usize::MAX)).unwrap());canceled=true;completed=true;break
    }
    for _ in 0..10000 {if numeric.advance_overlap_growth(&read,3,[4;32],&owner,&mut cx(usize::MAX)).unwrap(){break}}
   },_=>{}}
  }
  assert!(completed);if !canceled{
   if case==4 {
    let d=numeric.scan_backing_release_demand().unwrap();assert!(d.release_bytes>0);
    let mut refusal=cx(usize::MAX);refusal.deny=true;assert!(numeric.release_scan_backing(&read,3,[4;32],&owner,&mut refusal).is_err());
    assert!(numeric.release_scan_backing(&read,3,[4;32],&owner,&mut cx(usize::MAX)).is_err());
   } else if case!=1 && case!=5 {loop{let d=numeric.scan_backing_release_demand().unwrap();if d.release_bytes==0{break}let mut short=cx(usize::MAX);short.release=d.release_bytes-1;assert!(!numeric.release_scan_backing(&read,3,[4;32],&owner,&mut short).unwrap());numeric.release_scan_backing(&read,3,[4;32],&owner,&mut cx(usize::MAX)).unwrap();}}
   for _ in 0..100 {if numeric.close_preview_step(&read,&mut cx(usize::MAX)).unwrap(){break}}
   assert!(numeric.return_preview(&read,&mut preview,&mut cx(usize::MAX)).unwrap());
  }
  assert!(preview.as_ref().unwrap().retirement_ready());drop(preview);
 }
 println!("paid source-shaped preview drove actual scan, growth and retirement");
}
'''
fixture=fixture.replace("AUTHORITY",paid["authority"]).replace("BOUNDS",paid["bounds"]).replace("TRANSFER",paid["transfer"].replace("ArrayCreationVacancyCursor::new", "group::vacancy::ArrayCreationVacancyCursor::new")).replace("ADVANCE",advance).replace("CHILD",str(paid["commands"]))
group=scanner["group"]; merge=scanner["merge"]
vacancy=next(root.rglob("🧮️array-groups/🕳️vacancy/🦀️.rs")).read_text()
vacancy=vacancy[vacancy.index("/// 📐️ Validates"):]
growth=next(root.rglob("🗣️vocabulary/📏️overlap/growth.rs")).resolve()
scratch=next(root.rglob("💾️scratch-growth/🦀️.rs")).resolve()
extra=f'extern crate self as semio_s_artifact_stdio_xlsx_base_scratch_growth; #[path="{scratch}"] mod scratch; pub use scratch::{{ScratchGrowth,ScratchGrowthFailure,WorksheetScratchFailure}}; #[path="{growth}"] pub mod growth; use growth::OverlapGrowth;' 
body="\n".join([scanner["head"],support,extra,scanner["names"],scanner["attrs"],scanner["axis"],scanner["range_text"],scanner["overlap"],scanner["placement"],f'#[path = "{scanner["cell_path"]}"] mod worksheet_cells;', "mod group { use super::*; use super::worksheet_cells::{WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus}; mod merges { use super::*;",merge,"} use merges::MergeOverlapCursor; pub mod vacancy { use super::*;",vacancy,"} pub use vacancy::*;",group,"}",content,fixture])
with tempfile.TemporaryDirectory(prefix="paid-scan-",dir=ticket/"🗑️generated") as d:
 source=Path(d)/"law.rs";exe=Path(d)/"law";isolated=Path(d)/"preview.rs"
 import re
 child=paid["commands"].read_text()
 child=re.sub(r'#\[path = "numeric-(?:parser|parser-owner|parser-storage|evaluator|program-ingress|reference)\.rs"\]\npub mod [a-z_]+;\n','',child)
 child=child.replace('pub use semio_s_artifact_stdio_xlsx_base_numeric::lexer;',f'#[path = "{paid["commands"].parent.parent / "🔢️numeric/numeric-lexer.rs"}"] pub mod lexer;')
 child=child.replace('pub use semio_s_artifact_stdio_xlsx_base_numeric::parser;','')
 child=child.replace('#[path = "array-formula-loan.rs"]\npub mod formula_loan;\n','')
 start=child.index("fn paid_anchor_placement<")
 end=child.index("fn pay_formula_return(",start)
 child=child[:start]+child[end:]

 start=child.index("    /// 📏 Quotes the borrowed insertion site")
 end=child.index("    /// 📏 Quotes the next completed-scan backing release",start)
 child=child[:start]+child[end:]
 child=child.replace("recalculation::{ArrayAnchorPlacement, ArrayCreationPreview}", "recalculation::ArrayCreationPreview")
 isolated.write_text(child);source.write_text(body.replace(str(paid["commands"]),str(isolated)))
 subprocess.run([shutil.which("rustc"),"--edition=2021",str(source),"-o",str(exe)],check=True,timeout=30)
 subprocess.run([str(exe)],check=True,timeout=30)
