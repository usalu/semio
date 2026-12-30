'''🔗 Exercise the composed original-source cursor with neutral workbook fixtures.'''
from pathlib import Path
import json
import subprocess
from lxml import etree
from openpyxl.utils.cell import range_boundaries

here=Path(__file__).parent
script=here/"workbook-discovery-native.py"
scope={"__file__":str(script)}
exec(script.read_text().split("\ntests=r",1)[0], scope)
base=scope["base"]
selection=base/"🧬️schema/📘️workbook-selection"
pin=base/"📌️worksheet-pin"
fixture=json.loads((pin/"🧪️tests/open-link-source.json").read_text())
q=lambda value:json.dumps(value,ensure_ascii=False)
trans="http://schemas.openxmlformats.org/officeDocument/2006/relationships"
strict="http://purl.oclc.org/ooxml/officeDocument/relationships"
trans_main="http://schemas.openxmlformats.org/spreadsheetml/2006/main"
strict_main="http://purl.oclc.org/ooxml/spreadsheetml/main"
mocks=r'''
const REL_TYPE_OFFICE_DOCUMENT:&str="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument";
const REL_TYPE_OFFICE_DOCUMENT_STRICT:&str="http://purl.oclc.org/ooxml/officeDocument/relationships/officeDocument";
const REL_TYPE_WORKSHEET:&str="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet";
const REL_TYPE_WORKSHEET_STRICT:&str="http://purl.oclc.org/ooxml/officeDocument/relationships/worksheet";
const TRANSITIONAL_HYPERLINK:&str="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink";
const STRICT_HYPERLINK:&str="http://purl.oclc.org/ooxml/officeDocument/relationships/hyperlink";
const R_NS:&str="http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const R_NS_STRICT:&str="http://purl.oclc.org/ooxml/officeDocument/relationships";
#[derive(Clone,Copy,PartialEq,Eq)] pub enum OpcTargetMode{Internal,External}
pub struct OpcRelationship{pub id:String,pub rel_type:String,pub target:String,pub target_mode:OpcTargetMode}
pub struct Relationships{rows:Vec<(String,Vec<OpcRelationship>)>}
impl Relationships{fn groups(&self)->impl Iterator<Item=(&String,&Vec<OpcRelationship>)>{self.rows.iter().map(|(a,b)|(a,b))}fn as_rows(&self)->&Vec<(String,Vec<OpcRelationship>)>{&self.rows}}
pub struct OpcPackage{pub relationships:Relationships}
pub mod opc{pub use crate::{RelationshipTargetCursor,OpcRelationship,OpcTargetMode,OpcPackage};}
pub trait XmlPartPaths{fn part_path_at(&self,index:usize)->Option<&str>;}
pub mod workbook_source{use super::*;pub trait WorkbookXmlPart{fn part_path(&self)->&str;fn root_element(&self)->Option<&XmlNode>;}pub trait WorkbookPartStorage{type Part:WorkbookXmlPart;fn opc_package(&self)->&OpcPackage;fn xml_part_at(&self,index:usize)->Option<&Self::Part>;}impl<S:WorkbookPartStorage> XmlPartPaths for S{fn part_path_at(&self,index:usize)->Option<&str>{self.xml_part_at(index).map(WorkbookXmlPart::part_path)}}}
pub struct Document{root:Option<XmlNode>}
pub struct Part{path:String,document:Document}
impl workbook_source::WorkbookXmlPart for Part{fn part_path(&self)->&str{&self.path}fn root_element(&self)->Option<&XmlNode>{self.document.root.as_ref()}}
pub struct XlsxSnapshot{opc:OpcPackage,xml_parts:Vec<Part>}
impl workbook_source::WorkbookPartStorage for XlsxSnapshot{type Part=Part;fn opc_package(&self)->&OpcPackage{&self.opc}fn xml_part_at(&self,index:usize)->Option<&Part>{self.xml_parts.get(index)}}
#[derive(Clone,Copy,PartialEq,Eq)] enum WindowSelection{Pinned,Navigator,WorkbookDefault}
struct OpenLinkIntent{sheet:String,sheet_name:String}
impl OpenLinkIntent{fn area(&self)->Option<((u32,u32),(u32,u32))>{Some(((1,0),(1,0)))}}
'''
root=scope["root"]
sheets=root[root.index("/// 📚️ Resumable selection"):root.index("/// 🏷️ Resumable selection")]
owner=(selection/"relationship-owner.rs").read_text()
owner=owner[owner.index("/// 📁 Selects"):owner.index("/// 🔗️ Incremental owner and relationship-ID")]
def strip(path):
    return "\n".join(line for line in path.read_text().splitlines() if not line.startswith(("use crate::","use semio_s_artifact_stdio_xlsx_base_vocabulary","use semio_s_artifact_stdio_xml","use semio_s_artifact_stdio_zip_opc","//!")))
