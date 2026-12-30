from pathlib import Path
import subprocess
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base')
source=(base/'✏️editor/🧮️workbook-formulas/cache-fragments.rs').read_text()
chunk=source[source.index('#[derive(Default)]\nstruct Cursor'):source.index('/// 🧷 Holds the selected')]
names=(base/'🧬️schema/🗣️vocabulary/🏷️qualified-names/🦀️.rs').resolve()
ticket=Path(__file__).parent
preamble=r'''extern crate self as semio_s_artifact_stdio_xml;
mod schema { pub mod snapshot {
#[derive(Default)] pub struct XmlAttr { pub name:String,pub value:String }
pub enum XmlNode { Element { name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode> }, Text { text:String } }
} }
use schema::snapshot::{XmlNode,XmlAttr};
#[path="NAMES"] mod names;
use names::{WorksheetQualifiedNameCursor,WorksheetNamespaceCursor};
#[derive(Debug)] struct ValueError; fn fault()->ValueError{ValueError}
fn child(n:&XmlNode,i:usize)->Option<&XmlNode>{match n{XmlNode::Element{children,..}=>children.get(i),_=>None}}
fn node(n:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode { XmlNode::Element{name:n.into(),attrs:attrs.iter().map(|(n,v)|XmlAttr{name:(*n).into(),value:(*v).into()}).collect(),children} }
'''.replace('NAMES',str(names))
tests=r'''
#[test] fn neutral_xml_shapes_and_shadowed_namespaces() {
 let ns="http://schemas.openxmlformats.org/spreadsheetml/2006/main";
 let strict="http://purl.oclc.org/ooxml/spreadsheetml/main";
 for case in 0..9 { let uri=if case==5{strict}else{ns}; let mut attrs=vec![]; let f=||node("f",&[],vec![]); let v=||node("v",&[],vec![]); let i=||node("is",&[],vec![]);
 let children=match case{0=>vec![f(),v()],1=>{attrs.push(("t","inlineStr"));vec![f(),i()]},2=>vec![f()],3=>vec![f(),node("x:v",&[("xmlns:x","urn:foreign")],vec![]),v()],4=>vec![f(),node("v",&[("xmlns","urn:foreign")],vec![]),v()],5=>{attrs.push(("t","e"));vec![f(),v()]},6=>vec![f(),v(),v()],7=>vec![v(),i()],_=>{attrs.push(("xmlns:z","urn:foreign"));attrs.push(("t","e"));vec![node("z:v",&[],vec![]),v()]}};
 let root=node("worksheet",&[("xmlns",uri)],vec![node("sheetData",&[],vec![node("row",&[],vec![node("c",&attrs,children)])])]);let mut cursor=Cursor::default();let mut err=false;for _ in 0..10000{if cursor.phase==8{break}if cursor.advance(&root,[0,0,0],uri).is_err(){err=true;break}}
 assert_eq!(err,(case==6||case==7),"case {case}");if !err{assert_eq!(cursor.phase,8);assert_eq!(cursor.value,match case{0|5|8=>Some(1),3|4=>Some(2),_=>None});assert_eq!(cursor.inline,if case==1{Some(1)}else{None});assert_eq!(cursor.type_attribute,if case==1||case==5{Some(0)}else if case==8{Some(1)}else{None});} }
}
#[test] fn missing_cell_and_wrong_dialect_refused() {let root=node("worksheet",&[("xmlns","urn:wrong")],vec![node("sheetData",&[],vec![node("row",&[],vec![node("c",&[],vec![])])])]);let mut a=Cursor::default();assert!(a.advance(&root,[0,1,0],"urn:wrong").is_err());let mut b=Cursor::default();assert!((0..10000).any(|_|b.advance(&root,[0,0,0],"urn:expected").is_err()));}
'''
output=ticket/'🗑️generated/cache-fragments-probe'
result=subprocess.run(['rustc','--crate-name','cache_fragment_probe','--edition','2021','--test','-','-o',str(output)],input=preamble+chunk+tests,text=True,capture_output=True)
if result.returncode: print(result.stderr);raise SystemExit(result.returncode)
result=subprocess.run([str(output)],text=True,capture_output=True);print(result.stdout);print(result.stderr);raise SystemExit(result.returncode)
