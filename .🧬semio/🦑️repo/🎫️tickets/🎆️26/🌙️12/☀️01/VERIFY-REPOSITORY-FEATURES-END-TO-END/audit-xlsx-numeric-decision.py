# Test actual-source ordered numeric decision with shaped effects and workbook oracle.
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile
import json,runpy,tempfile,shutil,subprocess
from openpyxl import Workbook,load_workbook
case=json.loads(next(Path('✏️s').rglob('📋️retained-insert/🔤️.json')).read_text());prior=runpy.run_path(str(Path(__file__).parent/'audit-xlsx-numeric-frontier.py'));s=prior['s'];s=s[:s.index('fn numeric(){')]
s=s.replace('pub struct Worksheet{pub node_path:Vec<usize>}','pub struct Worksheet{pub node_path:Vec<usize>,pub part_path:String}')
xml_diff=""" pub mod diff {use super::snapshot::XmlNode;#[derive(Default)]pub struct XmlDiff{pub root:Option<XmlNodeDiff>}pub struct XmlChildAdded{pub index:usize,pub item:XmlNode}pub struct XmlChildModified{pub index:usize,pub diff:XmlNodeDiff}#[derive(Default)]pub struct XmlChildrenDiff{pub added:Vec<XmlChildAdded>,pub modified:Vec<XmlChildModified>}#[derive(Default)]pub struct XmlAttrAdded{pub name:String,pub value:String}#[derive(Default)]pub struct XmlAttributesDiff{pub order:Vec<String>,pub removed:Vec<String>,pub added:Vec<XmlAttrAdded>,pub modified:Vec<()>}#[derive(Default)]pub struct XmlElementDiff{pub name:Option<String>,pub attributes:Option<XmlAttributesDiff>,pub children:Option<XmlChildrenDiff>}pub enum XmlNodeDiff{Element(XmlElementDiff)}} """
s=s.replace('pub mod schema {pub mod snapshot{', 'pub mod schema {'+xml_diff+' pub mod snapshot{')
model_diff="""pub mod diff {use crate::schema::diff::XmlDiff;#[derive(Default)]pub struct XlsxXmlPartsDelta{pub modified:Vec<XlsxXmlPartModification>}pub struct XlsxXmlPartModification{pub id:String,pub patch:XlsxXmlPartDiff}pub struct XlsxXmlPartDiff{pub content_type:Option<String>,pub document:Option<XmlDiff>}pub struct XlsxDiff{pub opc:Option<()>,pub xml_parts:Option<XlsxXmlPartsDelta>}}"""
s=s.replace('mod xlsx_model{pub mod snapshot{','mod xlsx_model{'+model_diff+' pub mod snapshot{')
s=s.replace('pub struct ScalarVacancyProof{pub site:ScalarInsertionSite,pub id:u64}', 'pub struct ScalarVacancyProof{pub site:ScalarInsertionSite,pub id:u64}')
# Compose the actual row input and backing with the shaped original worksheet and effects.
s=s.replace('mod lexeme {','mod cell_lexeme {').replace('use lexeme::*;','use cell_lexeme::*;')
vocab=next(Path('✏️s').rglob('🗣️vocabulary/array-anchor-input.rs')).parent
lex=(vocab/'array-anchor-lexemes.rs').read_text()
lex=lex[lex.index('pub enum ArrayAnchorXmlName'):]
lex='use std::mem::size_of;use crate::retained_clone::retained_clone_grant_admits;\n'+lex
s=s.replace('pub mod array_anchor_lexemes{','pub mod array_anchor_lexemes{'+lex,1)
s=s.replace('#[derive(Clone,Copy)]pub struct ArrayAnchorCoordinates','#[derive(Clone,Copy,PartialEq,Eq)]pub struct ArrayAnchorCoordinates')
s=s.replace('pub fn reference(&self)->&str{"B2"}','pub fn reference(&self)->&str{"B2"}pub(super) fn decimal_row(&self)->&str{"2"}pub fn range(&self)->&str{"B2"}')
s=s.replace('pub fn step_demand()->RetirementDemand{RetirementDemand{copy_bytes:1','pub fn matches_parent(&self,s:&str)->bool{s.as_ptr() as usize==self.ptr&&s.len()==self.len}pub fn step_demand()->RetirementDemand{RetirementDemand{copy_bytes:1',1)
parts='''pub mod array_anchor {use crate::schema::snapshot::{XmlNode,XmlAttr};pub struct ArrayAnchorParts {pub cell_name:String,pub formula_name:String,pub reference:XmlAttr,pub array_type:XmlAttr,pub array_ref:XmlAttr,pub expression:String,pub cell_attrs:Vec<XmlAttr>,pub formula_attrs:Vec<XmlAttr>,pub formula_children:Vec<XmlNode>,pub cell_children:Vec<XmlNode>}}'''
for module,file in [('array_anchor_backing','array-anchor-backing.rs'),('array_anchor_input','array-anchor-input.rs')]:
 parts+='\npub mod '+module+' {\n'+(vocab/file).read_text().replace('//!','//',1)+'\n}\n'
