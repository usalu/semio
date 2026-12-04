# Test actual-source missing-row binding for the existing paid row producer.
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile
import runpy,tempfile,shutil,subprocess
from openpyxl import Workbook
prior=runpy.run_path(str(Path(__file__).parent/'audit-xlsx-cell-lexemes.py'));s=prior['s'];s=s[:s.index('fn main(){')];s=s.replace('mod lexeme {','mod cell_lexeme {').replace('use lexeme::*;','use cell_lexeme::*;')
actual=next(Path('✏️s').rglob('🧳️retained-insert/🧱️row-source/🦀️.rs')).read_text().replace('//!','//',1)
s+='\nmod row_source {\n'+actual+'\n}\nuse row_source::*;\n'
s+="""
fn main(){let data=XmlNode::Element{name:"z:sheetData".into(),attrs:vec![],children:vec![]};let root=XmlNode::Element{name:"z:worksheet".into(),attrs:vec![],children:vec![data]};let source=RetainedCloneRef{value:&root,id:7};let value=xlsx_inferences::cell_address::XlsxCellVacancyAddress{row:2,column:1,placement:None,worksheet:xlsx_inferences::cell_address::Worksheet{node_path:vec![0]}};let addr=RetainedCloneRef{value:&value,id:8};let proof=ScalarVacancyProof{site:ScalarInsertionSite{insertion:WorksheetChildInsertion::Row{sheet_data:0,row:0}},id:7};let mut binding=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=ScalarAddressBinding::receive(&proof,source,addr,&mut binding,&mut e).unwrap();let binding=binding.unwrap();let mut row=None;let mut marker=None;let mut denied=effect(&mut marker,false);let _=ScalarRowSource::receive(&binding,source,addr,&mut row,&mut denied).unwrap();assert!(row.is_none());let mut paid=effect(&mut marker,true);let _=ScalarRowSource::receive(&binding,source,addr,&mut row,&mut paid).unwrap();let row=row.unwrap();let (parent,coordinate)=row.inputs(&binding,source,addr).unwrap();assert_eq!(parent,"z:sheetData");assert_eq!(coordinate.reference(),"B2");assert!(row.inputs(&binding,source,RetainedCloneRef{value:&value,id:9}).is_err());let mut staged_row=Some(XmlNode::Element{name:"z:row".into(),attrs:vec![],children:Vec::with_capacity(1)});let mut cell=Some(XmlNode::Text{text:"cell".into()});let mut marker=None;let mut denied=effect(&mut marker,false);let _=attach_scalar_row_cell(&row,&binding,source,addr,&mut staged_row,&mut cell,&mut denied).unwrap();assert!(cell.is_some());let mut paid=effect(&mut marker,true);let _=attach_scalar_row_cell(&row,&binding,source,addr,&mut staged_row,&mut cell,&mut paid).unwrap();assert!(cell.is_none());let Some(XmlNode::Element{children,..})=staged_row else{panic!()};assert_eq!(children.len(),1);}
"""
with tempfile.TemporaryDirectory(prefix='row-source-',dir=Path(__file__).parent/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
b=Workbook();b.active['B2']=12.5;out=BytesIO();b.save(out)
with ZipFile(out) as z:assert b'<row r="2">' in z.read('xl/worksheets/sheet1.xml')
print('Paid missing-row source binding and OpenPyXL row fixture passed')
