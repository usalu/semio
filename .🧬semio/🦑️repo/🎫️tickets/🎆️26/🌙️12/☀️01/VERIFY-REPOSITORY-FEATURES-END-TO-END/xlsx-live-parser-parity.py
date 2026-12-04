"""🧮 Compose staged retained numeric/cache steps with live calculator and SetCell shape."""
from pathlib import Path
import json
import runpy
import shutil
import subprocess
import tempfile

root=Path.cwd()
ticket=Path(__file__).parent
runpy.run_path(str(ticket / "xlsx-owned-numeric-ast-harness.py"))
source=(ticket / "🗑️generated/xlsx-owned-numeric-ast-harness.rs").read_text()
header,tests=source.split("pub mod tests {",1)
address_base=next(p for p in (root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx").rglob("🧭️cell-address/🦀️.rs") if "pub struct WorksheetAttributeCursor" in p.read_text())
address_source=address_base.read_text()
schema_root=address_base.parents[2]
names=(schema_root / "🗣️vocabulary/🏷️qualified-names/🦀️.rs").read_text(); names=names[names.index("/// 🏷️ Incrementally splits"):]
attrs=address_source[address_source.index("/// 🏷️ Resumable selection of a sheet"):address_source.index("/// 📄️ Resumable selection of the first named")]
vocabulary=(schema_root / "🗣️vocabulary/🦀️.rs").read_text(); axis=vocabulary[vocabulary.index("/// 🧭️ Specifies which sheetData coordinate"):vocabulary.index("/// 🧩️ Carries the logical coordinate")]
revision_source=(schema_root / "🗣️vocabulary/🧭️revision/🦀️.rs").read_text()
revision=revision_source[revision_source.index("/// 🧮️ Incremental byte stream"):]
xml_types=r'''
extern crate self as semio_s_artifact_stdio_xml;
pub mod schema { pub mod snapshot {
 #[derive(Clone,Debug,PartialEq)] pub struct XmlAttr {pub name:String,pub value:String}
 #[derive(Clone,Debug,PartialEq)] pub enum XmlNode {Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},Text{text:String},CData{text:String},Comment{text:String},ProcessingInstruction{target:String,data:String}}
}}
'''
header=header.replace("#![allow(dead_code)]","#![allow(dead_code)]\n"+xml_types,1)
cell_scanner=schema_root / "💡️inferences/🧭️cell-address/🔎️worksheet-cells/🦀️.rs"
payload=next((root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx").rglob("✍️set-cell/🦀️.rs")).read_text()
start=payload.index("pub struct SetCell {")
end=payload.index("\n}\n",start)+2
shape="\n".join(line for line in payload[start:end].splitlines() if not line.strip().startswith("#[value"))
header += r'''
mod cell_address { #[derive(Clone,Debug,PartialEq)] pub struct XlsxCellAddress {pub part_path:String,pub node_path:Vec<usize>,pub namespace_uri:String,pub local_name:String,pub revision:String} }
use crate::schema::snapshot::{XmlNode,XmlAttr};
const XLSX_MAX_ROW:u32=1_048_576;const XLSX_MAX_COLUMN:u32=16_383;
const SPREADSHEETML_NAMESPACES:[&str;2]=["http://schemas.openxmlformats.org/spreadsheetml/2006/main","http://purl.oclc.org/ooxml/spreadsheetml/main"];
const OFFICE_RELATIONSHIP_NAMESPACES:[&str;2]=["r","r2"];
mod set_cell {use super::*; #[derive(Clone,Debug,PartialEq)] PAYLOAD}
#[derive(Clone,Debug,PartialEq)] enum XlsxMutation { SetCell(set_cell::SetCell) }
'''.replace("PAYLOAD",shape)
header += names+attrs+axis+revision
header += "\n#[path = " + chr(34) + str(cell_scanner) + chr(34) + "] mod worksheet_cells;\n"
header += "\n#[path = " + chr(34) + str((ticket / "xlsx-cell-coordinate-stage.rs").resolve()) + chr(34) + "] mod target;\n"
header += "\n#[path = " + chr(34) + str((ticket / "xlsx-cell-address-output-stage.rs").resolve()) + chr(34) + "] mod address_output;\n"
for name,file in [("stable","xlsx-revision-stable-handle-stage.rs"),("stable_address","xlsx-revision-address-stable-stage.rs")]:
 header += "\n#[path = " + chr(34) + str((ticket / file).resolve()) + chr(34) + "] mod " + name + ";\n"
for name,file in [("selection","xlsx-cache-selection-stage.rs"),("mutation","xlsx-cache-mutation-stage.rs"),("lexer","xlsx-numeric-lexer-stage.rs"),("compiler","xlsx-numeric-compile-owner-stage.rs")]:
 header += "\n#[path = " + chr(34) + str((ticket / file).resolve()) + chr(34) + "] mod " + name + ";\n"
live=next(root.rglob("🔢️numeric/numeric-parser.rs")).read_text()
live=live.replace("//! 🌿 Incremental numeric precedence parsing into the retained postfix executor.","")
begin=live.index("/// 🔢 A numeric or Boolean scalar")
end=live.index("/// 📦 Operator storage",begin)
live=live[:begin]+"use super::numeric::{NumericInstruction, NumericValue};\n"+live[end:]
header+="\nmod parser {\n"+live+"\n}\n"
fixture=json.loads((ticket / "xlsx-numeric-evaluation-cases.json").read_text())
rows=",\n".join("("+json.dumps(case["expression"].removeprefix("="))+","+repr(float(case["expected"]))+"f64)" for case in fixture["cases"])
composition=r'''
fn element(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode {XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(name,value)|XmlAttr{name:(*name).into(),value:(*value).into()}).collect(),children}}
fn text(value:&str)->XmlNode {XmlNode::Text{text:value.into()}}
fn worksheet(expr:&str,cached:&XlsxCellValue)->XmlNode {
 let XlsxCellValue::Number(n)=cached else {panic!("fixture expects a numeric old cache")};let cached=n.to_string();
 element("worksheet",&[("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![
  element("sheetPr",&[],vec![element("outlinePr",&[("summaryBelow","1"),("summaryRight","1")],vec![]),element("pageSetUpPr",&[],vec![])]),
  element("dimension",&[("ref","B2:C2")],vec![]),
  element("sheetViews",&[],vec![element("sheetView",&[("workbookViewId","0")],vec![element("selection",&[("activeCell","A1"),("sqref","A1")],vec![])])]),
  element("sheetFormatPr",&[("baseColWidth","8"),("defaultRowHeight","15")],vec![]),
  element("sheetData",&[],vec![element("row",&[("r","2")],vec![element("c",&[("r","B2"),("t","n")],vec![element("v",&[],vec![text("13")])]),element("c",&[("r","C2")],vec![element("f",&[],vec![text(expr)]),element("v",&[],vec![text(&cached)])])])]),
  element("pageMargins",&[("left","0.75"),("right","0.75"),("top","1"),("bottom","1"),("header","0.5"),("footer","0.5")],vec![]),
 ])
}
struct StableXmlArena {nodes:Vec<XmlNode>,children:Vec<Vec<usize>>}
impl StableXmlArena {
 fn new(root:&XmlNode)->Self {let mut out=Self{nodes:vec![],children:vec![]};out.add(root);out}
 fn add(&mut self,node:&XmlNode)->usize {let index=self.nodes.len();let shallow=match node {XmlNode::Element{name,attrs,..}=>XmlNode::Element{name:name.clone(),attrs:attrs.clone(),children:vec![]},_=>node.clone()};self.nodes.push(shallow);self.children.push(vec![]);if let XmlNode::Element{children,..}=node {for child in children {let child=self.add(child);self.children[index].push(child);}}index}
}
impl XmlRevisionView for StableXmlArena {
 type Node=usize;
 fn root(&self)->usize {0}
 fn header(&self,node:usize)->(&XmlNode,Option<usize>) {(&self.nodes[node],matches!(self.nodes[node],XmlNode::Element{..}).then(||self.children[node].len()))}
 fn child(&self,node:usize,index:usize)->Option<usize>{self.children.get(node)?.get(index).copied()}
}
impl stable::StableRevisionView for StableXmlArena {}
fn stable_revision(root:&XmlNode,path:&[usize])->String {
 use std::sync::Arc;
 let owner=Arc::new(StableXmlArena::new(root));let alias=Arc::clone(&owner);let weak=Arc::downgrade(&owner);let path_owner:Arc<[usize]>=Arc::from(path);let path_alias=Arc::clone(&path_owner);let path_weak=Arc::downgrade(&path_owner);
 let mut cursor=stable_address::StableRevisionAddressCursor::new(owner,path_owner);let mut hash=RevisionHashStream::default();let mut frames=vec![];
 assert!(matches!(cursor.advance(&mut hash,&mut frames,0),Ok((0,stable::StableRevisionStatus::Progress))));
 for _ in 0..100_000 {let (work,status)=cursor.advance(&mut hash,&mut frames,1).unwrap();assert!(work<=1);match status {
  stable::StableRevisionStatus::NeedFrames(count)=>{assert_eq!(work,0);frames.resize(count,None)},stable::StableRevisionStatus::Complete=>{
   assert!(frames.iter().all(Option::is_none));assert_eq!(cursor.advance(&mut hash,&mut frames,1).unwrap(),(0,stable::StableRevisionStatus::Complete));assert!(Arc::ptr_eq(&alias,&weak.upgrade().unwrap()));assert!(Arc::ptr_eq(&path_alias,&path_weak.upgrade().unwrap()));
   let result=hash.revision();cursor.begin_close();assert!(cursor.advance(&mut hash,&mut frames,1).is_err());let mut returned_path=None;let mut returned_source=None;
   while let Some(bytes)=cursor.next_close_bytes(&frames).unwrap() {let mut output=None;assert_eq!(cursor.close_one(&mut frames,0,bytes,&mut output).unwrap(),(0,0));assert_eq!(cursor.close_one(&mut frames,1,bytes-1,&mut output).unwrap(),(0,0));assert_eq!(cursor.close_one(&mut frames,1,bytes,&mut output).unwrap(),(1,bytes));match output {Some(stable_address::RevisionAddressRetirement::Path(value))=>{assert!(Arc::ptr_eq(&path_alias,&value));returned_path=Some(value)},Some(stable_address::RevisionAddressRetirement::Source(value))=>{assert!(Arc::ptr_eq(&alias,&value));returned_source=Some(value)},None=>()}}
   assert!(returned_path.is_some() && returned_source.is_some());assert!(cursor.next_close_bytes(&frames).unwrap().is_none());let mut output=None;assert_eq!(cursor.close_one(&mut frames,1,usize::MAX,&mut output).unwrap(),(0,0));return result
  },stable::StableRevisionStatus::Progress=>assert_eq!(work,1),}}
 panic!("stable address did not complete")
}
fn located_address(expr:&str,cached:&XlsxCellValue)->cell_address::XlsxCellAddress {
 let root=worksheet(expr,cached);let mut locator=target::CellTargetCursor::default();
 assert!(matches!(locator.advance(&root,2,2,0),Ok((0,target::CellTargetStatus::Progress))));
 let path=loop {let (work,status)=locator.advance(&root,2,2,1).unwrap();assert!(work<=1);match status {target::CellTargetStatus::Found(position)=>break position.path,target::CellTargetStatus::Missing=>panic!("cell missing"),_=>()}};
 assert_eq!(path,[4,0,1]);let namespace=locator.namespace(&root).unwrap().to_owned();
 let mut revision=RevisionAddressCursor::default();let mut hash=RevisionHashStream::default();let mut frames=vec![RevisionTreeFrame::default()];let mut budget=1;let mut saw_minimum=false;
 loop {let (work,status)=revision.advance(&mut hash,&root,&path,&mut frames,budget).unwrap();assert!(work<=budget);match status {
  RevisionTreeStatus::NeedBudget(needed)=>{assert!(needed>1);saw_minimum=true;budget=needed;},RevisionTreeStatus::NeedFrames(needed)=>frames.resize(needed,RevisionTreeFrame::default()),RevisionTreeStatus::Complete=>break,_=>()}}
 assert!(saw_minimum);let revision=stable_revision(&root,&path);assert_eq!(revision,hash.revision());if expr=="1+1" && *cached==XlsxCellValue::Number(-999.0){assert_eq!(revision,"d7ee92fd71edb6f5");}
 let part="xl/worksheets/sheet1.xml";let buffers=address_output::CellAddressBuffers{part:String::with_capacity(part.len()),namespace:String::with_capacity(namespace.len()),local:String::with_capacity(1),revision:String::with_capacity(16),path:Vec::with_capacity(3)};
 let mut output=match address_output::CellAddressOutput::new(buffers,path,part.len(),namespace.len()){Ok(output)=>output,Err(_)=>panic!("address buffers refused")};assert!(output.take_ready().is_none());let mut copy=1;
 loop {let (work,bytes,status)=output.advance(part,&namespace,&revision,1,copy).unwrap();assert!(work<=1&&bytes<=copy);match status {
  address_output::AddressOutputStatus::NeedCopyBytes(required)=>{assert_eq!((work,bytes),(0,0));copy=required},address_output::AddressOutputStatus::Ready=>break,_=>copy=1}}
 let result=output.take_ready().unwrap();assert_eq!(output.advance(part,&namespace,&revision,1,1).unwrap(),(0,0,address_output::AddressOutputStatus::Taken));assert!(output.take_ready().is_none());result
}
fn address_output_cases(){
 let part="x/😀.xml";let namespace="urn:ä";let revision="d7ee92fd71edb6f5";let path=[4,0,1];
 let buffers=address_output::CellAddressBuffers{part:String::with_capacity(part.len()),namespace:String::with_capacity(namespace.len()),local:String::with_capacity(1),revision:String::with_capacity(16),path:Vec::with_capacity(3)};
 let mut output=match address_output::CellAddressOutput::new(buffers,path,part.len(),namespace.len()){Ok(output)=>output,Err(_)=>panic!()};let mut saw_unicode=false;let mut saw_path=false;
 loop {let (work,bytes,status)=output.advance(part,namespace,revision,1,1).unwrap();assert!(work<=1&&bytes<=1);match status {
  address_output::AddressOutputStatus::NeedCopyBytes(n)=>{assert_eq!((work,bytes),(0,0));assert_eq!(output.advance(part,namespace,revision,1,n-1).unwrap(),(0,0,address_output::AddressOutputStatus::NeedCopyBytes(n)));let (work,bytes,_)=output.advance(part,namespace,revision,1,n).unwrap();assert_eq!((work,bytes),(1,n));saw_unicode|=n==4;saw_path|=n==std::mem::size_of::<usize>();},
  address_output::AddressOutputStatus::Ready=>break,_=>()}}
 let address=output.take_ready().unwrap();assert_eq!(address.part_path,part);assert_eq!(address.namespace_uri,namespace);assert_eq!(address.revision,revision);assert_eq!(address.node_path,path);assert!(saw_unicode&&saw_path);
 let short=address_output::CellAddressBuffers{part:String::new(),namespace:String::new(),local:String::new(),revision:String::new(),path:vec![]};let (owners,reason)=match address_output::CellAddressOutput::new(short,path,part.len(),namespace.len()){Err(value)=>value,Ok(_)=>panic!()};assert_eq!(reason,"cell address buffers are not admitted");assert_eq!(owners.part.capacity(),0);
 for cut in 0..40 {let buffers=address_output::CellAddressBuffers{part:String::with_capacity(part.len()),namespace:String::with_capacity(namespace.len()),local:String::with_capacity(1),revision:String::with_capacity(16),path:Vec::with_capacity(3)};let mut staged=match address_output::CellAddressOutput::new(buffers,path,part.len(),namespace.len()){Ok(value)=>value,Err(_)=>panic!()};let mut ready=false;for _ in 0..cut {if staged.advance(part,namespace,revision,1,8).unwrap().2==address_output::AddressOutputStatus::Ready {ready=true;break;}}if !ready {assert!(staged.take_ready().is_none());}let owners=staged.into_parts();assert!(owners.part.capacity()>=part.len()&&owners.path.capacity()>=3);}
 let buffers=address_output::CellAddressBuffers{part:String::with_capacity(part.len()),namespace:String::with_capacity(namespace.len()),local:String::with_capacity(1),revision:String::with_capacity(16),path:Vec::with_capacity(3)};let mut invalid=match address_output::CellAddressOutput::new(buffers,path,part.len(),namespace.len()){Ok(value)=>value,Err(_)=>panic!()};let mut rejected=false;for _ in 0..100 {if invalid.advance(part,namespace,"g7ee92fd71edb6f5",1,8).is_err(){rejected=true;break;}}assert!(rejected);assert!(invalid.take_ready().is_none());let owners=invalid.into_parts();assert!(owners.part.capacity()>=part.len());

}
fn revision_cancellation_cases(){
 use std::sync::Arc;
 for cut in [0,1,64,256,512,1024] {let root=worksheet("1+1",&XlsxCellValue::Number(-999.0));let owner=Arc::new(StableXmlArena::new(&root));let alias=Arc::clone(&owner);let path:Arc<[usize]>=Arc::from([4usize,0,1]);let path_alias=Arc::clone(&path);let mut cursor=stable_address::StableRevisionAddressCursor::new(owner,path);let mut frames=vec![];let mut hash=RevisionHashStream::default();let mut used=0;
  for _ in 0..10_000 {if used>=cut {break;}let (work,status)=cursor.advance(&mut hash,&mut frames,1).unwrap();used+=work;match status {stable::StableRevisionStatus::NeedFrames(n)=>frames.resize(n,None),stable::StableRevisionStatus::Complete=>break,_=>()}}
  cursor.begin_close();let mut source=false;let mut path=false;
  while let Some(bytes)=cursor.next_close_bytes(&frames).unwrap(){let mut returned=None;assert_eq!(cursor.close_one(&mut frames,1,bytes-1,&mut returned).unwrap(),(0,0));assert_eq!(cursor.close_one(&mut frames,1,bytes,&mut returned).unwrap(),(1,bytes));match returned {Some(stable_address::RevisionAddressRetirement::Source(value))=>{assert!(Arc::ptr_eq(&alias,&value));source=true},Some(stable_address::RevisionAddressRetirement::Path(value))=>{assert!(Arc::ptr_eq(&path_alias,&value));path=true},None=>()}}
  assert!(source&&path&&frames.iter().all(Option::is_none));assert!(cursor.advance(&mut hash,&mut frames,1).is_err());
 }
}
fn coordinate_cases(){
 let root=worksheet("1+1",&XlsxCellValue::Number(-999.0));
 for (row,col,expected) in [(2,1,Some([4,0,0])),(2,2,Some([4,0,1])),(2,0,None)] {
  let mut cursor=target::CellTargetCursor::default(); let found=loop {let (work,status)=cursor.advance(&root,row,col,1).unwrap();assert!(work<=1);match status {target::CellTargetStatus::Found(position)=>break Some(position.path),target::CellTargetStatus::Missing=>break None,_=>()}};assert_eq!(found,expected);
 }
 let a=located_address("1+1",&XlsxCellValue::Number(-999.0));let b=located_address("1+1",&XlsxCellValue::Number(-998.0));assert_ne!(a.revision,b.revision);
}
fn scan(text:&str)->(Vec<lexer::NumericToken>,lexer::LexerStatus) {
 let mut cursor=lexer::NumericLexer::default(); let mut tokens=vec![];
 assert!(matches!(cursor.advance(text,0),Ok((0,lexer::LexerStatus::Progress))));
 for _ in 0..100_000 {let (work,status)=cursor.advance(text,1).unwrap();assert!(work<=1);match status {
  lexer::LexerStatus::Token(token)=>tokens.push(token),
  lexer::LexerStatus::Complete | lexer::LexerStatus::NeedGeneral | lexer::LexerStatus::Invalid=>{assert_eq!(cursor.advance(text,1).unwrap(),(0,status));return (tokens,status)},_=>()}}
 panic!("lexer did not terminate")
}
fn storage_sum(storage:compiler::CompileStorage)->usize {storage.formula+storage.operators+storage.program}
fn close_compiler(owner:&mut compiler::NumericCompileOwner)->usize {
 owner.begin_close(); let mut freed=0;
 for _ in 0..100_000 {let demand=owner.next_close().unwrap();
  if let compiler::CompileClose::Release(bytes)=demand {let before=owner.storage().unwrap();assert_eq!(owner.close(1,bytes-1).unwrap(),(0,0,demand));assert_eq!(owner.storage().unwrap(),before);}
  assert_eq!(owner.close(0,usize::MAX).unwrap().0,0);
  let (work,bytes,status)=owner.close(1,usize::MAX).unwrap();assert!(work<=1);freed+=bytes;
  if status==compiler::CompileClose::Complete {assert_eq!(owner.storage().unwrap(),compiler::CompileStorage::default());assert_eq!(owner.advance(1).unwrap(),(0,compiler::CompileStatus::Closed));owner.begin_close();assert_eq!(owner.close(1,usize::MAX).unwrap(),(0,0,compiler::CompileClose::Complete));return freed;}
 } panic!("compiler did not close")
}
fn compile_numeric(text:&str)->Result<Vec<NumericInstruction>,()> {
 let demand=compiler::NumericCompileOwner::demand(text.len()).unwrap();
 let formula=text.to_owned(); let operators=Vec::with_capacity(text.len());let program=Vec::with_capacity(text.len());
 let mut owner=match compiler::NumericCompileOwner::new(formula,operators,program){Ok(owner)=>owner,Err(_)=>panic!("funded compile storage refused")};
 let initial=owner.storage().unwrap();assert!(initial.formula>=demand.formula && initial.operators>=demand.operators && initial.program>=demand.program);
 assert_eq!(owner.advance(0).unwrap(),(0,compiler::CompileStatus::Progress));
 for _ in 0..100_000 {let (work,status)=owner.advance(1).unwrap();assert!(work<=1);match status {
  compiler::CompileStatus::Ready=>{let output=owner.take_ready().unwrap();let transferred=output.capacity()*std::mem::size_of::<NumericInstruction>();let freed=close_compiler(&mut owner);assert_eq!(storage_sum(initial),freed+transferred);return Ok(output)},
  compiler::CompileStatus::NeedGeneral|compiler::CompileStatus::Invalid=>{let freed=close_compiler(&mut owner);assert_eq!(storage_sum(initial),freed);return Err(())},_=>()}}
 panic!("numeric compiler did not terminate")
}
fn cancellation_cases(){
 let text="1+2*3-(4/5)";let mut probe=match compiler::NumericCompileOwner::new(text.to_owned(),Vec::with_capacity(text.len()),Vec::with_capacity(text.len())){Ok(owner)=>owner,Err(_)=>panic!()};let initial=probe.storage().unwrap();let mut total=0;
 loop {let (work,status)=probe.advance(1).unwrap();total+=work;if status==compiler::CompileStatus::Ready {break;}} assert_eq!(close_compiler(&mut probe),storage_sum(initial));
 for stop in 0..=total {
  let mut owner=match compiler::NumericCompileOwner::new(text.to_owned(),Vec::with_capacity(text.len()),Vec::with_capacity(text.len())){Ok(owner)=>owner,Err(_)=>panic!()};let initial=owner.storage().unwrap();let mut charged=0;
  for _ in 0..1000 {if charged>=stop {break;}let (work,status)=owner.advance(1).unwrap();charged+=work;if status==compiler::CompileStatus::Ready {break;}}
  assert_eq!(close_compiler(&mut owner),storage_sum(initial));assert!(owner.take_ready().is_none());
 }
 let text="1+2";let (mut owner,reason)=match compiler::NumericCompileOwner::new(text.to_owned(),Vec::new(),Vec::new()){Err(value)=>value,Ok(_)=>panic!("unfunded storage accepted")};assert_eq!(reason,"numeric compile storage is not admitted");let initial=owner.storage().unwrap();assert_eq!(close_compiler(&mut owner),storage_sum(initial));
}
fn composed(text:&str,cached:XlsxCellValue)->Option<XlsxMutation> {
 let program=compile_numeric(text).expect("numeric compilation failed"); let calculated=eval(&program);
 let (computed,kind,cache_text)=match calculated {
  NumericStatus::Value(NumericValue::Number(n))=>(selection::ComputedCache::Number(n),mutation::CacheKind::Number(n),None),
  NumericStatus::Value(NumericValue::Boolean(b))=>(selection::ComputedCache::Boolean(b),mutation::CacheKind::Boolean(b),None),
  NumericStatus::Value(NumericValue::Empty)=>(selection::ComputedCache::Number(0.0),mutation::CacheKind::Number(0.0),None),
  NumericStatus::Failure(Fail::Excel(error))=>(selection::ComputedCache::Error(error),mutation::CacheKind::Error{bytes:error.len()},Some(error)),
  _=>panic!("unexpected calculator failure"),
 };
 let mut select=selection::CacheSelectionCursor::default(); let decision=loop {let (work,status)=select.advance(Some(&cached),selection::CacheEvaluation::Value(computed),&[],1);assert!(work<=1);if let selection::CacheSelectionStatus::Complete(result)=status {break result;}};
 if !decision.changed {return None;}
 assert!(!decision.incomplete);
 let address=located_address(text,&cached);
 let demand=mutation::CacheMutationCursor::demand(text.len(),Some(kind));
 let mut out=match mutation::CacheMutationCursor::new(address,String::with_capacity(demand.expression_bytes),String::with_capacity(demand.text_bytes),Some(Box::new(XlsxCellValue::Empty)),text.len(),Some(kind)){Ok(out)=>out,Err(_)=>panic!("funded output refused")};
 loop {let (work,copied,status)=out.advance(text,cache_text,1,4).unwrap();assert!(work<=1&&copied<=4);if status==mutation::CacheMutationStatus::Ready {break;}}
 out.take_ready()
}
fn actual(text:&str,cached:XlsxCellValue)->Vec<XlsxRecalculatedCell>{
 let workbook=XlsxWorkbook{sheets:vec![XlsxSheet{name:"S".into(),cells:vec![XlsxCell{row:1,col:0,value:XlsxCellValue::Formula{expr:text.into(),cached:Some(Box::new(cached))}}]}],shared_strings:vec![]};recalculate_workbook(&workbook)
}
fn lexer_cases(){
 use lexer::{LexerStatus as S,NumericToken as T};
 assert_eq!(scan(" 1.2e-3 + .5E+2"),(vec![T::Number(0.0012),T::Plus,T::Number(50.0)],S::Complete));
 assert_eq!(scan("\u{2003}true + FALSE"),(vec![T::Boolean(true),T::Plus,T::Boolean(false)],S::Complete));
 assert_eq!(scan("1..2").1,S::Invalid); assert_eq!(scan("1e+").1,S::NeedGeneral);
 assert_eq!(scan("TRUE()").1,S::NeedGeneral); assert_eq!(scan("A1+2").1,S::NeedGeneral);
 assert_eq!(scan(&"1".repeat(65)).1,S::NeedGeneral);
 for text in ["1.2e-3 + .5E+2","true+FALSE"] {assert!(parse_formula(text).is_some());}
 for text in ["1..2","1e+"] {assert!(parse_formula(text).is_none());}
}
fn parser_cases(){
 for text in ["1+","()","2(3)","1 2","1+)","((1)","1)",""] {assert!(compile_numeric(text).is_err(),"{text}");assert!(parse_formula(text).is_none(),"{text}");}
 for text in ["2^3^2","-2^2","50%*2","-(2+3)%","2^-3^2","--1"] {let program=compile_numeric(text).unwrap();let (mut builder,mut nodes,pending)=build(parse_formula(text).unwrap());let mut owner=builder.seal(&mut nodes,&pending).unwrap();let oracle=lower(&owner);assert_eq!(program,oracle,"{text}");while !owner.close(1).1 {}}
}
fn parser_generated_cases(){
 let atoms=["1","-2","+3","4%","(1+2)","-(2+3)%","TRUE",".5"];
 for left in atoms {for op in ["+","-","*","/","^"] {for right in atoms {
  let text=format!("{left}{op}{right}"); let program=compile_numeric(&text).unwrap();
  let (mut builder,mut nodes,pending)=build(parse_formula(&text).unwrap()); let mut owner=builder.seal(&mut nodes,&pending).unwrap();
  assert_eq!(program,lower(&owner),"{text}"); while !owner.close(1).1 {}
 }}}
}
fn composition_cases(){
 for (text,expected) in [CASES] {
  let old=XlsxCellValue::Number(-999.0); let actual=actual(text,old.clone()); assert_eq!(actual.len(),1);assert_eq!(actual[0].cached,XlsxCellValue::Number(expected));
  let Some(XlsxMutation::SetCell(mutation))=composed(text,old) else {panic!("missing output")};
  assert_eq!(mutation.value,XlsxCellValue::Formula{expr:text.into(),cached:Some(Box::new(actual[0].cached.clone()))});assert_eq!(mutation.node,None);
 }
 assert!(actual("1+1",XlsxCellValue::Number(2.0)).is_empty());assert!(composed("1+1",XlsxCellValue::Number(2.0)).is_none());
 assert!(actual("1+1",XlsxCellValue::Number(2.0000000000005)).is_empty());assert!(composed("1+1",XlsxCellValue::Number(2.0000000000005)).is_none());
 assert_eq!(actual("1+1",XlsxCellValue::Number(2.000000001)).len(),1);assert!(composed("1+1",XlsxCellValue::Number(2.000000001)).is_some());
 let old=XlsxCellValue::Number(5.0);let actual=actual("1/0",old.clone());let Some(XlsxMutation::SetCell(result))=composed("1/0",old) else {panic!("missing error cache")};
 assert_eq!(result.value,XlsxCellValue::Formula{expr:"1/0".into(),cached:Some(Box::new(actual[0].cached.clone()))});assert_eq!(actual[0].cached,XlsxCellValue::Error("#DIV/0!".into()));
 println!("composed retained numeric cache matched real calculator and neutral fixture");
}
'''.replace("CASES",rows)
tests=tests.replace("pub fn run(){",composition+"\npub fn run(){ address_output_cases(); revision_cancellation_cases(); coordinate_cases(); cancellation_cases(); lexer_cases(); parser_cases(); parser_generated_cases(); composition_cases();",1)
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as folder:
 path=Path(folder); source_path=path/"composition.rs"; binary=path/"composition"; source_path.write_text(header+"pub mod tests {"+tests)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(source_path),"-o",str(binary)],check=True,timeout=45)
 subprocess.run([str(binary)],check=True,timeout=30)
