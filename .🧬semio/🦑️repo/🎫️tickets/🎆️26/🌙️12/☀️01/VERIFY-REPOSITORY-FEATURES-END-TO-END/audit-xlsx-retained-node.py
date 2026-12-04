# Test actual-source exact node projection and absence handling.
from pathlib import Path
import json,tempfile,shutil,subprocess,runpy
from io import BytesIO
from zipfile import ZipFile
from openpyxl import Workbook
case=json.loads(next(Path('✏️s').rglob('📋️retained-insert/🌿️.json')).read_text());b=Workbook();b.active[case['cell']]=case['value'];out=BytesIO();b.save(out)
with ZipFile(out) as z: assert b'<c r="B2"' in z.read('xl/worksheets/sheet1.xml')
prior=runpy.run_path(str(Path(__file__).parent/'audit-xlsx-retained-path.py'));s=prior['stubs'];s=s[:s.index('mod component {')]
s=s.replace('extern crate self as semio_framework_value;extern crate self as semio_os_kernel;', 'extern crate self as semio_framework_value;extern crate self as semio_os_kernel;extern crate self as semio_s_artifact_stdio_xml; pub mod schema{pub mod snapshot{#[derive(Debug)]pub struct XmlNode(pub u32);}} #[derive(Debug)]pub struct ValueError;impl ValueError{pub fn invariant(_: &str)->Self{Self}}')
s=s.replace('Result<T,()>','Result<T,ValueError>')
old='RetainedWorkOutcome{result:Ok(Some((RetainedCloneRef{value:out.result.unwrap(),id:self.id},RetainedCloneProgress{copied_bytes:demand.copy_bytes}))),work:out.work+5}'
new='match out.result{Ok(value)=>RetainedWorkOutcome{result:Ok(Some((RetainedCloneRef{value,id:self.id},RetainedCloneProgress{copied_bytes:demand.copy_bytes}))),work:out.work+5},Err(error)=>RetainedWorkOutcome{result:Err(error),work:out.work+5}}'
assert old in s;s=s.replace(old,new)
actual=next(Path('✏️s').rglob('🧳️retained-insert/🧵️node-source/🦀️.rs')).read_text().replace('//!','//',1)
s+='mod component {\n'+actual+'\n}\nuse component::*;use retained_clone::RetainedCloneRef;use schema::snapshot::XmlNode;\n'
s+="""
fn main(){let original=Some(XmlNode(7));let input=RetainedCloneRef{value:&original,id:9};let demand=scalar_exact_node_projection_demand();let denied=project_scalar_exact_node(input,RetainedCloneGrant{copy:demand.copy_bytes},5);assert!(denied.result.unwrap().is_none());let accepted=project_scalar_exact_node(input,RetainedCloneGrant{copy:demand.copy_bytes},6);let (node,receipt)=accepted.result.unwrap().unwrap();assert_eq!(node.value.0,7);assert_eq!(node.id,9);assert_eq!(receipt.copied_bytes,demand.copy_bytes);let absent=None;let missing=project_scalar_exact_node(RetainedCloneRef{value:&absent,id:9},RetainedCloneGrant{copy:demand.copy_bytes},6);assert!(missing.result.is_err());assert!(original.is_some());}
"""
assert case['nodePresent'] and case['absentNodeRefuses']
with tempfile.TemporaryDirectory(prefix='node-source-',dir=Path(__file__).parent/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
print('Paid actual-source exact-node projection and OpenPyXL workbook passed')
