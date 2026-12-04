# Test actual-source paid numeric text and independent OpenPyXL XML reads.
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile
import json,runpy,tempfile,subprocess,shutil
from openpyxl import Workbook,load_workbook
case=json.loads(next(Path('✏️s').rglob('📋️retained-insert/🔢️.json')).read_text())
prior=runpy.run_path(str(Path(__file__).parent/'audit-xlsx-diff-backing.py'));mock=prior['mock'].replace('#[derive(Default)]pub struct RetainedCloneProgress','#[derive(Clone,Copy,Default)]pub struct RetainedCloneProgress')
source=next(Path('✏️s').rglob('🧳️retained-insert/🔢️numeric-text/🦀️.rs')).read_text().replace('//!','//',1)
stubs="""
extern crate self as semio_framework_value;
"""+mock+"""
pub mod retained_clone {use crate::{Grant,RetirementDemand};pub fn retained_clone_grant_admits(g:Grant,d:RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes}pub struct RetainedCloneRef<'a,T>{pub value:&'a T,pub id:u64}impl<'a,T> Copy for RetainedCloneRef<'a,T>{}impl<'a,T> Clone for RetainedCloneRef<'a,T>{fn clone(&self)->Self{*self}}impl<'a,T> RetainedCloneRef<'a,T>{pub fn get(self)->&'a T{self.value}pub fn reference_identity(self)->(u64,usize,usize,usize){(self.id,0,0,0)}}}
mod xlsx_model {pub mod snapshot{pub enum XlsxCellValue{Number(f64),Boolean(bool),Empty}}}
mod component {
"""+source+"""
}
use component::*;use retained_clone::RetainedCloneRef;use xlsx_model::snapshot::XlsxCellValue;
fn effect<'a>(marker:&'a mut Option<usize>,paid:bool)->RetainedAllocationEffect<'a>{RetainedAllocationEffect{grant:Grant{maximum_copy_bytes:if paid{usize::MAX}else{0},maximum_capacity_bytes:if paid{usize::MAX}else{0},maximum_release_bytes:if paid{usize::MAX}else{0}},marker,work:if paid{4096}else{0}}}
fn main(){for number in [0.0_f64,-0.5,1.25,1e-300,1e308]{let original=XlsxCellValue::Number(number);let source=RetainedCloneRef{value:&original,id:9};let mut owner=None;let mut marker=None;let mut denied=effect(&mut marker,false);let _=ScalarNumericText::receive(source,&mut owner,&mut denied).unwrap();assert!(owner.is_none());let mut paid=effect(&mut marker,true);let _=ScalarNumericText::receive(source,&mut owner,&mut paid).unwrap();let mut owner=owner.unwrap();assert!(owner.next_demand(RetainedCloneRef{value:&original,id:10}).is_err());while owner.next_demand(source).unwrap().is_some(){let mut marker=None;let mut effect=effect(&mut marker,true);let _=owner.advance(source,&mut effect).unwrap();}let mut output=None;let mut marker=None;let mut effect=effect(&mut marker,true);let _=owner.take(source,&mut output,&mut effect).unwrap();let result=output.unwrap();assert_eq!(result,number.to_string());println!("{}",result);}
 let original=XlsxCellValue::Number(12.5);let source=RetainedCloneRef{value:&original,id:5};let mut owner=None;let mut marker=None;let mut paid=effect(&mut marker,true);let _=ScalarNumericText::receive(source,&mut owner,&mut paid).unwrap();let mut owner=owner.unwrap();let mut marker=None;let mut paid=effect(&mut marker,true);let _=owner.advance(source,&mut paid).unwrap();let release=owner.close_demand().release_bytes;assert!(release>0);let mut marker=None;let mut denied=effect(&mut marker,false);let _=owner.close(&mut denied).unwrap();assert_eq!(owner.close_demand().release_bytes,release);let mut paid=effect(&mut marker,true);let step=owner.close(&mut paid).unwrap();let progress=match step{RetainedCloneStep::Complete(p)|RetainedCloneStep::Progress(p)=>p};assert_eq!(progress.released_bytes,release);}
"""
with tempfile.TemporaryDirectory(prefix='numeric-text-',dir=Path(__file__).parent/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(stubs);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);values=subprocess.check_output([str(exe)],text=True,timeout=30).splitlines()
assert len(values)==len(case['values'])
book=Workbook();book.active[case['cell']]=1;original=BytesIO();book.save(original)
for value,expected in zip(values,case['values']):
 out=BytesIO()
 with ZipFile(original) as src, ZipFile(out,'w') as dst:
  for name in src.namelist():
   data=src.read(name)
   if name=='xl/worksheets/sheet1.xml': assert b'<v>1</v>' in data;data=data.replace(b'<v>1</v>',('<v>'+value+'</v>').encode())
   dst.writestr(name,data)
 assert float(load_workbook(out).active[case['cell']].value)==expected
print('Paid numeric text and OpenPyXL numeric XML cases passed')
