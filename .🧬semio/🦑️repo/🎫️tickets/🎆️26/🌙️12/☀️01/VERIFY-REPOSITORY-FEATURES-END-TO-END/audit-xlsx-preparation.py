# Actual overall decision and scalar staging, with shaped source authority and framework effects.
from pathlib import Path
import runpy,subprocess,tempfile,shutil
prior=runpy.run_path(str(Path(__file__).parent/"audit-xlsx-authored-decision.py"))
s=prior["s"];s=s[:s.index("fn main(){")]
s=runpy.run_path(str(Path(__file__).parent/"xlsx-preparation-close-shims.py"))["augment"](s)
s=s.replace("pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.work)}","pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.work)}pub fn performed_work(&self)->u128{u128::from(u64::MAX-self.work)}")
s=s.replace("pub mod snapshot{pub enum XlsxCellValue","pub mod snapshot{pub struct XlsxSnapshot{pub root:crate::XmlNode}pub enum XlsxCellValue")
s=s.replace("pub struct XlsxCellVacancyAddress","pub type XlsxWorksheetAddress=Worksheet;pub mod array_groups{#[derive(Clone,Copy)]pub struct OverlapStorage;}pub struct XlsxCellVacancyAddress")
s=s.replace("pub struct ScalarVacancyProof{pub site:ScalarInsertionSite,pub id:u64}","pub struct ScalarVacancyProof{pub site:ScalarInsertionSite,pub id:u64,pub need:bool,pub retiring:bool}")
s=s.replace("pub mod array_anchor_lexemes{","pub mod rectangle_overlap{pub mod growth{pub struct OverlapGrowth;impl OverlapGrowth{pub fn is_complete(&self)->bool{true}pub fn terminal_is_empty(&self)->bool{true}pub fn close_demand(&self)->Result<crate::RetirementDemand,crate::ValueError>{Ok(Default::default())}pub fn close_step(&mut self,_:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<crate::RetainedCloneStep>{crate::RetainedWorkOutcome{result:Ok(crate::RetainedCloneStep::Complete(Default::default())),work:0}}}}}pub mod array_anchor_lexemes{",1)
s+="""
impl RetainedCloneProgress{
 pub fn checked_add(self,other:Self)->Result<Self,ValueError>{Ok(Self{copied_items:self.copied_items.checked_add(other.copied_items).ok_or_else(||ValueError::invariant("overflow"))?,copied_bytes:self.copied_bytes.checked_add(other.copied_bytes).ok_or_else(||ValueError::invariant("overflow"))?,retained_capacity_bytes:self.retained_capacity_bytes.checked_add(other.retained_capacity_bytes).ok_or_else(||ValueError::invariant("overflow"))?,released_bytes:self.released_bytes.checked_add(other.released_bytes).ok_or_else(||ValueError::invariant("overflow"))?})}
 pub fn saturating_add(self,other:Self)->Self{Self{copied_items:self.copied_items.saturating_add(other.copied_items),copied_bytes:self.copied_bytes.saturating_add(other.copied_bytes),retained_capacity_bytes:self.retained_capacity_bytes.saturating_add(other.retained_capacity_bytes),released_bytes:self.released_bytes.saturating_add(other.released_bytes)}}
}

use numeric_selection::ScalarNumericMutationSource;
use xlsx_model::snapshot::XlsxSnapshot;use xlsx_inferences::cell_address::{XlsxWorksheetAddress,array_groups::OverlapStorage};use xlsx_model::vocabulary::rectangle_overlap::growth::OverlapGrowth;
pub enum ScalarVacancyProgress{Progress,NeedStorage(OverlapStorage),Complete(ScalarInsertionSite)}
impl ScalarVacancyProof{
 pub fn new(source:RetainedCloneRef<'_,XmlNode>,_:u32,_:u32)->Result<Self,&'static str>{let XmlNode::Element{children,..}=source.get()else{panic!()};let XmlNode::Element{children,..}=&children[0]else{panic!()};let insertion=if children.is_empty(){WorksheetChildInsertion::Row{sheet_data:0,row:0}}else{WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:0}};Ok(Self{site:ScalarInsertionSite{insertion},id:source.id,need:true,retiring:false})}
 pub fn advance(&mut self,_:RetainedCloneRef<'_,XmlNode>,_:usize)->Result<(usize,ScalarVacancyProgress),&'static str>{if self.need{self.need=false;Ok((1,ScalarVacancyProgress::NeedStorage(OverlapStorage)))}else{Ok((1,ScalarVacancyProgress::Complete(self.site)))}}
 pub fn is_retiring(&self)->bool{self.retiring}pub fn begin_retirement(&mut self){self.retiring=true}pub fn next_release(&self)->(usize,usize){(0,0)}pub fn retirement_ready(&self)->bool{self.retiring}pub fn release_storage(&mut self,_:usize)->usize{0}pub fn take_retirement_diagnostic(&mut self)->Option<&'static str>{None}\n pub fn select_growth(&self,_:OverlapStorage)->Result<OverlapGrowth,ValueError>{Ok(OverlapGrowth)}
 pub fn growth_demand(&self,_:&OverlapGrowth)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
 pub fn advance_growth(&mut self,_:&mut OverlapGrowth,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}}
}
pub struct StoreWorksheetLocation{complete:bool}impl StoreWorksheetLocation{
 pub const ADVANCE_WORK:u64=4;pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:8,depth:1,..Default::default()}}pub fn advance_demand()->RetirementDemand{Self::birth_demand()}
 pub fn receive(_s:RetainedCloneRef<'_,XlsxSnapshot>,_a:RetainedCloneRef<'_,XlsxWorksheetAddress>,out:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();*out=Some(Self{complete:false});RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_bytes:8,..Default::default()})),work:1}}
 pub fn advance(&mut self,_s:RetainedCloneRef<'_,XlsxSnapshot>,_a:RetainedCloneRef<'_,XlsxWorksheetAddress>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(4).unwrap();self.complete=true;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_bytes:8,..Default::default()})),work:4}}
 pub fn retire(out:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();*out=None;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_bytes:8,..Default::default()})),work:1}}\n pub fn is_complete(&self)->bool{self.complete}pub fn sheet_data_index(&self)->Option<usize>{Some(0)}
 pub fn root_demand()->RetirementDemand{RetainedCloneRef::<XlsxSnapshot>::projection_demand::<XmlNode>()}
 pub fn project_root<'a>(&self,s:RetainedCloneRef<'a,XlsxSnapshot>,_:RetainedCloneRef<'_,XlsxWorksheetAddress>,g:Grant,w:u64)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,XmlNode>,RetainedCloneProgress)>>{s.project_paid(0,1,w,g,|v|RetainedWorkOutcome{result:Ok(&v.root),work:1})}
}
#[derive(PartialEq,Eq)]pub enum StoreWorksheetRevisionStage{Complete,Other,CloseRevision,CloseScratchBegin,CloseScratch,ReturnScratch,Closed}
pub struct Turn{pub progress:RetainedCloneProgress}
pub struct StoreWorksheetRevisionController{complete:bool,closing:bool}impl StoreWorksheetRevisionController{
 pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:8,depth:1,..Default::default()}}
 pub fn receive(_s:RetainedCloneRef<'_,XlsxSnapshot>,_a:RetainedCloneRef<'_,XlsxWorksheetAddress>,out:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();*out=Some(Self{complete:false,closing:false});RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_bytes:8,..Default::default()})),work:1}}
 pub fn stage(&self)->StoreWorksheetRevisionStage{if self.closing{return StoreWorksheetRevisionStage::Closed}if self.complete{StoreWorksheetRevisionStage::Complete}else{StoreWorksheetRevisionStage::Other}}pub fn result(&self)->Option<bool>{self.complete.then_some(true)}
 pub fn begin_close_demand()->RetirementDemand{Self::birth_demand()}pub fn begin_close(&mut self,_:RetainedCloneRef<'_,XlsxSnapshot>,_:RetainedCloneRef<'_,XlsxWorksheetAddress>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();self.closing=true;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_bytes:8,..Default::default()})),work:1}}pub fn close(&mut self,_:RetainedCloneRef<'_,XlsxSnapshot>,_:RetainedCloneRef<'_,XlsxWorksheetAddress>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{unreachable!()}pub fn retire(_:RetainedCloneRef<'_,XlsxSnapshot>,_:RetainedCloneRef<'_,XlsxWorksheetAddress>,out:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();*out=None;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_bytes:8,..Default::default()})),work:1}}\n pub fn begin_close_owned(&mut self,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();self.closing=true;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_bytes:8,..Default::default()})),work:1}}
 pub fn close_owned(&mut self,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{unreachable!()}
 pub fn retire_owned(out:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();*out=None;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_bytes:8,..Default::default()})),work:1}}
 pub fn demand(&self,_:usize)->Result<(RetirementDemand,u64),ValueError>{Ok((Self::birth_demand(),1))}
 pub fn advance(&mut self,_:&StoreWorksheetLocation,_s:RetainedCloneRef<'_,XlsxSnapshot>,_a:RetainedCloneRef<'_,XlsxWorksheetAddress>,_:usize,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Turn>{e.performed(1).unwrap();self.complete=true;RetainedWorkOutcome{result:Ok(Turn{progress:RetainedCloneProgress{copied_bytes:8,..Default::default()}}),work:1}}
}
"""
close_source=next(Path("✏️s").rglob("🧳️retained-insert/♻️numeric-close.rs")).read_text().replace("//!","//",1)
s+="\nmod numeric_close {\n"+close_source+"\n}\nuse numeric_close::*;\n"
(Path(__file__).parent/"🗑️generated/preparation-shaped-prefix.rs").write_text(s)
actual=next(Path("✏️s").rglob("🧳️retained-insert/🧳️numeric-preparation.rs")).read_text().replace("//!","//",1)
close_path=next(Path("✏️s").rglob("🧳️retained-insert/🧳️numeric-preparation-close.rs")).resolve()
actual=actual.replace('#[path = "🧳️numeric-preparation-close.rs"]',f'#[path = "{close_path}"]')
actual=actual.replace("RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX }","RetainedCloneGrant { maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX }")
s+="\nmod overall {\n"+actual+"\n}\nuse overall::*;\n"
s+=r"""
fn main(){for missing in [false,true] {
 let row=XmlNode::Element{name:"z:row".into(),attrs:vec![],children:vec![]};let data=XmlNode::Element{name:"z:sheetData".into(),attrs:vec![],children:if missing{vec![]}else{vec![row]}};let snapshot=XlsxSnapshot{root:XmlNode::Element{name:"z:worksheet".into(),attrs:vec![],children:vec![data]}};let issued=RetainedCloneRef{value:&snapshot,id:7};
 let mutation=XlsxMutation::InsertCell(Insert{address:XlsxCellVacancyAddress{row:2,column:1,placement:None,worksheet:xlsx_inferences::cell_address::Worksheet{node_path:vec![0],part_path:"xl/worksheets/sheet1.xml".into()}},value:XlsxCellValue::Number(12.5),node:None});let source=RetainedCloneRef{value:&mutation,id:8};
 let mut owner=None;let mut marker=None;let mut e=effect(&mut marker,true);ScalarNumericPreparation::receive(source,issued,&mut owner,&mut e).unwrap();let mut owner=owner.unwrap();let mut output=None;
 for _ in 0..2000{let(d,w)=owner.next_demand(source,issued,&output).unwrap();if w==0{break}let mut marker=None;let mut denied=effect(&mut marker,false);assert_eq!(owner.advance(source,issued,&mut output,&mut denied).work,0);let mut marker=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes},marker:&mut marker,work:w};let turn=owner.advance(source,issued,&mut output,&mut e);let result=turn.result.unwrap();assert!(result.progress().copied_bytes<=d.copy_bytes);if matches!(result,RetainedCloneStep::Complete(_)){break}}
 assert!(owner.published(&output));let mut custody=None;let mut marker=None;let mut e=effect(&mut marker,true);owner.take_custody(&mut custody,&mut e).unwrap();let mut state=custody.unwrap();let mut decision=state.decision.take().unwrap();let mut returned=None;let mut marker=None;let mut e=effect(&mut marker,true);decision.take_state(&mut returned,&mut e).unwrap();let mut returned=returned.unwrap();let mut stage=None;let mut marker=None;let mut e=effect(&mut marker,true);returned.stage.take_state(&mut stage,&mut e).unwrap();drop(stage);drop(returned);drop(state);assert_eq!(output.unwrap().xml_parts.unwrap().modified[0].id,"xl/worksheets/sheet1.xml");
 }println!("Overall numeric preparation published existing and missing row diffs with growth and exact grants (authority shaped)");
}
"""
with tempfile.TemporaryDirectory(prefix="numeric-preparation-",dir=Path(__file__).parent/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
