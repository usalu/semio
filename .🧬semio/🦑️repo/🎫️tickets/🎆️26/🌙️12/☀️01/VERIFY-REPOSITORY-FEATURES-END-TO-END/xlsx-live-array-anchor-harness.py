"""🧪 Compare live retained array anchor with extracted cold construction."""
from pathlib import Path
import ast,shutil,subprocess,tempfile
ticket=Path(__file__).parent
repo=Path.cwd()
old=(ticket/"audit-xlsx-array-anchor.py").read_text()
tree=ast.parse(old)
values={n.targets[0].id:ast.literal_eval(n.value) for n in tree.body if isinstance(n,ast.Assign) and len(n.targets)==1 and isinstance(n.targets[0],ast.Name) and n.targets[0].id in ("stubs",)}
stubs=values["stubs"]
stubs=stubs.replace("use std::borrow::Cow;", "extern crate self as semio_s_artifact_stdio_xml;\npub mod schema { pub mod snapshot { pub use crate::{XmlAttr,XmlNode}; } }\nuse std::borrow::Cow;")
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
source=next(root.rglob("🧮️cell-nodes/🦀️.rs")).read_text()
helper=source[source.index("pub fn text_element("):source.index("/// 🔎️ The typed value the cell element")]
a=source.index("pub fn new_cell(");helper+="\n"+source[a:source.index("\n}",a)+2]
inventory=next(root.rglob("📚️inventory/🦀️.rs")).read_text()
a=inventory.index("pub fn qualified_like(");qualified=inventory[a:inventory.index("\n}",a)+2]
child=next(root.rglob("🗣️vocabulary/🧮️array-anchor/🦀️.rs")).resolve()
test=r'''
use anchor::{ArrayAnchorCursor,ArrayAnchorParts};
fn parts(name:&str,expr:&str)->ArrayAnchorParts{ArrayAnchorParts {
 cell_name:name.into(),formula_name:qualified_like(name,"f"),
 reference:XmlAttr{name:"r".into(),value:"B3".into()},array_type:XmlAttr{name:"t".into(),value:"array".into()},array_ref:XmlAttr{name:"ref".into(),value:"B3:C4".into()},
 expression:expr.into(),cell_attrs:Vec::with_capacity(1),formula_attrs:Vec::with_capacity(2),formula_children:Vec::with_capacity(1),cell_children:Vec::with_capacity(1)}}
fn baseline(name:&str,expr:&str)->XmlNode{
 let mut node=new_cell(name.into(),&[],"","B3",&XlsxCellValue::Formula{expr:expr.into(),cached:None}).unwrap();
 let XmlNode::Element{children,..}=&mut node else {panic!()};let XmlNode::Element{attrs,..}=&mut children[0] else {panic!()};
 set_attr(attrs,"t",Some("array".into()));set_attr(attrs,"ref",Some("B3:C4".into()));node
}
fn main(){
 for name in ["c","x:c"]{for expr in ["SUM(A1:A3)","λ".repeat(8192).as_str()]{
  let input=parts(name,expr);let ptr=input.expression.as_ptr();let mut c=ArrayAnchorCursor::new(input).ok().unwrap();
  assert!(!c.advance(0).unwrap());for _ in 0..5{c.advance(1).unwrap();}assert!(c.advance(0).unwrap());
  let mut out=None;assert!(c.finish(&mut out).unwrap());let out=out.unwrap();assert_eq!(out,baseline(name,expr));
  let XmlNode::Element{children,..}=&out else{panic!()};let XmlNode::Element{children,..}=&children[0] else{panic!()};let XmlNode::Text{text}=&children[0] else{panic!()};assert_eq!(text.as_ptr(),ptr);
  for cut in 0..=5 {let input=parts(name,expr);let ptr=input.expression.as_ptr();let mut c=ArrayAnchorCursor::new(input).ok().unwrap();for _ in 0..cut{c.advance(1).unwrap();}
   c.begin_close();assert!(c.advance(1).is_err());let mut returned=None;if cut>0 {assert!(!c.close_step(0).unwrap());assert!(c.take_parts(&mut returned).is_err());}
   for step in (0..cut).rev(){assert_eq!(c.close_step(1).unwrap(),step==0);}assert!(c.close_step(0).unwrap());assert!(c.take_parts(&mut returned).unwrap());
   let recovered=returned.unwrap();assert_eq!(recovered.expression,expr);assert_eq!(recovered.expression.as_ptr(),ptr);
   assert!(recovered.cell_attrs.is_empty()&&recovered.formula_attrs.is_empty()&&recovered.formula_children.is_empty()&&recovered.cell_children.is_empty());
  }
 }}
 for slot in 0..4 {let mut invalid=parts("c","1");match slot {0=>invalid.cell_attrs=Vec::new(),1=>invalid.formula_attrs=Vec::new(),2=>invalid.formula_children=Vec::new(),_=>invalid.cell_children=Vec::new()};let ptr=invalid.expression.as_ptr();let invalid=ArrayAnchorCursor::new(invalid).err().unwrap();assert_eq!(invalid.expression.as_ptr(),ptr);}
 println!("actual anchor: cold parity, original bytes and all one-unit close prefixes passed");
}
'''
with tempfile.TemporaryDirectory(prefix="anchor-live-",dir=ticket/"🗑️generated") as d:
 source=Path(d)/"law.rs";exe=Path(d)/"law"
 source.write_text(stubs+"\n"+qualified+"\n"+helper+"\n"+"mod anchor{\n"+child.read_text().replace("#[derive(semio_framework_value::RetireOwned)]\n","")+"}\n"+test)
 subprocess.run([shutil.which("rustc"),"--edition=2021",str(source),"-o",str(exe)],check=True,timeout=30)
 subprocess.run([str(exe)],check=True,timeout=30)