stages=[strip(selection/name).split("\n#[cfg(test)]",1)[0] for name in ["exact-text.rs","exact-attribute.rs","active-tab.rs","sheet-visibility.rs","hyperlink-area.rs","hyperlink-entries.rs","hyperlink-id.rs","hyperlink-relationship.rs"]]
source=(pin/"open-link-source.rs").read_text()
source=source[source.index("const PATH_BYTES:"):].replace("semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::XmlNode","XmlNode")
checks=[]
for case in fixture["cases"]:
    ns=strict_main if case["strict"] else trans_main
    rel=strict if case["strict"] else trans
    root=etree.Element("{%s}worksheet"%ns,nsmap={None:ns,"r":rel})
    for group in case["groups"]:
        e=etree.SubElement(root,"{%s}hyperlinks"%ns)
        for link in group:
            attrs={"ref":link["ref"]}
            if link["id"] is not None: attrs["{%s}id"%rel]=link["id"]
            etree.SubElement(e,"{%s}hyperlink"%ns,attrs)
    groups=root.findall("{%s}hyperlinks"%ns)
    matches=[]
    for group in groups:
        for link in group:
            try: bounds=range_boundaries(link.get("ref"))
            except ValueError: continue
            if bounds==(1,1,1,1): matches.append(link)
    expected=case["expected"]
    if expected is not None:
        assert case["state"] is None and len(groups)==1 and len(matches)==1
        hits=[r for r in case["links"] if r["id"]==matches[0].get("{%s}id"%rel)]
        assert len(hits)==1 and hits[0]["type"]=="hyperlink" and hits[0]["mode"]=="External" and hits[0]["target"]==expected
    children=[]
    for group in case["groups"]:
        links=[]
        for link in group:
            attrs=[f'("ref",{q(link["ref"])})']
            if link["id"] is not None: attrs.append(f'("r:id",{q(link["id"])})')
            links.append(f'xml("hyperlink",&[{",".join(attrs)}],vec![])')
        children.append(f'xml("hyperlinks",&[],vec![{",".join(links)}])')
    sheet_attrs=['("name","Sheet 1")','("r:id","rId1")']
    if case["state"] is not None:sheet_attrs.append(f'("state",{q(case["state"])})')
    rows=",".join(f'rel({q(r["id"])},{q(rel+"/"+r["type"])},{q(r["target"])},OpcTargetMode::{r["mode"]})' for r in case["links"])
    target="None" if expected is None else f'Some({q(expected)})'
    checks.append(f'check({q(ns)},{q(rel)},&[{",".join(sheet_attrs)}],vec![{",".join(children)}],vec![{rows}],{target});')
tests=r'''
fn rel(id:&str,kind:&str,target:&str,mode:OpcTargetMode)->OpcRelationship{OpcRelationship{id:id.into(),rel_type:kind.into(),target:target.into(),target_mode:mode}}
fn check(ns:&str,rns:&str,sheet_attrs:&[(&str,&str)],links:Vec<XmlNode>,rels:Vec<OpcRelationship>,expected:Option<&str>){
 let workbook=xml("workbook",&[("xmlns",ns),("xmlns:r",rns)],vec![xml("sheets",&[],vec![xml("sheet",sheet_attrs,vec![])])]);
 let worksheet=xml("worksheet",&[("xmlns",ns),("xmlns:r",rns)],links);
 let root_kind=if ns==SML_NS_STRICT{REL_TYPE_OFFICE_DOCUMENT_STRICT}else{REL_TYPE_OFFICE_DOCUMENT};
 let sheet_kind=if ns==SML_NS_STRICT{REL_TYPE_WORKSHEET_STRICT}else{REL_TYPE_WORKSHEET};
 let snapshot=XlsxSnapshot{opc:OpcPackage{relationships:Relationships{rows:vec![("".into(),vec![rel("root",root_kind,"xl/workbook.xml",OpcTargetMode::Internal)]),("xl/workbook.xml".into(),vec![rel("rId1",sheet_kind,"worksheets/sheet1.xml",OpcTargetMode::Internal)]),("xl/worksheets/sheet1.xml".into(),rels)]}},xml_parts:vec![Part{path:"xl/workbook.xml".into(),document:Document{root:Some(workbook)}},Part{path:"xl/worksheets/sheet1.xml".into(),document:Document{root:Some(worksheet)}}]};
 let intent=OpenLinkIntent{sheet:"rId1".into(),sheet_name:"Sheet 1".into()}; let mut c=OpenLinkSourceCursor::new(&intent,WindowSelection::WorkbookDefault).unwrap();
 let mut ready=false;let mut error=false;
 for _ in 0..200000{match c.advance(&snapshot,&intent){Ok(OpenLinkSourceStep::Progress)=>{},Ok(OpenLinkSourceStep::Ready)=>{ready=true;break},Err(_)=>{error=true;break}}}
 assert!(ready||error);assert_eq!(c.target(&snapshot),expected);
}
'''
pre=scope["pre"]
text="\n".join([pre,mocks,scope["names"],scope["attribute"],sheets,scope["relationship"],scope["part"],scope["target"],owner,"mod workbook_entries{"+(selection/"workbook-entries.rs").read_text()+"}","mod workbook_discovery{"+(selection/"workbook-discovery.rs").read_text().split("\n#[cfg(test)]")[0]+"}","use workbook_discovery::{WorkbookDiscoveryCursor,WorkbookDiscoveryStep};",*stages,source,tests,"fn main(){",*checks,"}"])
out=here/"🗑️generated";out.mkdir(exist_ok=True)
generated=out/"open-link-source.rs";generated.write_text(text)
rustc=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
subprocess.run([rustc,"--edition=2024","-Awarnings","-o",out/"open-link-source",generated],check=True)
subprocess.run([out/"open-link-source"],check=True)
print(f"{len(checks)} composed source and independent XML/spreadsheet cases passed")
