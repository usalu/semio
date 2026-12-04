# Test actual-source numeric XML assembly with shaped issued source and independent workbook reader.
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile
import json,runpy,tempfile,subprocess,shutil
from openpyxl import Workbook,load_workbook
case=json.loads(next(Path('✏️s').rglob('📋️retained-insert/⚒️.json')).read_text());prior=runpy.run_path(str(Path(__file__).parent/'audit-xlsx-diff-backing.py'));mock=prior['mock'].replace('#[derive(Default)]pub struct RetainedCloneProgress','#[derive(Clone,Copy,Default)]pub struct RetainedCloneProgress')
r=next(Path('✏️s').rglob('🧳️retained-insert/🧭️scalar-address/🦀️.rs')).parent.parent
address=(r/'🧭️scalar-address/🦀️.rs').read_text().replace('//!','//',1);
start=address.index('    /// 🧷 Binds an unanchor')
end=address.index('    /// 📍 Reports the proved unanchor',start)
address=(address[:start]+address[end:]).split('/// 🚦 Reports bounded successor',1)[0].replace('OriginalSourceTurnIssuerIdentity, ','')
address+='\npub fn shaped_unanchor(mut binding:ScalarAddressBinding,index:usize)->ScalarAddressBinding{binding.unanchor=Some(index);binding}\n'
cell=(r/'🔢️numeric-cell/🦀️.rs').read_text().replace('//!','//',1)
s="""extern crate self as semio_framework_value;extern crate self as semio_s_artifact_stdio_xml;
"""+mock+"""
pub mod retained_clone {use crate::{Grant,RetirementDemand};pub fn retained_clone_grant_admits(g:Grant,d:RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes}pub struct RetainedCloneRef<'a,T>{pub value:&'a T,pub id:u64}impl<'a,T> Copy for RetainedCloneRef<'a,T>{}impl<'a,T> Clone for RetainedCloneRef<'a,T>{fn clone(&self)->Self{*self}}impl<'a,T> RetainedCloneRef<'a,T>{pub fn get(self)->&'a T{self.value}pub fn reference_identity(self)->(u64,usize,usize,usize){(self.id,0,0,0)}}}
pub mod schema {pub mod snapshot{#[derive(Debug)]pub struct XmlAttr{pub name:String,pub value:String}#[derive(Debug)]pub enum XmlNode{Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},Text{text:String}}}}
mod xlsx_model{pub mod vocabulary{pub mod revision{#[derive(Clone,Copy)]pub enum WorksheetChildInsertion{Row{sheet_data:usize,row:usize},Cell{sheet_data:usize,row:usize,cell:usize}}}}}
mod xlsx_inferences{pub mod cell_address{pub struct Placement{pub index:usize,pub unanchor_next:bool}pub struct Worksheet{pub node_path:Vec<usize>}pub struct XlsxCellVacancyAddress{pub row:u32,pub column:u32,pub placement:Option<Placement>,pub worksheet:Worksheet}}}
use retained_clone::RetainedCloneRef;use schema::snapshot::XmlNode;use xlsx_model::vocabulary::revision::WorksheetChildInsertion;
#[derive(Clone,Copy)]pub struct ScalarInsertionSite{pub insertion:WorksheetChildInsertion}pub struct ScalarVacancyProof{pub site:ScalarInsertionSite,pub id:u64}impl ScalarVacancyProof{pub fn verified_site(&self,s:RetainedCloneRef<'_,XmlNode>)->Result<ScalarInsertionSite,&'static str>{if s.id!=self.id{Err("changed")}else{Ok(self.site)}}pub fn target(&self)->(u32,u32){(2,1)}}
mod address {
"""+address+"""
}
use address::*;mod cell {
"""+cell+"""
}
use cell::*;
fn effect<'a>(marker:&'a mut Option<usize>,paid:bool)->RetainedAllocationEffect<'a>{RetainedAllocationEffect{grant:Grant{maximum_copy_bytes:if paid{usize::MAX}else{0},maximum_capacity_bytes:if paid{usize::MAX}else{0},maximum_release_bytes:if paid{usize::MAX}else{0}},marker,work:if paid{1024}else{0}}}
fn main(){let root=XmlNode::Text{text:"root".into()};let source=RetainedCloneRef{value:&root,id:7};let value=xlsx_inferences::cell_address::XlsxCellVacancyAddress{row:2,column:1,placement:None,worksheet:xlsx_inferences::cell_address::Worksheet{node_path:vec![0]}};let addr=RetainedCloneRef{value:&value,id:8};let proof=ScalarVacancyProof{site:ScalarInsertionSite{insertion:WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:0}},id:7};let mut binding=None;let mut marker=None;let mut denied=effect(&mut marker,false);let _=ScalarAddressBinding::receive(&proof,source,addr,&mut binding,&mut denied).unwrap();assert!(binding.is_none());let mut paid=effect(&mut marker,true);let _=ScalarAddressBinding::receive(&proof,source,addr,&mut binding,&mut paid).unwrap();let binding=binding.unwrap();assert!(binding.site(source,RetainedCloneRef{value:&value,id:9}).is_none());for (row,path,placement) in [(3,vec![0],None),(2,vec![1],None),(2,vec![0],Some(xlsx_inferences::cell_address::Placement{index:1,unanchor_next:false}))] {let bad=xlsx_inferences::cell_address::XlsxCellVacancyAddress{row,column:1,placement,worksheet:xlsx_inferences::cell_address::Worksheet{node_path:path}};let mut result=None;let mut marker=None;let mut paid=effect(&mut marker,true);assert!(ScalarAddressBinding::receive(&proof,source,RetainedCloneRef{value:&bad,id:10},&mut result,&mut paid).is_err());assert!(result.is_none());}
 let mut parts=ScalarNumericCellParts{cell_name:Some("c".into()),value_name:Some("v".into()),reference_name:Some("r".into()),reference:Some("B2".into()),numeric_text:Some("12.5".into()),cell_type:[None,None],cell_attrs:Vec::with_capacity(1),cell_children:Vec::with_capacity(1),value_children:Vec::with_capacity(1)};let mut output=None;let mut marker=None;let mut denied=effect(&mut marker,false);let _=assemble_scalar_numeric_cell(&binding,source,addr,&mut parts,&mut output,&mut denied).unwrap();assert!(output.is_none()&&parts.numeric_text.is_some());let mut paid=effect(&mut marker,true);let _=assemble_scalar_numeric_cell(&binding,source,addr,&mut parts,&mut output,&mut paid).unwrap();let XmlNode::Element{name,attrs,children}=output.unwrap() else{panic!()};let XmlNode::Element{name:v,children:body,..}=&children[0]else{panic!()};let XmlNode::Text{text}=&body[0]else{panic!()};assert_eq!(attrs[0].name,"r");println!("<{name} r='{}'><{v}>{text}</{v}></{name}>",attrs[0].value);}
"""
with tempfile.TemporaryDirectory(prefix='numeric-cell-',dir=Path(__file__).parent/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);xml=subprocess.check_output([str(exe)],text=True,timeout=30).strip()
assert case=={'row':2,'column':1,'sheetData':0,'value':12.5,'reference':'B2'}
b=Workbook();b.active[case['reference']]=1;original=BytesIO();b.save(original);out=BytesIO()
with ZipFile(original) as src, ZipFile(out,'w') as dst:
 for name in src.namelist():
  data=src.read(name)
  if name=='xl/worksheets/sheet1.xml':
   old=b'<c r="B2" t="n"><v>1</v></c>';assert old in data;data=data.replace(old,xml.encode())
  dst.writestr(name,data)
assert load_workbook(out).active[case['reference']].value==case['value']
print('Paid source-bound numeric cell XML and OpenPyXL read passed')
