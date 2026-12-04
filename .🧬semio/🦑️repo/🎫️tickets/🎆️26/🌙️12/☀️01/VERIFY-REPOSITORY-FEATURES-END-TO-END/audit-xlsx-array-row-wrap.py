"""🧪 Verify reversible insertion of a completed array cell under a new row."""
import ast
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.dom.minidom as xml

ticket = Path(__file__).parent
root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
owner = next(root.rglob("🧵️retained-source/🦀️.rs")).parent / "array-row-wrap.rs"
tree = ast.parse((ticket / "audit-xlsx-array-anchor-lexemes.py").read_text())
support = next(ast.literal_eval(n.value) for n in tree.body if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and n.targets[0].id == "support")
cases = [
    '<row xmlns="urn:worksheet" r="52"><c r="A52"><f t="array" ref="A52:A54">1+2</f></c></row>',
    '<s:row xmlns:s="urn:worksheet" r="2"><s:c r="B2"><s:f t="array" ref="B2:B4">A2:A4*3</s:f></s:c></s:row>',
    '<s:row xmlns:s="urn:worksheet" r="1048576"><s:c r="XFD1048576"><s:f t="array" ref="XFD1048576">1</s:f></s:c></s:row>',
]
rows=[]
for case in cases:
    row=xml.parseString(case).documentElement
    cell=row.firstChild
    formula=cell.firstChild
    rows.append([row.tagName,row.getAttribute("r"),cell.tagName,cell.getAttribute("r"),formula.tagName,formula.getAttribute("ref"),formula.firstChild.data])
shape = r'''
pub struct XmlAttr{pub name:String,pub value:String}
pub enum XmlNode{Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},Text{text:String}}
'''
law = r'''
use owner::FundedArrayRow;
fn attr(name:&str,value:&str)->XmlAttr{XmlAttr{name:name.into(),value:value.into()}}
fn fixture(case:[&str;7])->(Option<XmlNode>,Option<XmlNode>,usize){
 let [row,r,cell,reference,formula,range,expression]=case;
 let staging=Some(XmlNode::Element{name:row.into(),attrs:vec![attr("r",r)],children:Vec::with_capacity(1)});
 let text=expression.to_owned();
 let identity=text.as_ptr() as usize;
 let slot=Some(XmlNode::Element{name:cell.into(),attrs:vec![attr("r",reference)],children:vec![
  XmlNode::Element{name:formula.into(),attrs:vec![attr("t","array"),attr("ref",range)],children:vec![XmlNode::Text{text}]}
 ]});
 (staging,slot,identity)
}
fn main(){
 for case in CASES {
  let (mut row,mut slot,original)=fixture(case);
  let mut owner=FundedArrayRow::default();
  let d=FundedArrayRow::demand();
  let mut short=RetainedAllocationEffect::new(1,d.copy_bytes-1,1);
  assert_eq!(owner.attach(&mut row,&mut slot,&mut short).unwrap().progress(),RetainedCloneProgress::default());
  assert!(row.is_some()&&slot.is_some());
  let before=ALLOCS.load(Ordering::Relaxed);
  let mut paid=RetainedAllocationEffect::new(1,d.copy_bytes,1);
  assert_eq!(owner.attach(&mut row,&mut slot,&mut paid).unwrap().progress().copied_bytes,d.copy_bytes);
  assert_eq!(paid.work,1);
  assert_eq!(ALLOCS.load(Ordering::Relaxed),before);
  assert!(row.is_none());
  let Some(XmlNode::Element{name:row_name,attrs:row_attrs,children})=slot.as_ref() else{panic!("missing staged row")};
  let [XmlNode::Element{name:cell,attrs:cell_attrs,children}]=children.as_slice() else{panic!("missing staged cell")};
  let [XmlNode::Element{name:formula,attrs,children}]=children.as_slice() else{panic!("missing staged formula")};
  let [XmlNode::Text{text}]=children.as_slice() else{panic!("missing staged text")};
  assert_eq!([row_name.as_str(),row_attrs[0].value.as_str(),cell.as_str(),cell_attrs[0].value.as_str(),formula.as_str(),attrs[1].value.as_str(),text.as_str()],case);
  assert_eq!(text.as_ptr() as usize,original);
  let (mut other_row,mut other_cell,_)=fixture(case);
  let mut other=FundedArrayRow::default();
  let mut turn=RetainedAllocationEffect::new(1,d.copy_bytes,1);
  other.attach(&mut other_row,&mut other_cell,&mut turn).unwrap();
  let mut wrong=RetainedAllocationEffect::new(1,d.copy_bytes,1);
  assert!(owner.detach(&mut row,&mut other_cell,&mut wrong).is_err());
  assert_eq!(wrong.work,0);
  let mut short=RetainedAllocationEffect::new(1,d.copy_bytes-1,1);
  assert_eq!(owner.detach(&mut row,&mut slot,&mut short).unwrap().progress(),RetainedCloneProgress::default());
  let before=ALLOCS.load(Ordering::Relaxed);
  let mut paid=RetainedAllocationEffect::new(1,d.copy_bytes,1);
  assert_eq!(owner.detach(&mut row,&mut slot,&mut paid).unwrap().progress().copied_bytes,d.copy_bytes);
  assert_eq!(paid.work,1);
  assert_eq!(ALLOCS.load(Ordering::Relaxed),before);
  let Some(XmlNode::Element{children,..})=row.as_ref() else{panic!("missing original row fields")};
  assert!(children.is_empty()&&children.capacity()>=1);
  let Some(XmlNode::Element{children,..})=slot.as_ref() else{panic!("missing original cell")};
  let [XmlNode::Element{children,..}]=children.as_slice() else{panic!("missing original formula")};
  let [XmlNode::Text{text}]=children.as_slice() else{panic!("missing original expression")};
  assert_eq!(text.as_ptr() as usize,original);
 }
 println!("Verified three independent missing-row XML shapes and bounded reversible original-cell transfer.");
}
'''
with tempfile.TemporaryDirectory(prefix="array-row-wrap-", dir=ticket / "🗑️generated") as work:
    place=Path(work)
    code=place/"law.rs"
    binary=place/("law.exe" if __import__("sys").platform=="win32" else "law")
    hosted='mod owner { use crate::XmlNode;\n'
    if owner.exists():
        hosted += "\n".join(l for l in owner.read_text().splitlines() if not l.startswith(("//!","use semio_s_artifact_stdio_xlsx_base_model::")))
    fixture="const CASES:[[&str;7];3]=" + json.dumps(rows) + ";\n"
    code.write_text(support + shape + hosted + "\n}\n" + fixture + law)
    subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(code),"-o",str(binary)],check=True,timeout=30)
    subprocess.run([str(binary)],check=True,timeout=10)
