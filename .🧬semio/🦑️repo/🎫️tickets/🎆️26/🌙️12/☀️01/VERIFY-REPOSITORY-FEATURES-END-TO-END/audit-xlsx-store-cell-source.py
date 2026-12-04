"""🧪 Exercise actual source-bound cell locator/revision against independent XML and OpenPyXL."""
import runpy,tempfile,subprocess,shutil,json
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile
from xml.dom import minidom
from openpyxl import Workbook,load_workbook

ticket=Path(__file__).parent
location=runpy.run_path(str(ticket/'audit-xlsx-store-worksheet-location.py'))
oracle=runpy.run_path(str(ticket/'audit-xlsx-numeric-inverse-revision.py'))
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema")
module=(root/'🧬️mutations/↩️retained-inverse/cell-source.rs').resolve()
cells=(root/'💡️inferences/🧭️cell-address/🔎️worksheet-cells/🦀️.rs').resolve()
header=location["header"]
header=header.replace("pub fn reference_identity(self)->(u64,usize,usize,usize)","pub fn try_project<U,F>(self,discriminator:usize,f:F)->Result<RetainedCloneRef<'a,U>,ValueError> where F:for<'source>FnOnce(&'source T)->Result<&'source U,ValueError>{let value=f(self.value)?;Ok(RetainedCloneRef{value,identity:(self.identity.0,self.identity.2,value as *const U as usize,discriminator)})} pub fn reference_identity(self)->(u64,usize,usize,usize)")
header=header.replace("#[derive(Clone,Copy,Default)]pub struct RetainedCloneStep;","pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}")
facades=location["facades"].replace('nodes[1]', 'nodes[3]')
ns='http://schemas.openxmlformats.org/spreadsheetml/2006/main'
facades=facades.replace('"urn:sml"',json.dumps(ns)).replace('"urn:strict"','"http://purl.oclc.org/ooxml/spreadsheetml/main"')
facades=facades.replace('pub use crate::{WorksheetPartCursor, XlsxWorksheetAddress, XlsxSnapshot};','pub use crate::{WorksheetPartCursor, XlsxWorksheetAddress, XlsxSnapshot};pub use crate::XlsxWorksheetAddress as XlsxCellAddress;pub mod worksheet_cells {pub use crate::cells::*;}')
facades+="""
extern crate self as semio_s_artifact_stdio_xlsx_base_inferences;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
pub mod standards {pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{
pub use crate::model::{snapshot,vocabulary};
pub mod inferences {pub use crate::inference::cell_address;}
}}}}}
use qualified::{WorksheetNamespaceCursor,WorksheetQualifiedNameCursor};
const SPREADSHEETML_NAMESPACES:[&str;2]=["http://schemas.openxmlformats.org/spreadsheetml/2006/main","http://purl.oclc.org/ooxml/spreadsheetml/main"];
const XLSX_MAX_ROW:u32=1_048_576;
const XLSX_MAX_COLUMN:u32=16_383;
const OFFICE_RELATIONSHIP_NAMESPACES:[&str;0]=[];
fn namespace_scope(parent:&[(String,String)],node:&XmlNode)->Vec<(String,String)>{let mut scope=parent.to_vec();if let XmlNode::Element{attrs,..}=node{for a in attrs{if let Some(prefix)=a.name.strip_prefix("xmlns:").or_else(||(a.name=="xmlns").then_some("")){scope.push((prefix.into(),a.value.clone()));}}}scope}
fn element_matches(node:&XmlNode,scope:&[(String,String)],namespaces:&[&str],expected:&str)->Result<bool,String>{let XmlNode::Element{name,..}=node else{return Ok(false)};let(prefix,local)=name.split_once(':').unwrap_or(("",name));let namespace=scope.iter().rev().find(|(key,_)|key==prefix).map(|(_,value)|value.as_str()).unwrap_or("");Ok(local==expected&&namespaces.contains(&namespace))}
fn attribute_value<'a>(node:&'a XmlNode,_:&[(String,String)],_:&[&str],name:&str)->Result<Option<&'a str>,String>{let XmlNode::Element{attrs,..}=node else{return Ok(None)};Ok(attrs.iter().find(|a|a.name==name).map(|a|a.value.as_str()))}

"""
inference_source=location["inference"].read_text()
attrs=inference_source[inference_source.index('/// 🏷️ Resumable selection of a sheet'):inference_source.index('/// 📄️ Resumable selection of the first named')]
vocab=(root/"🗣️vocabulary/🦀️.rs").read_text()
axis=vocab[vocab.index("/// 🧭️ Specifies which sheetData coordinate"):vocab.index("/// 🧭️ Visits the first qualified sheetData")]
shared_begin=inference_source.index("/// 🔤️ Progress for selecting the shared-string index at a revision address.")
shared_end=inference_source.index("fn referenced_shared_string_index",shared_begin)
shared_actual=inference_source[shared_begin:shared_end]
shared_module=(root/"💡️inferences/🧭️cell-address/🔤️shared-string-index/🦀️.rs").resolve()
a=facades.index("    #[derive(Default)]\n    pub struct RevisionSharedStringIndexCursor;")
b=facades.index("    #[derive(Default)]\n    pub struct RevisionSharedStringEntryCursor;",a)
facades=facades[:a]+f'#[path = "{shared_module}"] mod shared_string_index;\n'+shared_actual+facades[b:]
facades=facades.replace("use crate::{MaterializedRevisionView, RevisionHashStream, RevisionTreeFrame, XmlNode};","use crate::{MaterializedRevisionView, RevisionHashStream, RevisionTreeFrame, XmlNode, XmlRevisionView, WorksheetAttributeCursor, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, SPREADSHEETML_NAMESPACES};")

