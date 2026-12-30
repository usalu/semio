import json,subprocess
from pathlib import Path
from xml.dom import minidom
here=Path(__file__).parent
base=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
vocab=(base/"🧬️schema/🗣️vocabulary/🦀️.rs").read_text(); model="semio_s_artifact_stdio_xml::schema::snapshot::XmlNode"
helpers=vocab[vocab.index("pub fn namespace_scope("):vocab.index("/// 🔗️ The namespaces a workbook part binds")]
positions=vocab[vocab.index("#[derive(Clone, Copy)]\npub enum WorksheetAxis"):vocab.index("/// 🧭️ Positions every row")]
number=(base/"🧬️schema/💡️inferences/🔢️number-format/🦀️.rs").read_text()
helpers+=number[number.index("fn attribute<"):number.index("fn built_in(")]+number[number.index("fn document_scope("):number.index("fn style_document")]
protected=(base/"🧬️schema/🗣️vocabulary/workbook-protection.rs").read_text();protected=protected[protected.index("pub fn workbook_structure_locked"):]
style=(base/"🧬️schema/💡️inferences/🔢️number-format/🎨️inherited-style/🦀️.rs").read_text();style=style[style.index("const NAMESPACES"):style.index("/// 🧮 Resolves explicit cell style")]
impl=(base/"🧬️schema/💡️inferences/🔢️number-format/cell-protection.rs").read_text();impl=impl[impl.index("fn unlocked_worksheet_styles("):]
helpers=(helpers+positions+protected).replace(model,"XmlNode")
q=lambda s:json.dumps(s,ensure_ascii=False)
def node(n):
 if n.nodeType==n.ELEMENT_NODE:
  attrs=",".join("("+q(n.attributes.item(i).name)+","+q(n.attributes.item(i).value)+")" for i in range(n.attributes.length));children=",".join(node(c) for c in n.childNodes if c.nodeType==c.ELEMENT_NODE)
  return "xml("+q(n.tagName)+",&["+attrs+"],vec!["+children+"])"
 return "XmlNode::Text"
f=json.loads((base/"✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/protected-worksheet.json").read_text())
preamble=r"""
use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug)] struct XmlAttr{name:String,value:String}
#[derive(Clone,Debug)] enum XmlNode{Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},Text}
fn xml(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(n,v)|XmlAttr{name:(*n).into(),value:(*v).into()}).collect(),children}}
const SML_NS:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const SML_NS_STRICT:&str="http://purl.oclc.org/ooxml/spreadsheetml/main";
const XLSX_MAX_ROW:u32=1048576;const XLSX_MAX_COLUMN:u32=16383;
struct XlsxSnapshot{styles:XmlNode} impl XlsxSnapshot{fn workbook_part_path(&self)->Option<String>{Some("workbook".into())}}
fn style_document<'a>(s:&'a XlsxSnapshot,_:&str)->Result<Option<&'a XmlNode>,String>{Ok(Some(&s.styles))}
"""
checks=r"""
let c=|v:Vec<(u32,u32)>|checker::first_locked_worksheet_cell(&snapshot,&sheet,v);
assert_eq!(c(vec![(1,0)]).unwrap(),Some((1,0)));
for p in [(1,1),(1,2),(2,0),(2,1)]{assert_eq!(c(vec![p]).unwrap(),None,"{p:?}");}
assert_eq!(c(vec![(4,2)]).unwrap(),None);assert_eq!(c(vec![(3,0)]).unwrap(),Some((3,0)));
assert_eq!(c(vec![(2,0),(1,0)]).unwrap(),Some((1,0)));
let mut plain=sheet.clone();if let XmlNode::Element{children,..}=&mut plain{children.retain(|n|!matches!(n,XmlNode::Element{name,..} if name=="sheetProtection"));}assert_eq!(checker::first_locked_worksheet_cell(&snapshot,&plain,vec![(1,0)]).unwrap(),None);
let mut duplicate=sheet.clone();if let XmlNode::Element{children,..}=&mut duplicate{for n in children{if let XmlNode::Element{name,children:rows,..}=n{if name=="sheetData"{if let XmlNode::Element{children:cells,..}=&mut rows[0]{cells.push(xml("c",&[("r","A1"),("s","1")],vec![]));}}}}}assert!(checker::first_locked_worksheet_cell(&snapshot,&duplicate,vec![(1,0)]).is_err());
let mut duplicate=sheet.clone();if let XmlNode::Element{children,..}=&mut duplicate{for n in children{if let XmlNode::Element{name,children:rows,..}=n{if name=="sheetData"{rows.push(xml("row",&[("r","1"),("s","1"),("customFormat","1")],vec![]));}}}}assert!(checker::first_locked_worksheet_cell(&snapshot,&duplicate,vec![(1,0)]).is_err());
assert!(c(vec![(0,0)]).is_err());

let mut override_sheet=sheet.clone();if let XmlNode::Element{children,..}=&mut override_sheet{for n in children{if let XmlNode::Element{name,children:rows,..}=n{if name=="sheetData"{if let XmlNode::Element{children:cells,..}=&mut rows[1]{if let XmlNode::Element{attrs,..}=&mut cells[0]{attrs.push(XmlAttr{name:"s".into(),value:"0".into()});}}}}}}assert_eq!(checker::first_locked_worksheet_cell(&snapshot,&override_sheet,vec![(2,0)]).unwrap(),Some((2,0)));
let mut row_over=sheet.clone();if let XmlNode::Element{children,..}=&mut row_over{for n in children{if let XmlNode::Element{name,children:rows,..}=n{if name=="sheetData"{rows.push(xml("row",&[("r","4"),("s","0"),("customFormat","1")],vec![]));rows.reverse();}}}}assert_eq!(checker::first_locked_worksheet_cell(&snapshot,&row_over,vec![(4,2)]).unwrap(),Some((4,2)));
let mut invalid=sheet.clone();if let XmlNode::Element{children,..}=&mut invalid{for n in children{if let XmlNode::Element{name,children:rows,..}=n{if name=="sheetData"{if let XmlNode::Element{children:cells,..}=&mut rows[0]{if let XmlNode::Element{attrs,..}=&mut cells[1]{for attr in attrs{if attr.name=="s"{attr.value="bad".into();}}}}}}}}assert!(checker::first_locked_worksheet_cell(&snapshot,&invalid,vec![(1,1)]).is_err());

"""
rust="\n".join([preamble,helpers,"mod inherited_style{use super::*;use std::ops::Range;",style,"}","mod checker{use super::*;",impl,"}","#[test] fn targeted(){let snapshot=XlsxSnapshot{styles:"+node(minidom.parseString(f["styles"]).documentElement)+"};let sheet="+node(minidom.parseString(f["worksheet"]).documentElement)+";",checks,"}"])
out=here/"🗑️generated/targeted-protection-probe";r=subprocess.run(["rustc","--edition","2021","--test","-","-o",str(out)],input=rust,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],capture_output=True,text=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
