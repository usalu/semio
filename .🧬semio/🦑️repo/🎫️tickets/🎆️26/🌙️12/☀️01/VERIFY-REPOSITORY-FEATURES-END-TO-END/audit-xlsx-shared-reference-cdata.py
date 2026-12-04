"""🧪 Verify real shared-string inventory and shift against OpenPyXL XML semantics."""
from pathlib import Path
from xml.etree import ElementTree as ET
import json, shutil, subprocess, tempfile
from openpyxl.worksheet._reader import WorkSheetParser
T=Path(__file__).parent
b=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
a=next(b.rglob("📚️inventory/🦀️.rs")).read_text();i=a.index("pub fn collect_references(");j=a.index("\n/// 📄️ One logical sheet",i);collect=a[i:j]
a=next(b.rglob("🔤️shared-string-reference/🦀️.rs")).read_text();shift=a[a.index("fn reference_children_leaf("):]
ns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"
for case in json.loads((T/"xlsx-shared-reference-cdata-cases.json").read_text()):
 xml=f'<c xmlns="{ns}" r="A1" t="s"><v>{case["value_xml"]}</v></c>'
 parser=WorkSheetParser(None,[str(i) for i in range(12)]);assert parser.parse_cell(ET.fromstring(xml))["value"]==str(case["index"])
 shifted=f'<c xmlns="{ns}" r="A1" t="s"><v>{case["index"]+1}</v></c>'
 assert parser.parse_cell(ET.fromstring(shifted))["value"]==str(case["index"]+1)

header=r'''
#[derive(Clone,Debug)] struct Attr{name:String,value:String}
#[derive(Clone,Debug)] enum XmlNode{Element{name:String,attrs:Vec<Attr>,children:Vec<XmlNode>},Text{text:String},CData{text:String},Comment}
#[derive(Debug)] enum XmlNodeDiff{Element(XmlElementDiff),Text{text:Option<String>},Replace{node:Option<XmlNode>}}
#[derive(Debug)] struct XmlElementDiff{name:Option<String>,attributes:Option<()>,children:Option<XmlChildrenDiff>}
#[derive(Debug)] struct XmlChildrenDiff{removed:Vec<usize>,modified:Vec<XmlChildModified>,added:Vec<()>}
#[derive(Debug)] struct XmlChildModified{index:usize,diff:XmlNodeDiff}
fn namespace_scope(s:&[(String,String)],_:&XmlNode)->Vec<(String,String)>{s.to_vec()}
fn element_matches(n:&XmlNode,_:&[(String,String)],_:&[&str],name:&str)->Result<bool,String>{Ok(matches!(n,XmlNode::Element{name:n,..} if n==name))}
fn el(name:&str,attrs:Vec<Attr>,children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs,children}}
'''
main=r'''
fn apply(node:&mut XmlNode,diff:XmlNodeDiff){match diff{XmlNodeDiff::Text{text:Some(value)}=>match node{XmlNode::Text{text}=>*text=value,_=>panic!()},XmlNodeDiff::Replace{node:Some(value)}=>*node=value,XmlNodeDiff::Element(d)=>{let XmlNode::Element{children,..}=node else{panic!()};for change in d.children.unwrap().modified{apply(&mut children[change.index],change.diff)}},_=>panic!()}}
fn main(){
 for (children,expected) in [(vec![XmlNode::CData{text:"1".into()}],1),(vec![XmlNode::Text{text:"1".into()},XmlNode::CData{text:"0".into()}],10)]{
 let cell=el("c",vec![Attr{name:"t".into(),value:"s".into()}],vec![el("v",vec![],children)]);let mut refs=vec![];collect_references(&cell,&[],"ns",&mut refs).unwrap();assert_eq!(refs,vec![expected]);
 let diff=shift_shared_string_references(&cell,&[],"ns",&|n|n+1).unwrap().unwrap();let mut changed=cell.clone();apply(&mut changed,diff);let mut refs=vec![];collect_references(&changed,&[],"ns",&mut refs).unwrap();assert_eq!(refs,vec![expected+1]);assert!(shift_shared_string_references(&cell,&[],"ns",&|n|n).unwrap().is_none());
 }
}
'''
with tempfile.TemporaryDirectory(dir=T/"🗑️generated") as d:
 src=Path(d)/"law.rs";exe=Path(d)/"law";src.write_text(header+collect+shift+main)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True)
 subprocess.run([str(exe)],check=True)
print("OpenPyXL and actual inventory/shift accept CDATA and mixed shared-string indices")