fixture=json.loads((ticket/'xlsx-store-cell-source-cases.json').read_text())
cases=[]
for item in fixture:
 xml=item["xml"].replace("$NS",ns)
 node=minidom.parseString(xml).documentElement
 token=oracle["revision"](node,[0,0,0])
 expected=item["status"]
 if item.get("stale"):token=("0" if token[0]!="0" else "1")+token[1:]
 cases.append("check("+oracle["rust"](node)+","+json.dumps(token)+","+json.dumps(expected)+","+("true" if item.get("duplicate") else "false")+","+("true" if item.get("missing") else "false")+");")
law=r"""
use source::{StoreCellSource as Cursor,StoreCellSourceStatus as Status};
fn element(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(name,value)|XmlAttr{name:(*name).into(),value:(*value).into()}).collect(),children}}
fn check(root:XmlNode,revision:&str,expected:&str,duplicate:bool,missing:bool){
 let part=||XmlPart{path:"xl/worksheets/sheet1.xml".into(),document:XmlDocument{root:Some(root.clone())}};
 let mut parts=vec![part()];if missing{parts[0].path="xl/worksheets/other.xml".into();}if duplicate{parts.push(part())}let snapshot=XlsxSnapshot{xml_parts:parts};
 let address=XlsxWorksheetAddress{part_path:"xl/worksheets/sheet1.xml".into(),local_name:"c".into(),namespace_uri:SPREADSHEETML_NAMESPACES[0].into(),node_path:vec![0,0,0],revision:revision.into()};
 let source=RetainedCloneRef{value:&snapshot,identity:(7,0,0,0)};let address=RetainedCloneRef{value:&address,identity:(8,0,0,0)};let foreign=RetainedCloneRef{value:&snapshot,identity:(9,0,0,0)};
 let mut slot=None;let mut denied=effect(Cursor::receive_demand().copy_bytes,0);Cursor::receive(source,address,&mut slot,&mut denied).unwrap();assert!(slot.is_none());
 let mut paid=effect(Cursor::receive_demand().copy_bytes,1);Cursor::receive(source,address,&mut slot,&mut paid).unwrap();let mut cursor=slot.take().unwrap();
 let mut paid=effect(Cursor::advance_demand(30).unwrap().copy_bytes,32);assert!(cursor.advance(foreign,address,32,&mut paid).result.is_err());
 let mut actual=None;for _ in 0..30000{
  let d=Cursor::advance_demand(30).unwrap();let foreign_address=RetainedCloneRef{value:address.get(),identity:(999,0,0,0)};let mut alien=effect(d.copy_bytes,32);let refusal=cursor.advance(source,foreign_address,32,&mut alien);assert!(refusal.result.is_err());assert_eq!(refusal.work,0);
  let mut denied=effect(d.copy_bytes-1,32);assert_eq!(cursor.advance(source,address,32,&mut denied).work,0);
  let mut paid=effect(d.copy_bytes,32);let turn=cursor.advance(source,address,32,&mut paid);assert!(turn.work<=32);let turn=turn.result.unwrap();assert!(turn.progress.copied_bytes<=d.copy_bytes);
  match turn.status{Status::Progress=>{},Status::NeedWork(n)=>panic!("unexpected work {}",n),Status::Accepted=>{actual=Some("accepted");break},Status::Stale=>{actual=Some("stale");break},Status::UnsupportedSharedString=>{actual=Some("shared");break},Status::UnsupportedDepth=>{actual=Some("depth");break}}
 }
 assert_eq!(actual,Some(expected));
 if expected=="accepted"{
  let alien=RetainedCloneRef{value:address.get(),identity:(999,0,0,0)};assert!(cursor.position_for(alien).is_none());let position=cursor.position_for(address).unwrap();assert_eq!((position.row,position.col,position.path),(2,1,[0,0,0]));
  let mut paid=effect(Cursor::node_demand().copy_bytes,Cursor::node_work().unwrap());let(node,_)=cursor.project_node(source,address,paid.grant(),Cursor::node_work().unwrap()).result.unwrap().unwrap();
  let XmlNode::Element{children,..}=source.get().xml_parts[0].document.root.as_ref().unwrap()else{panic!()};let XmlNode::Element{children,..}=&children[0]else{panic!()};let XmlNode::Element{children,..}=&children[0]else{panic!()};assert!(std::ptr::eq(node.get(),&children[0]));
  let mut paid=effect(Cursor::root_demand().copy_bytes,Cursor::root_work().unwrap());assert!(cursor.project_root(source,address,paid.grant(),Cursor::root_work().unwrap()).result.unwrap().is_some());
 }else{assert!(cursor.position_for(address).is_none());assert!(cursor.project_node(source,address,effect(usize::MAX,20).grant(),20).result.is_err());}
 slot=Some(cursor);let mut paid=effect(Cursor::receive_demand().copy_bytes,1);Cursor::retire(&mut slot,&mut paid).unwrap();assert!(slot.is_none());
}
fn main(){CASES println!("Actual cell source and revision proof matched independent XML");}
"""
modules=f"""
#[path = "{location["module"]}"] mod location;
#[path = "{location["qualified_names"]}"] mod qualified;
#[path = "{location["part_paths"]}"] mod paths;
#[path = "{location["revision_module"]}"] mod source_revision;
#[path = "{cells}"] mod cells;
#[path = "{module}"] mod source;
"""
s=header+facades+location["part"]+location["revision_source"]+attrs+axis+modules+law.replace("CASES","".join(cases))
with tempfile.TemporaryDirectory(prefix="cell-source-",dir=ticket/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
book=Workbook();book.active["B2"]=12.5;out=BytesIO();book.save(out)
assert load_workbook(out).active["B2"].value==12.5
with ZipFile(out) as archive: assert b'r="B2"' in archive.read("xl/worksheets/sheet1.xml")
print("OpenPyXL independently confirms B2 numeric fixture")
