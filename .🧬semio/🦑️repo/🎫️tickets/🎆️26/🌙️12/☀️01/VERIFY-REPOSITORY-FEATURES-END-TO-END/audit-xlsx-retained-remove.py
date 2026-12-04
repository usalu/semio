"""🧪 Source-bound numeric RemoveCell structural proof with independent XML/workbook checks."""
from pathlib import Path
import runpy,tempfile,subprocess,shutil,json
from xml.dom import minidom
from io import BytesIO
from openpyxl import Workbook,load_workbook
ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/'audit-xlsx-store-cell-source.py'))
s=prior["s"];s=s[:s.index('use source::{')]
s=s.replace('pub use crate::XmlNode;','pub use crate::{XmlNode,XmlAttr};')
s=s.replace('pub struct RetirementDemand{copy_bytes:usize,depth:usize}','pub struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}')
s=s.replace('RetirementDemand{copy_bytes:std::mem::size_of::<RetainedCloneRef<\'a,U>>(),depth:1}','RetirementDemand{copy_bytes:std::mem::size_of::<RetainedCloneRef<\'a,U>>(),depth:1,..Default::default()}')
s=s.replace('pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}','pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}')
s=s.replace('RetainedCloneProgress{copied_items:0,copied_bytes:demand.copy_bytes}','RetainedCloneProgress{copied_items:0,copied_bytes:demand.copy_bytes,..Default::default()}')
s=s.replace('pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}','pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}impl RetainedCloneStep{pub fn progress(&self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>*p}}}')
growth=r"""
pub mod rectangle_overlap{pub mod growth{use crate::*;pub struct OverlapGrowth;impl OverlapGrowth{pub fn is_complete(&self)->bool{true}pub fn terminal_is_empty(&self)->bool{true}pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(Default::default())}pub fn close_step(&mut self,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}}}}}
pub mod array_anchor_lexemes{#[derive(Clone,Copy,PartialEq,Eq)]pub struct ArrayAnchorCoordinates(u32);impl ArrayAnchorCoordinates{pub fn new(_:u32,column:u32,_:u32,_:u32)->Result<Self,&'static str>{Ok(Self(column))}pub fn reference(&self)->&str{if self.0==1{"B2"}else{"C2"}}}}
"""
s=s.replace('pub mod vocabulary {','pub mod vocabulary {'+growth,1)
s=s.replace('pub mod revision { pub use crate::{MaterializedRevisionView, RevisionAddressCursor, RevisionHashStream, RevisionTreeFrame, RevisionTreeStatus}; }','pub mod revision { pub use crate::{MaterializedRevisionView, RevisionAddressCursor, RevisionHashStream, RevisionTreeFrame, RevisionTreeStatus}; #[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum WorksheetChildRemoval{Row{sheet_data:usize,row:usize},Cell{sheet_data:usize,row:usize,cell:usize}} }',1)
array_stub=r"""
pub mod array_groups{
 use crate::*;use crate::model::vocabulary::rectangle_overlap::growth::OverlapGrowth;
 #[derive(Clone,Copy)]pub struct OverlapStorage;
 pub enum ArrayGroupStatus{Progress,NeedBudget(usize),NeedStorage(OverlapStorage),Complete}
 pub struct ArrayCreationVacancyCursor{done:bool,retiring:bool,grew:bool}
 impl ArrayCreationVacancyCursor{
  pub fn new(_:(u32,u32,u32,u32))->Self{Self{done:false,retiring:false,grew:false}}
  pub fn advance_membership(&mut self,root:&XmlNode,_:usize)->Result<(usize,ArrayGroupStatus),&'static str>{if !self.grew{self.grew=true;return Ok((1,ArrayGroupStatus::NeedStorage(OverlapStorage)))}self.done=matches!(root,XmlNode::Element{attrs,..} if attrs.iter().any(|a|a.name=="force-array"));Ok((1,ArrayGroupStatus::Complete))}
  pub fn membership(&self)->Option<bool>{Some(self.done)}
  pub fn select_growth(&self,_:OverlapStorage)->Result<OverlapGrowth,ValueError>{Ok(OverlapGrowth)}
  pub fn growth_demand(&self,_:&OverlapGrowth)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:1,depth:1,..Default::default()})}
  pub fn advance_growth(&mut self,_:&mut OverlapGrowth,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{e.performed(1).unwrap();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_bytes:1,..Default::default()})),work:1}}
  pub fn begin_retirement(&mut self){self.retiring=true}pub fn next_release_bytes(&self)->usize{0}pub fn next_release_copy_bytes(&self)->usize{0}pub fn release_storage(&mut self,_:usize)->usize{0}pub fn take_retirement_diagnostic(&mut self)->Option<&'static str>{None}pub fn retirement_ready(&self)->bool{self.retiring}
 }
}
"""
s=s.replace('pub mod cell_address {','pub mod cell_address {'+array_stub,1)
source=next(Path('✏️s').rglob('↩️retained-inverse/remove-numeric.rs')).read_text().replace('//!','//',1)
source=source.replace('RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX }','RetainedCloneGrant { copy: usize::MAX, depth: usize::MAX }')
s+='\nuse source::{StoreCellSource,StoreCellSource as Cursor,StoreCellSourceStatus as Status};\nmod remove {\n'+source+'\n}\nuse remove::*;\n'
cases=json.loads((ticket/'xlsx-retained-remove-cases.json').read_text())
ns='http://schemas.openxmlformats.org/spreadsheetml/2006/main'
checks=[]
for item in cases:
 xml=item['xml'].replace('$NS',ns)
 doc=minidom.parseString(xml).documentElement;path=item.get('path',[0,0,0]);revision=prior['oracle']['revision'](doc,path)
 value=item.get('value',12.5)
 typed=f'NumericRemovalValue::Boolean({str(value).lower()})' if isinstance(value,bool) else f'NumericRemovalValue::Number({value}_f64.to_bits())'
 anchor = f'Some(({item["anchor"][0]},{json.dumps(item["anchor"][1])}))' if 'anchor' in item else 'None'
 check=f"check({prior['oracle']['rust'](doc)},{json.dumps(revision)},&{path!r},{str(item['keep_row']).lower()},{json.dumps(item['status'])},{json.dumps(item.get('removal',''))},{typed},{anchor});"
 checks.append(check)
