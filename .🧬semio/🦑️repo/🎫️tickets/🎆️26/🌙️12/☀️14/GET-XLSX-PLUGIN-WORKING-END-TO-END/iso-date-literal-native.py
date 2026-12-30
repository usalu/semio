import json,subprocess
from pathlib import Path
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base')
v=base/'🧬️schema/🗣️vocabulary'
qualified=(v/'🏷️qualified-names/🦀️.rs').read_text().split('use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;',1)[1]
revision=(v/'🧭️revision/🦀️.rs').read_text()
revision=revision[revision.index('pub trait XmlRevisionView'):revision.index('/// 🔤️ A resumable length-prefixed')]
codec=(v/'📅️iso-date/🦀️.rs').read_text().split('#[cfg(test)]')[0].replace('//!','//',1)
literal=(base/'✏️editor/🧵️retained-source/reference-literal.rs').read_text().replace('//!','//',1)
literal=literal.split('\n',2)[2].split('#[cfg(test)]')[0]
law=json.loads((base/'🧬️schema/🧪️tests/🔬️unit/iso-date.json').read_text())
support=r'''
#[derive(Clone,Debug)] pub struct XmlAttr { pub name:String,pub value:String }
#[derive(Clone,Debug)] pub enum XmlNode { Element { name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode> },Text{text:String},CData{text:String} }
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod vocabulary {
 pub use crate::{WorksheetQualifiedNameCursor,WorksheetNamespaceCursor};
 pub mod iso_date { pub use crate::{parse_xlsx_iso_date,XlsxIsoEpoch}; }
 pub mod revision { pub use crate::{XmlNode,XmlRevisionView,MaterializedRevisionView}; }
}}}}}}
fn element(name:&str,attrs:Vec<XmlAttr>,children:Vec<XmlNode>)->XmlNode { XmlNode::Element{name:name.into(),attrs,children} }
fn cell(text:&str,formula:bool)->XmlNode {
 let cut=text.len()/2; let mut children=Vec::new();
 if formula { children.push(element("f",vec![],vec![])); }
 children.push(element("v",vec![],vec![XmlNode::Text{text:text[..cut].into()},XmlNode::CData{text:text[cut..].into()}]));
 element("worksheet",vec![XmlAttr{name:"xmlns".into(),value:"http://schemas.openxmlformats.org/spreadsheetml/2006/main".into()}],
 vec![element("sheetData",vec![],vec![element("row",vec![],vec![element("c",vec![XmlAttr{name:"t".into(),value:"d".into()}],children)])])])
}
fn run(text:&str,epoch:Option<XlsxIsoEpoch>,formula:bool)->LiteralStatus {
 let root=cell(text,formula);let mut cursor=LiteralCellCursor::new([0,0,0]);
 for _ in 0..10000 { cursor.advance_with_epoch(&root,"http://schemas.openxmlformats.org/spreadsheetml/2006/main",epoch).unwrap();if cursor.status()!=LiteralStatus::Progress{return cursor.status()} }
 panic!("literal did not finish")
}
'''
test=r'''
#[test] fn paid_leaf_respects_epoch_and_invalid_input(){
 assert_eq!(run(DATE,Some(XlsxIsoEpoch::Calendar1900),false),LiteralStatus::Number(SERIAL1900));
 assert_eq!(run(DATE,Some(XlsxIsoEpoch::Calendar1904),false),LiteralStatus::Number(SERIAL1904));
 assert_eq!(run(DATE,None,false),LiteralStatus::Unsupported);
 assert_eq!(run(OFFSET,Some(XlsxIsoEpoch::Calendar1900),false),LiteralStatus::Unsupported);
 assert_eq!(run(INVALID,Some(XlsxIsoEpoch::Calendar1900),false),LiteralStatus::Unsupported);
 assert_eq!(run(DATE,Some(XlsxIsoEpoch::Calendar1900),true),LiteralStatus::Unresolved);
}
'''
for key in ['offset','invalid','date']:test=test.replace(key.upper(),json.dumps(law[key]))
for key in ['serial1900','serial1904']:test=test.replace(key.upper(),str(law[key])+'.0')
out=Path(__file__).parent/'🗑️generated/iso-date-literal-native'
r=subprocess.run(['rustc','--crate-name','iso_literal','--edition','2021','--test','-','-o',str(out)],input=support+qualified+revision+codec+literal+test,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],capture_output=True,text=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
