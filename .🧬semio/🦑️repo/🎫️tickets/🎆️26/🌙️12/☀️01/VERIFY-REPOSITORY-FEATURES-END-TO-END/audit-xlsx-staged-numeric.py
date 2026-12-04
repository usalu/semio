# Compose actual-source paid numeric staging under shaped effects and independent workbook XML.
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile
import json,runpy,tempfile,shutil,subprocess
from openpyxl import Workbook,load_workbook
case=json.loads(next(Path('✏️s').rglob('📋️retained-insert/🔤️.json')).read_text());prior=runpy.run_path(str(Path(__file__).parent/'audit-xlsx-cell-lexemes.py'));s=prior['s'];s=s[:s.index('fn main(){')]
s=s.replace('mod xlsx_model{pub mod vocabulary{','mod xlsx_model{pub mod snapshot{pub enum XlsxCellValue{Number(f64),Boolean(bool),Empty}}pub mod vocabulary{')
r=next(Path('✏️s').rglob('🧳️retained-insert/🔢️numeric-text/🦀️.rs')).parent.parent
for name,file in [('numeric','🔢️numeric-text/🦀️.rs'),('backing','💾️cell-backing/🦀️.rs')]: s+='\nmod '+name+' {\n'+(r/file).read_text().replace('//!','//',1)+'\n}\nuse '+name+'::*;\n'
s+="""
fn main(){let row=XmlNode::Element{name:"z:row".into(),attrs:vec![],children:vec![]};let data=XmlNode::Element{name:"z:sheetData".into(),attrs:vec![],children:vec![row]};let root=XmlNode::Element{name:"z:worksheet".into(),attrs:vec![],children:vec![data]};let source=RetainedCloneRef{value:&root,id:7};let address=xlsx_inferences::cell_address::XlsxCellVacancyAddress{row:2,column:1,placement:None,worksheet:xlsx_inferences::cell_address::Worksheet{node_path:vec![0]}};let addr=RetainedCloneRef{value:&address,id:8};let proof=ScalarVacancyProof{site:ScalarInsertionSite{insertion:WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:0}},id:7};let mut binding=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=ScalarAddressBinding::receive(&proof,source,addr,&mut binding,&mut e).unwrap();let binding=binding.unwrap();let mut strings=Vec::new();for kind in [ScalarCellLexemeKind::CellName,ScalarCellLexemeKind::ValueName,ScalarCellLexemeKind::ReferenceName,ScalarCellLexemeKind::Reference]{let mut owner=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=ScalarCellLexeme::receive(&binding,source,addr,kind,&mut owner,&mut e).unwrap();let mut owner=owner.unwrap();while owner.next_demand(&binding,source,addr).unwrap().is_some(){let mut marker=None;let mut e=effect(&mut marker,true);let _=owner.advance(&binding,source,addr,&mut e).unwrap();}let mut out=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=owner.take(&binding,source,addr,&mut out,&mut e).unwrap();strings.push(out.unwrap());}
let value=xlsx_model::snapshot::XlsxCellValue::Number(12.5);let number=RetainedCloneRef{value:&value,id:9};let mut number_owner=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=ScalarNumericText::receive(number,&mut number_owner,&mut e).unwrap();let mut number_owner=number_owner.unwrap();while number_owner.next_demand(number).unwrap().is_some(){let mut marker=None;let mut e=effect(&mut marker,true);let _=number_owner.advance(number,&mut e).unwrap();}let mut number_text=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=number_owner.take(number,&mut number_text,&mut e).unwrap();
let mut backing=ScalarNumericCellBacking::default();for _ in 0..3{let mut marker=None;let mut e=effect(&mut marker,true);let _=backing.advance(&mut e).unwrap();}let mut strings=strings.into_iter();let mut parts=ScalarNumericCellParts{cell_name:strings.next(),value_name:strings.next(),reference_name:strings.next(),reference:strings.next(),numeric_text:number_text,cell_type:[None,None],cell_attrs:vec![],cell_children:vec![],value_children:vec![]};let mut marker=None;let mut e=effect(&mut marker,true);let _=backing.transfer(&mut parts,&mut e).unwrap();let mut output=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=assemble_scalar_numeric_cell(&binding,source,addr,&mut parts,&mut output,&mut e).unwrap();let XmlNode::Element{name,attrs,children}=output.unwrap()else{panic!()};let XmlNode::Element{name:v,children:body,..}=&children[0]else{panic!()};let XmlNode::Text{text}=&body[0]else{panic!()};println!("<{name} xmlns:z='http://schemas.openxmlformats.org/spreadsheetml/2006/main' {}='{}'><{v}>{text}</{v}></{name}>",attrs[0].name,attrs[0].value);}
"""
with tempfile.TemporaryDirectory(prefix='staged-numeric-',dir=Path(__file__).parent/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);xml=subprocess.check_output([str(exe)],text=True,timeout=30).strip()
b=Workbook();b.active[case['reference']]=1;old=BytesIO();b.save(old);out=BytesIO()
with ZipFile(old) as src, ZipFile(out,'w') as dst:
 for name in src.namelist():
  data=src.read(name)
  if name=='xl/worksheets/sheet1.xml': target=b'<c r="B2" t="n"><v>1</v></c>';assert target in data;data=data.replace(target,xml.encode())
  dst.writestr(name,data)
assert load_workbook(out).active[case['reference']].value==case['value']
print('Composed paid numeric-cell staging and OpenPyXL XML read passed')