law=r"""
fn element(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(name,value)|XmlAttr{name:(*name).into(),value:(*value).into()}).collect(),children}}
struct Remove{address:XlsxWorksheetAddress,keep_row:bool}impl NumericRemoveMutationSource for Remove{fn remove_cell_fields(&self)->(&XlsxWorksheetAddress,bool){(&self.address,self.keep_row)}}
fn check(root:XmlNode,revision:&str,path:&[usize],keep_row:bool,expected:&str,removal:&str,typed:NumericRemovalValue,expected_anchor:Option<(usize,&str)>){
 let snapshot=XlsxSnapshot{xml_parts:vec![XmlPart{path:"xl/worksheets/sheet1.xml".into(),document:XmlDocument{root:Some(root)}}]};
 let original=Remove{address:XlsxWorksheetAddress{part_path:"xl/worksheets/sheet1.xml".into(),local_name:"c".into(),namespace_uri:SPREADSHEETML_NAMESPACES[0].into(),node_path:path.to_vec(),revision:revision.into()},keep_row};
 let issued=RetainedCloneRef{value:&snapshot,identity:(7,0,0,0)};let source=RetainedCloneRef{value:&original,identity:(8,0,0,0)};let address=source.project(0,|v|&v.address);
 let mut location=None;Cursor::receive(issued,address,&mut location,&mut effect(Cursor::receive_demand().copy_bytes,1)).unwrap();let mut location=location.unwrap();
 for _ in 0..30000{let d=Cursor::advance_demand(126).unwrap();let turn=location.advance(issued,address,128,&mut effect(d.copy_bytes,128)).result.unwrap();match turn.status{Status::Progress=>{},Status::Accepted=>break,other=>panic!("source {:?}",other)}}
 let root=location.project_root(issued,address,effect(usize::MAX,100).grant(),100).result.unwrap().unwrap().0;
 let node=location.project_node(issued,address,effect(usize::MAX,100).grant(),100).result.unwrap().unwrap().0;
 let mut slot=None;let mut denied=effect(NumericRemoveProof::receive_demand().copy_bytes,0);NumericRemoveProof::receive(source,&location,issued,address,root,node,&mut slot,&mut denied).unwrap();assert!(slot.is_none());
 NumericRemoveProof::receive(source,&location,issued,address,root,node,&mut slot,&mut effect(NumericRemoveProof::receive_demand().copy_bytes,32)).unwrap();let mut proof=slot.unwrap();
 let alien=RetainedCloneRef{value:&original,identity:(99,0,0,0)};assert!(proof.advance(alien,address,root,node,1024,&mut effect(usize::MAX,1032)).result.is_err());
 let mut actual=None;for _ in 0..50000{
  let(d,w)=proof.next_demand(1024).unwrap();let mut denied=effect(d.copy_bytes.saturating_sub(1),w);assert_eq!(proof.advance(source,address,root,node,1024,&mut denied).work,0);
  let mut paid=effect(d.copy_bytes,w);let result=proof.advance(source,address,root,node,1024,&mut paid);assert!(result.work<=w as u128);let turn=result.result.unwrap();assert!(turn.progress.copied_bytes<=d.copy_bytes);
  match turn.status{NumericRemoveStatus::Progress=>{},NumericRemoveStatus::NeedWork(n)=>panic!("unexpected work {}",n),NumericRemoveStatus::Ready=>{actual=Some("ready");break},NumericRemoveStatus::UnsupportedShape=>{actual=Some("shape");break},NumericRemoveStatus::UnsupportedArray=>{actual=Some("array");break}}
 }
 assert_eq!(actual,Some(expected));if expected=="ready"{let site=proof.site(source,address,root,node).unwrap();assert_eq!((site.row,site.column,site.value),(2,1,typed));assert_eq!(site.anchor.as_ref().map(|anchor|(anchor.index,anchor.reference())),expected_anchor);use model::vocabulary::revision::WorksheetChildRemoval as R;assert_eq!(if matches!(site.removal,R::Row{..}){"row"}else{"cell"},removal);}else{assert!(proof.site(source,address,root,node).is_none());}
 let mut denied=effect(0,0);proof.begin_close(&mut denied).unwrap();proof.begin_close(&mut effect(usize::MAX,1)).unwrap();for _ in 0..20{let d=proof.close_demand().unwrap();let step=proof.close(&mut effect(d.copy_bytes,1)).result.unwrap();if matches!(step,RetainedCloneStep::Complete(_)){break}}
 assert!(proof.terminal_is_empty());let mut slot=Some(proof);let d=NumericRemoveProof::receive_demand();NumericRemoveProof::retire(&mut slot,&mut effect(d.copy_bytes,0)).unwrap();assert!(slot.is_some());NumericRemoveProof::retire(&mut slot,&mut effect(d.copy_bytes,1)).unwrap();assert!(slot.is_none());
}
fn main(){CASES println!("Numeric remove structure matched independent cases");}
"""
s+=law.replace('CASES',''.join(checks))
with tempfile.TemporaryDirectory(prefix='numeric-remove-',dir=ticket/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
b=Workbook();b.active['B2']=12.5;out=BytesIO();b.save(out);assert load_workbook(out).active['B2'].value==12.5
print("OpenPyXL confirms canonical numeric cell")
