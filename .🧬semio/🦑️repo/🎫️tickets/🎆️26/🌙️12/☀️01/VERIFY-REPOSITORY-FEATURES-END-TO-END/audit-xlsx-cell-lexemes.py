# Test source-bound XML lexemes and independent prefixed numeric cell XML.
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile
import json,runpy,tempfile,shutil,subprocess
from openpyxl import Workbook,load_workbook
case=json.loads(next(Path('✏️s').rglob('📋️retained-insert/🔤️.json')).read_text());prior=runpy.run_path(str(Path(__file__).parent/'audit-xlsx-numeric-cell.py'));s=prior['s'];s=s[:s.index('fn main(){')]
s=s.replace('#[derive(Clone,Copy)]pub struct ScalarInsertionSite','#[derive(Clone,Copy,PartialEq,Eq)]pub struct ScalarInsertionSite').replace('#[derive(Clone,Copy)]pub enum WorksheetChildInsertion','#[derive(Clone,Copy,PartialEq,Eq)]pub enum WorksheetChildInsertion')
s=s.replace('pub enum RetainedCloneStep{Complete(RetainedCloneProgress),Progress(RetainedCloneProgress)}','pub enum RetainedCloneStep{Complete(RetainedCloneProgress),Progress(RetainedCloneProgress)}impl RetainedCloneStep{pub fn progress(&self)->RetainedCloneProgress{match self{Self::Complete(p)|Self::Progress(p)=>*p}}}')
extra="""
pub mod array_anchor_lexemes{
 use crate::{RetainedAllocationEffect,RetainedCloneStep,RetainedCloneProgress,RetirementDemand,ValueError};
 #[derive(Clone,Copy)]pub struct ArrayAnchorCoordinates{pub row:u32,pub col:u32}impl ArrayAnchorCoordinates{pub fn new(a:u32,b:u32,_:u32,_:u32)->Result<Self,&'static str>{if(a,b)!=(2,1){return Err("bounds")}Ok(Self{row:a,col:b})}pub fn reference(&self)->&str{"B2"}}
 pub struct ArrayAnchorNameCursor{ptr:usize,len:usize,complete:bool}impl ArrayAnchorNameCursor{pub fn new(s:&str)->Self{Self{ptr:s.as_ptr()as usize,len:s.len(),complete:false}}pub fn step_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1,..Default::default()}}pub fn advance(&mut self,s:&str,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{if s.as_ptr()as usize!=self.ptr||s.len()!=self.len{return Err(ValueError::invariant("changed"))}if e.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(Default::default()))}e.performed(1)?;self.complete=true;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}))}pub fn prefix<'a>(&self,s:&'a str)->Option<&'a str>{if !self.complete||s.as_ptr()as usize!=self.ptr||s.len()!=self.len{return None}let (p,l)=s.split_once(':').unwrap_or(("",s));if l=="row"||l=="sheetData"{Some(p)}else{None}}}
}
"""
s=s.replace('mod xlsx_model{pub mod vocabulary{','mod xlsx_model{pub mod vocabulary{'+extra)
actual=next(Path('✏️s').rglob('🧳️retained-insert/🔤️cell-lexeme/🦀️.rs')).read_text().replace('//!','//',1)
s+='\nmod lexeme {\n'+actual+'\n}\nuse lexeme::*;\n'
s+="""
fn main(){let row=XmlNode::Element{name:"z:row".into(),attrs:vec![],children:vec![]};let data=XmlNode::Element{name:"z:sheetData".into(),attrs:vec![],children:vec![row]};let root=XmlNode::Element{name:"z:worksheet".into(),attrs:vec![],children:vec![data]};let source=RetainedCloneRef{value:&root,id:7};let value=xlsx_inferences::cell_address::XlsxCellVacancyAddress{row:2,column:1,placement:None,worksheet:xlsx_inferences::cell_address::Worksheet{node_path:vec![0]}};let addr=RetainedCloneRef{value:&value,id:8};let proof=ScalarVacancyProof{site:ScalarInsertionSite{insertion:WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:0}},id:7};let mut binding=None;let mut marker=None;let mut paid=effect(&mut marker,true);let _=ScalarAddressBinding::receive(&proof,source,addr,&mut binding,&mut paid).unwrap();let binding=binding.unwrap();for kind in [ScalarCellLexemeKind::CellName,ScalarCellLexemeKind::ValueName,ScalarCellLexemeKind::ReferenceName,ScalarCellLexemeKind::Reference]{let mut owner=None;let mut marker=None;let mut denied=effect(&mut marker,false);let _=ScalarCellLexeme::receive(&binding,source,addr,kind,&mut owner,&mut denied).unwrap();assert!(owner.is_none());let mut paid=effect(&mut marker,true);let _=ScalarCellLexeme::receive(&binding,source,addr,kind,&mut owner,&mut paid).unwrap();let mut owner=owner.unwrap();assert!(owner.next_demand(&binding,source,RetainedCloneRef{value:&value,id:9}).is_err());while owner.next_demand(&binding,source,addr).unwrap().is_some(){let mut marker=None;let mut paid=effect(&mut marker,true);let _=owner.advance(&binding,source,addr,&mut paid).unwrap();}let mut out=None;let mut marker=None;let mut paid=effect(&mut marker,true);let _=owner.take(&binding,source,addr,&mut out,&mut paid).unwrap();println!("{}",out.unwrap());}}
"""
with tempfile.TemporaryDirectory(prefix='cell-lexeme-',dir=Path(__file__).parent/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);names=subprocess.check_output([str(exe)],text=True,timeout=30).splitlines()
assert names==[case['prefix']+':c',case['prefix']+':v','r',case['reference']]
b=Workbook();b.active[case['reference']]=1;old=BytesIO();b.save(old);out=BytesIO();element=f"<{names[0]} xmlns:z='http://schemas.openxmlformats.org/spreadsheetml/2006/main' {names[2]}='{names[3]}'><{names[1]}>{case['value']}</{names[1]}></{names[0]}>".encode()
with ZipFile(old) as src, ZipFile(out,'w') as dst:
 for name in src.namelist():
  data=src.read(name)
  if name=='xl/worksheets/sheet1.xml': target=b'<c r="B2" t="n"><v>1</v></c>';assert target in data;data=data.replace(target,element)
  dst.writestr(name,data)
assert load_workbook(out).active[case['reference']].value==case['value']
print('Paid source-bound cell lexemes and prefixed XML OpenPyXL read passed')