s=s.replace('pub mod array_anchor_lexemes{',parts+'pub mod array_anchor_lexemes{',1)
s+="""
pub type RetainedCloneGrant=Grant;pub struct RetainedWorkOutcome<T>{pub result:Result<T,ValueError>,pub work:u128}
impl<'a,T> retained_clone::RetainedCloneRef<'a,T>{pub fn projection_work_demand(w:u64)->Result<u64,ValueError>{Ok(w+5)}pub fn projection_demand<U:'a>()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<retained_clone::RetainedCloneRef<'a,U>>(),depth:1,..Default::default()}}pub fn project<U,F>(self,_:usize,f:F)->retained_clone::RetainedCloneRef<'a,U> where F:for<'b>FnOnce(&'b T)->&'b U{retained_clone::RetainedCloneRef{value:f(self.value),id:self.id}}pub fn project_paid<U,F>(self,_:usize,w:u64,max:u64,g:Grant,f:F)->RetainedWorkOutcome<Option<(retained_clone::RetainedCloneRef<'a,U>,RetainedCloneProgress)>>where F:FnOnce(&'a T)->RetainedWorkOutcome<&'a U>{let q=Self::projection_demand::<U>();if max<w+5||g.maximum_copy_bytes<q.copy_bytes{return RetainedWorkOutcome{result:Ok(None),work:0}}let result=f(self.value);match result.result{Ok(v)=>RetainedWorkOutcome{result:Ok(Some((retained_clone::RetainedCloneRef{value:v,id:self.id},RetainedCloneProgress{copied_bytes:q.copy_bytes,..Default::default()}))),work:result.work+5},Err(e)=>RetainedWorkOutcome{result:Err(e),work:result.work}}}}
"""
r=next(Path('✏️s').rglob('🧳️retained-insert/🧩️typed-diff/🦀️.rs')).parent.parent
row_source=(r/'🧱️row-source/🦀️.rs').read_text().replace('//!','//',1);s+='\nmod row_source {\n'+row_source+'\n}\nuse row_source::*;\n'
for name,file in [('successor_patch','🧷️successor-patch.rs'),('typed_diff','🧩️typed-diff/🦀️.rs'),('diff_backing','💾️diff-backing/🦀️.rs'),('numeric_decision','📤️numeric-decision/🦀️.rs')]: s+='\nmod '+name+' {\n'+(r/file).read_text().replace('//!','//',1)+'\n}\nuse '+name+'::*;\n'
s+="""
fn main(){use schema::snapshot::XmlAttr;for style in [None,Some(false),Some(true)]{let compound=style.is_some();let mut attrs=Vec::new();if style==Some(true){attrs.push(XmlAttr{name:"s".into(),value:"0".into()});}attrs.push(XmlAttr{name:"r".into(),value:"C2".into()});let sibling=XmlNode::Element{name:"z:c".into(),attrs,children:Vec::new()};let row=XmlNode::Element{name:"z:row".into(),attrs:vec![],children:if compound{vec![sibling]}else{Vec::new()}};let data=XmlNode::Element{name:"z:sheetData".into(),attrs:vec![],children:vec![row]};let root=XmlNode::Element{name:"z:worksheet".into(),attrs:vec![],children:vec![data]};let source=RetainedCloneRef{value:&root,id:7};let address=xlsx_inferences::cell_address::XlsxCellVacancyAddress{row:2,column:1,placement:None,worksheet:xlsx_inferences::cell_address::Worksheet{node_path:vec![0],part_path:"xl/worksheets/sheet1.xml".into()}};let addr=RetainedCloneRef{value:&address,id:8};let original=xlsx_model::snapshot::XlsxCellValue::Number(12.5);let number=RetainedCloneRef{value:&original,id:8};let proof=ScalarVacancyProof{site:ScalarInsertionSite{insertion:WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:0}},id:7};let mut binding=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=ScalarAddressBinding::receive(&proof,source,addr,&mut binding,&mut e).unwrap();let binding=binding.unwrap();let binding=if compound{shaped_unanchor(binding,0)}else{binding};let mut stage=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=ScalarNumericStage::receive(binding,source,addr,number,&mut stage,&mut e).unwrap();let mut path=Some("xl/worksheets/sheet1.xml".into());let mut decision=None;let mut marker=None;let mut denied=effect(&mut marker,false);let _=ScalarNumericDecision::receive(&proof,binding,source,addr,number,&mut stage,&mut path,&mut decision,&mut denied).unwrap();assert!(stage.is_some()&&path.is_some()&&decision.is_none());let mut marker=None;let mut e=effect(&mut marker,true);let _=ScalarNumericDecision::receive(&proof,binding,source,addr,number,&mut stage,&mut path,&mut decision,&mut e).unwrap();let mut decision=decision.unwrap();let mut output=None;let mut complete=false;for _ in 0..2000{let mut marker=None;let mut e=effect(&mut marker,true);if matches!(decision.advance(&proof,source,addr,number,&mut output,&mut e).unwrap(),RetainedCloneStep::Complete(_)){complete=true;break}}assert!(complete);let mut returned=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=decision.take_state(&mut returned,&mut e).unwrap();let mut returned=returned.unwrap();let mut stage_state=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=returned.stage.take_state(&mut stage_state,&mut e).unwrap();drop(stage_state);drop(returned);let diff=output.unwrap();let part=diff.xml_parts.unwrap().modified.pop().unwrap();assert_eq!(part.id,"xl/worksheets/sheet1.xml");let schema::diff::XmlNodeDiff::Element(root)=part.patch.document.unwrap().root.unwrap();let mut a=root.children.unwrap().modified;let data=a.pop().unwrap();let schema::diff::XmlNodeDiff::Element(data)=data.diff;let mut a=data.children.unwrap().modified;let row=a.pop().unwrap();let schema::diff::XmlNodeDiff::Element(row)=row.diff;let children=row.children.unwrap();
if compound {
 let [edit]=children.modified.as_slice() else{panic!("missing successor patch")};assert_eq!(edit.index,0);
 let schema::diff::XmlNodeDiff::Element(successor)=&edit.diff;
 let patch=successor.attributes.as_ref().unwrap();
 if style==Some(true){assert_eq!(patch.order, ["s"]);}else{assert!(patch.order.is_empty());}assert_eq!(patch.removed,["r"]);assert!(patch.added.is_empty());
}else{assert!(children.modified.is_empty());}
let mut a=children.added;let item=a.pop().unwrap().item;let XmlNode::Element{name,attrs,children}=item else{panic!()};let XmlNode::Element{name:v,children:body,..}=&children[0]else{panic!()};let XmlNode::Text{text}=&body[0]else{panic!()};println!("<{name} xmlns:z='http://schemas.openxmlformats.org/spreadsheetml/2006/main' {}='{}'><{v}>{text}</{v}></{name}>",attrs[0].name,attrs[0].value);}}
"""
with tempfile.TemporaryDirectory(prefix='numeric-decision-',dir=Path(__file__).parent/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);xml=subprocess.check_output([str(exe)],text=True,timeout=30).strip()
lines=xml.splitlines();assert len(lines)==3 and len(set(lines))==1;xml=lines[0]
b=Workbook();b.active[case['reference']]=1;old=BytesIO();b.save(old);out=BytesIO()
with ZipFile(old) as src, ZipFile(out,'w') as dst:
 for name in src.namelist():
  data=src.read(name)
  if name=='xl/worksheets/sheet1.xml': target=b'<c r="B2" t="n"><v>1</v></c>';assert target in data;data=data.replace(target,xml.encode())
  dst.writestr(name,data)
assert load_workbook(out).active[case['reference']].value==case['value']
print('Ordered paid numeric staging, permit and sparse decision passed OpenPyXL XML check')
