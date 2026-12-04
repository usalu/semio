"""🧪 Compile the live physical-anchor oracle with real quick-xml and neutral fixtures."""
from pathlib import Path
import os,shutil,subprocess,tempfile
import xml.etree.ElementTree as ET
import zipfile

ticket=Path(__file__).parent
source=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/➕array-creation/anchor.rs').resolve()
registry=Path.home()/'.cargo/registry/src'
quick=next(registry.glob('*/quick-xml-0.42.0'));memchr=next(registry.glob('*/memchr-2.8.0'))
rustc=shutil.which('rustc');assert rustc
header=r'''
#![allow(dead_code,private_interfaces)]
extern crate self as semio_s_plugin_stdio_document_test_oracle;
use std::collections::BTreeMap;
pub mod ooxml{pub fn read_parts(input:&[u8])->Result<Vec<(String,Vec<u8>)>,String>{Ok(vec![("sheet.xml".into(),input.to_vec())])}pub fn write_parts(parts:&[(String,Vec<u8>)])->Result<Vec<u8>,String>{Ok(parts[0].1.clone())}}
#[derive(Clone,Debug)]enum Json{Null,Number(f64),String(String),Array(Vec<Json>),Object(Vec<(String,Json)>)}
impl Json{fn get(&self,key:&str)->Option<&Json>{if let Self::Object(items)=self{items.iter().find(|(k,_)|k==key).map(|(_,v)|v)}else{None}}fn str(&self,key:&str)->String{if let Some(Self::String(v))=self.get(key){v.clone()}else{String::new()}}fn array(&self,key:&str)->Vec<Json>{if let Some(Self::Array(v))=self.get(key){v.clone()}else{Vec::new()}}}
fn number(value:&Json,key:&str)->Option<f64>{if let Some(Json::Number(v))=value.get(key){Some(*v)}else{None}}
mod cell_address{use super::*;pub fn addressed_vacancy(_:&[u8],_:&Json)->Result<(),String>{Ok(())}pub fn array_groups(input:&[u8],_:&str)->Result<Vec<(u32,u32,u32,u32)>,String>{let text=std::str::from_utf8(input).unwrap();Ok(if text.contains("ref=\"A2:A4\""){vec![(1,0,3,0)]}else if text.contains("ref=\"A2\""){vec![(1,0,1,0)]}else{Vec::new()})}}
'''
law=r'''
fn params(row:u32,col:u32,last:u32,row_index:Option<usize>,child:usize,formula:Option<&str>)->Json{
 let mut values=vec![("worksheet".into(),Json::Object(vec![("namespaceUri".into(),Json::String("http://schemas.openxmlformats.org/spreadsheetml/2006/main".into())),("partPath".into(),Json::String("sheet.xml".into())),("nodePath".into(),Json::Array(vec![Json::Number(0.0)]))])),("resultRevision".into(),Json::String("0123456789abcdef".into())),("firstRow".into(),Json::Number(row as f64)),("firstCol".into(),Json::Number(col as f64)),("lastRow".into(),Json::Number(last as f64)),("lastCol".into(),Json::Number(col as f64)),("childIndex".into(),Json::Number(child as f64))];
 if let Some(i)=row_index{values.push(("rowIndex".into(),Json::Number(i as f64)));}if let Some(f)=formula{values.push(("formula".into(),Json::String(f.into())));}Json::Object(values)
}
fn main(){
 let xml="<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData><row r=\"1\"><c r=\"A1\"><v>2</v></c></row></sheetData></worksheet>";
 let add=params(2,0,4,None,1,Some("A1*2"));let inserted=anchor::worksheet(xml,&add).unwrap();assert!(inserted.contains("<row r=\"2\"><c r=\"A2\"><f t=\"array\" ref=\"A2:A4\">A1*2</f></c></row>"));
 let remove=params(2,0,4,None,1,None);assert_eq!(anchor::worksheet(&inserted,&remove).unwrap(),xml);
 let applied=anchor::apply(xml.as_bytes(),&add).unwrap();assert_eq!(std::str::from_utf8(&applied).unwrap(),inserted);assert_eq!(anchor::apply(&applied,&remove).unwrap(),xml.as_bytes());assert_eq!(anchor::undo(xml.as_bytes(),&applied,&add).unwrap(),xml.as_bytes());
 let row_xml="<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData><row r=\"2\"><c r=\"B2\"><v>3</v></c></row></sheetData></worksheet>";
 let add=params(2,0,2,Some(0),0,Some("1+2"));let inserted=anchor::worksheet(row_xml,&add).unwrap();assert!(inserted.contains("<c r=\"A2\"><f t=\"array\" ref=\"A2\">1+2</f></c><c r=\"B2\">"));assert_eq!(anchor::worksheet(&inserted,&params(2,0,2,Some(0),0,None)).unwrap(),row_xml);
 assert!(anchor::worksheet(row_xml,&params(2,0,2,Some(0),1,Some("1+2"))).is_err());
 let edited=inserted.replace("1+2","9+9").replace("<f t=\"array\"", "<f ca=\"1\" t=\"array\"");assert!(anchor::worksheet(&edited,&params(2,0,2,Some(0),0,None)).is_err());
 let implicit="<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData><row><!--keep--><c r=\"B1\"><v>3</v></c></row></sheetData></worksheet>";
 let changed=anchor::worksheet(implicit,&params(1,0,1,Some(0),1,Some("1+2"))).unwrap();assert!(changed.contains("<!--keep--><c r=\"A1\">"));assert_eq!(anchor::worksheet(&changed,&params(1,0,1,Some(0),1,None)).unwrap(),implicit);
 let prefixed="<x:worksheet xmlns:x=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><x:sheetData><x:row r=\"2\"/></x:sheetData></x:worksheet>";
 let inserted=anchor::worksheet(prefixed,&params(2,0,2,Some(0),0,Some("1 & 2"))).unwrap();assert!(inserted.contains("<x:c r=\"A2\"><x:f t=\"array\" ref=\"A2\">1 &amp; 2</x:f></x:c>"));
 let removed=anchor::worksheet(&inserted,&params(2,0,2,Some(0),0,None)).unwrap();assert!(removed.contains("<x:row r=\"2\"></x:row>"));
 let args:Vec<_>=std::env::args().collect();let real=std::fs::read_to_string(&args[1]).unwrap();
 for (row,col,last,row_index,child,formula,target) in [(52,0,54,None,51,"A2:A4*2",&args[2]),(51,12,51,Some(50),12,"1+2",&args[3])]{
  let mut operation=params(row,col,last,row_index,child,Some(formula));if let Json::Object(ref mut values)=operation{if let Json::Object(ref mut worksheet)=values.iter_mut().find(|(key,_)|key=="worksheet").unwrap().1{worksheet.iter_mut().find(|(key,_)|key=="nodePath").unwrap().1=Json::Array(vec![Json::Number(3.0)]);}}
  let output=anchor::worksheet(&real,&operation).unwrap();std::fs::write(target,&output).unwrap();
  let mut reverse=params(row,col,last,row_index,child,None);if let Json::Object(ref mut values)=reverse{if let Json::Object(ref mut worksheet)=values.iter_mut().find(|(key,_)|key=="worksheet").unwrap().1{worksheet.iter_mut().find(|(key,_)|key=="nodePath").unwrap().1=Json::Array(vec![Json::Number(3.0)]);}}
  assert_eq!(anchor::worksheet(&output,&reverse).unwrap(),real);
 }
 println!("live quick-xml anchor oracle: row/cell insertion, exact removal, prefix and refusal passed");
}
'''
with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated') as d:
 d=Path(d);env=dict(os.environ);env['CARGO_PKG_VERSION']='0.42.0'
 subprocess.run([rustc,'--edition=2021','--crate-name','memchr','--crate-type=rlib','--cfg','feature="std"',str(memchr/'src/lib.rs'),'-o',str(d/'libmemchr.rlib')],check=True,timeout=30,env=env)
 subprocess.run([rustc,'--edition=2021','--crate-name','quick_xml','--crate-type=rlib',str(quick/'src/lib.rs'),'--extern','memchr='+str(d/'libmemchr.rlib'),'-L','dependency='+str(d),'-o',str(d/'libquick_xml.rlib')],check=True,timeout=30,env=env)
 f=d/'law.rs';f.write_text(header+'\n#[path = "'+str(source)+'"] mod anchor;\n'+law)
 subprocess.run([rustc,'--edition=2021','-A','warnings',str(f),'--extern','quick_xml='+str(d/'libquick_xml.rlib'),'-L','dependency='+str(d),'-o',str(d/'law')],check=True,timeout=30,env=env)
 fixture=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📕️reuse-marketplaces.xlsx")
 with zipfile.ZipFile(fixture) as z:(d/'sheet.xml').write_bytes(z.read('xl/worksheets/sheet1.xml'))
 subprocess.run([str(d/'law'),str(d/'sheet.xml'),str(d/'new-row.xml'),str(d/'existing-row.xml')],check=True,timeout=10)
 import sys
 cache=Path.home()/'.cache/uv/archive-v0';sys.path[:0]=[str(p) for p in cache.glob('*') if any((p/m/'__init__.py').is_file() for m in ('openpyxl','et_xmlfile'))]
 import openpyxl
 original_book=openpyxl.load_workbook(fixture,data_only=False);original_sheet=original_book[original_book.sheetnames[0]]
 assert original_sheet['A52'].value is None and original_sheet['M51'].value is None
 for output,coordinate,expected_ref,expected_formula in [('new-row.xml','A52','A52:A54','=A2:A4*2'),('existing-row.xml','M51','M51','=1+2')]:
  package=d/(output+'.xlsx')
  with zipfile.ZipFile(fixture) as original,zipfile.ZipFile(package,'w') as new:
   for item in original.infolist():new.writestr(item,(d/output).read_bytes() if item.filename=='xl/worksheets/sheet1.xml' else original.read(item.filename))
  with zipfile.ZipFile(fixture) as original,zipfile.ZipFile(package) as made:
   for name in original.namelist():
    if name!='xl/worksheets/sheet1.xml':assert made.read(name)==original.read(name),name
   root=ET.fromstring(made.read('xl/worksheets/sheet1.xml'));namespace={'x':'http://schemas.openxmlformats.org/spreadsheetml/2006/main'}
   cell=next(cell for cell in root.findall('.//x:c',namespace) if cell.attrib.get('r')==coordinate);formula=cell.find('x:f',namespace)
   assert formula is not None and formula.attrib=={'t':'array','ref':expected_ref} and formula.text==expected_formula[1:]
  book=openpyxl.load_workbook(package,data_only=False);sheet=book[book.sheetnames[0]];value=sheet[coordinate].value
  assert getattr(value,'ref',None)==expected_ref and getattr(value,'text',None)==expected_formula,(coordinate,value)
 print('real workbook ZIP parts preserved; openpyxl and XML verified both anchors')
 # The neutral ZIP check verifies that an independent archive rewrite preserves calcPr and every unrelated part.
 workbook=b'<workbook><calcPr calcId="191029" fullCalcOnLoad="0"/></workbook>';sheet=b'<worksheet><sheetData/></worksheet>'
 a=d/'before.xlsx';b=d/'after.xlsx'
 with zipfile.ZipFile(a,'w') as z:z.writestr('xl/workbook.xml',workbook);z.writestr('xl/worksheets/sheet1.xml',sheet);z.writestr('custom.bin',b'keep')
 with zipfile.ZipFile(a) as z,zipfile.ZipFile(b,'w') as out:
  for item in z.infolist():out.writestr(item,z.read(item.filename) if item.filename!='xl/worksheets/sheet1.xml' else b'<worksheet><sheetData><row r="2"/></sheetData></worksheet>')
 with zipfile.ZipFile(b) as z:assert z.read('xl/workbook.xml')==workbook and z.read('custom.bin')==b'keep';ET.fromstring(z.read('xl/worksheets/sheet1.xml'))
 print('independent XML/ZIP fixture preserved calcPr and unrelated part')
