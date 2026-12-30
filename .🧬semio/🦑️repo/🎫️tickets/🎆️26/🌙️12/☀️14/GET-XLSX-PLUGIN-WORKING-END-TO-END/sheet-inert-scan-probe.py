import json,subprocess
from pathlib import Path
from xml.dom import minidom
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base');schema=base/'🧬️schema';ticket=Path(__file__).parent
read=lambda p:p.read_text()
def between(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
names=read(schema/'🗣️vocabulary/🏷️qualified-names/🦀️.rs').split('\n',1)[1].replace('use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;','')
selection=read(schema/'📘️workbook-selection/📦️packages/🦀️rust/🦀️.rs')
attribute=between(selection,'#[derive(Clone, Copy, Debug, Default)]\npub struct WorksheetAttributeCursor','/// 📄️ Resumable selection of the first named')
vocab=read(schema/'🗣️vocabulary/🦀️.rs'); axis=between(vocab,'#[derive(Clone, Copy)]\npub enum WorksheetAxis','/// 🧩️ Carries the logical coordinate')
revision=read(schema/'🗣️vocabulary/🧭️revision/🦀️.rs');revision=between(revision,'pub trait XmlRevisionView','/// 🔤️ A resumable length-prefixed')
cell=read(schema/'📘️workbook-selection/worksheet-cells.rs').split('\n',1)[1];cell=cell[cell.index('/// 📍️ The raw child path'):].split('\n#[cfg(test)]')[0]
formula=read(schema/'🗣️vocabulary/formula-classifier.rs');formula=formula[formula.index('/// 🏷️ Physical formula shape'):].split('\n#[cfg(test)]')[0]
gate=read(schema/'📘️workbook-selection/sheet-inert.rs');gate=gate[gate.index('#[derive(Default)]'):].split('\n#[cfg(test)]')[0]
fixture=json.loads((schema/'📘️workbook-selection/🧪️tests/sheet-inert-gate.json').read_text())
def q(s):return json.dumps(s,ensure_ascii=False)
def node(n):
 if n.nodeType==n.ELEMENT_NODE:
  attrs=','.join('('+q(n.attributes.item(i).name)+','+q(n.attributes.item(i).value)+')' for i in range(n.attributes.length));children=','.join(node(c) for c in n.childNodes)
  return 'xml('+q(n.tagName)+',&['+attrs+'],vec!['+children+'])'
 if n.nodeType==n.CDATA_SECTION_NODE:return 'XmlNode::CData{text:'+q(n.data)+'.into()}'
 if n.nodeType==n.TEXT_NODE:return 'XmlNode::Text{text:'+q(n.data)+'.into()}'
 return 'XmlNode::Other'
preamble='''
const XLSX_MAX_COLUMN:u32=16383;const XLSX_MAX_ROW:u32=1048576;
const SML_NS:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";const SML_NS_STRICT:&str="http://purl.oclc.org/ooxml/spreadsheetml/main";const SPREADSHEETML_NAMESPACES:[&str;2]=[SML_NS,SML_NS_STRICT];const OFFICE_RELATIONSHIP_NAMESPACES:[&str;2]=["urn:r1","urn:r2"];
#[derive(Debug)]pub struct Attr{name:String,value:String}#[derive(Debug)]pub enum XmlNode{Element{name:String,attrs:Vec<Attr>,children:Vec<XmlNode>},Text{text:String},CData{text:String},Other}
fn xml(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(n,v)|Attr{name:(*n).into(),value:(*v).into()}).collect(),children}}
'''
checks=[]
for case in fixture['cases']:
 root=node(minidom.parseString(case['xml']).documentElement);want='true' if case['eligible'] else 'false';checks.append('{let root='+root+';let mut scan=SheetInertScan::default();for _ in 0..100_000{if scan.decision().is_some(){break}scan.advance(&root).unwrap();}assert_eq!(scan.decision().unwrap(),'+want+','+q(case['name'])+');}')
gate_full=read(schema/'📘️workbook-selection/sheet-inert.rs').split('\n#[cfg(test)]')[0]
preamble += '\nextern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;extern crate self as semio_s_artifact_stdio_xml;pub mod schema{pub mod snapshot{pub use crate::XmlNode;}}pub mod revision{pub use crate::MaterializedRevisionView;}pub mod worksheet_cells{pub use crate::{WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus};}\n'
source='\n'.join([preamble,names,attribute,axis,revision,cell,formula,'mod lower {'+gate_full+'}','use lower::SheetInertScan;','#[test] fn fixture_vectors(){'+''.join(checks)+'}'])
out=ticket/'🗑️generated/sheet-inert-scan-probe'
r=subprocess.run(['rustc','--crate-name','sheet_inert_scan','--edition','2021','--test','-','-o',str(out)],input=source,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
