# Test actual-source projection boundary with shaped original issuer and grant.
from pathlib import Path
import json,tempfile,shutil,subprocess
from io import BytesIO
from zipfile import ZipFile
from openpyxl import Workbook
case=json.loads(next(Path('✏️s').rglob('📋️retained-insert/🧵️.json')).read_text())
b=Workbook();b.active['A1']=1;stream=BytesIO();b.save(stream)
with ZipFile(stream) as z: assert case['partPath'] in z.namelist()
s=next(Path('✏️s').rglob('🧳️retained-insert/🧵️path-source/🦀️.rs')).read_text().replace('//!','//',1)
stubs="""
extern crate self as semio_framework_value;extern crate self as semio_os_kernel;
pub struct RetainedFieldPreparation<T>(std::marker::PhantomData<T>);
#[derive(Clone,Copy)]pub struct RetainedCloneGrant{pub copy:usize}#[derive(Default)]pub struct RetainedCloneProgress{pub copied_bytes:usize}pub struct RetirementDemand{pub copy_bytes:usize}pub struct RetainedWorkOutcome<T>{pub result:Result<T,()>,pub work:u128}
pub mod retained_clone {use super::*;pub struct RetainedCloneRef<'a,T>{pub value:&'a T,pub id:u64}impl<'a,T> Copy for RetainedCloneRef<'a,T>{}impl<'a,T> Clone for RetainedCloneRef<'a,T>{fn clone(&self)->Self{*self}}impl<'a,T> RetainedCloneRef<'a,T>{pub fn projection_demand<U: 'a>()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<RetainedCloneRef<'a,U>>()}}pub fn project_paid<U,F>(self,_:usize,work:u64,max:u64,grant:RetainedCloneGrant,f:F)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,U>,RetainedCloneProgress)>>where F:FnOnce(&'a T)->RetainedWorkOutcome<&'a U>{let demand=Self::projection_demand::<U>();if max<work+5||grant.copy<demand.copy_bytes{return RetainedWorkOutcome{result:Ok(None),work:0}}let out=f(self.value);RetainedWorkOutcome{result:Ok(Some((RetainedCloneRef{value:out.result.unwrap(),id:self.id},RetainedCloneProgress{copied_bytes:demand.copy_bytes}))),work:out.work+5}}}}
mod xlsx_inferences{pub mod cell_address{pub struct Worksheet{pub part_path:String}pub struct XlsxCellVacancyAddress{pub worksheet:Worksheet}}}
mod component {
"""+s+"""
}
use component::*;use retained_clone::RetainedCloneRef;use xlsx_inferences::cell_address::*;
fn main(){let original=XlsxCellVacancyAddress{worksheet:Worksheet{part_path:"xl/worksheets/sheet1.xml".into()}};let source=RetainedCloneRef{value:&original,id:9};let demand=scalar_path_projection_demand();let small=project_scalar_path(source,RetainedCloneGrant{copy:demand.copy_bytes},5);assert!(small.result.unwrap().is_none()&&small.work==0);let denied=project_scalar_path(source,RetainedCloneGrant{copy:0},6);assert!(denied.result.unwrap().is_none());let output=project_scalar_path(source,RetainedCloneGrant{copy:demand.copy_bytes},6);assert_eq!(output.work,6);let (path,receipt)=output.result.unwrap().unwrap();assert_eq!(path.value,"xl/worksheets/sheet1.xml");assert_eq!(path.id,9);assert_eq!(receipt.copied_bytes,demand.copy_bytes);}
"""
assert case['underfundedWork']==5 and case['fundedWork']==6
with tempfile.TemporaryDirectory(prefix='path-source-',dir=Path(__file__).parent/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(stubs);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
print('Paid actual-source worksheet-path projection and OpenPyXL path passed')
