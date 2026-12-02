"""🧪 Assemble production cursor slices with small package and XML stubs."""
from pathlib import Path
import runpy

root = Path.cwd()
ticket = Path(__file__).parent
runpy.run_path(str(ticket / "xlsx-workbook-discovery-harness.py"))
header = (ticket / "🗑️generated/xlsx-workbook-discovery-harness.rs").read_text().split("#[cfg(test)] mod tests")[0]
source = next(p for p in (root / "✏️s").rglob("🧭️cell-address/🦀️.rs") if "pub struct WorksheetRelationshipCursor" in p.read_text()).read_text()
start = source.rfind("#[derive", 0, source.index("pub struct WorksheetRelationshipCursor"))
end = source.index("/// 📦️ Incremental first-match", start)
header = header.replace("pub rel_type: String, pub target: String", "pub id: String, pub rel_type: String, pub target: String")
header = header.replace("pub fn groups(&self)", "pub fn owner_count(&self) -> usize { self.0.len() } pub fn groups(&self)")
header += source[start:end]
header += chr(10) + '#[path = ' + chr(34) + str((ticket / 'xlsx-worksheet-relationship-stage.rs').resolve()) + chr(34) + '] mod worksheet_stage;' + chr(10)
tests = r'''
#[cfg(test)] mod tests {
use super::*;
fn node(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode { XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name,value)| Attribute { name: (*name).into(), value: (*value).into() }).collect(), children } }
fn snapshot() -> XlsxSnapshot {
 let workbook = node("workbook", &[("xmlns","sml"),("xmlns:r","rel")], vec![node("sheets", &[], vec![node("sheet", &[("name","Ä"),("r:id","rId1")], vec![])])]);
 let worksheet = node("worksheet", &[("xmlns","sml-strict")], vec![]);
 XlsxSnapshot { opc: OpcPackage { relationships: opc::Relationships(vec![
  ("".into(), vec![opc::Relationship { id: "root".into(), rel_type: "transitional".into(), target: "xl/workbook.xml".into() }]),
  ("xl/workbook.xml".into(), vec![opc::Relationship { id: "rId1".into(), rel_type: "worksheet".into(), target: "worksheets/ü.xml".into() }])]) },
  xml_parts: vec![Part { path: "xl/workbook.xml".into(), document: Document { root: Some(workbook) } }, Part { path: "xl/worksheets/ü.xml".into(), document: Document { root: Some(worksheet) } }] }
}
fn resolve(snapshot: &XlsxSnapshot, id: &str) -> Result<(usize, Vec<u8>), &'static str> {
 let mut c=worksheet_stage::WorksheetDiscoveryCursor::default(); let mut path=vec![];
 assert!(matches!(c.advance(snapshot,b"xl/workbook.xml",id,&mut path,0),Ok((0,worksheet_stage::WorksheetDiscoveryStatus::Progress))));
 for _ in 0..4000 { let (work,status)=c.advance(snapshot,b"xl/workbook.xml",id,&mut path,1)?; assert!(work<=1); match status {
  worksheet_stage::WorksheetDiscoveryStatus::NeedPathBytes(n) => { assert_eq!(work,0); path.resize(n,0); },
  worksheet_stage::WorksheetDiscoveryStatus::Complete { part_index } => { let result=c.worksheet_path(&path).unwrap().to_vec(); assert!(matches!(c.advance(snapshot,b"xl/workbook.xml",id,&mut path,1), Ok((0,worksheet_stage::WorksheetDiscoveryStatus::Complete { .. })))); return Ok((part_index,result)); }, _ => () } }
 panic!("did not finish")
}
#[test] fn one_unit_resolves_first_sheet_target_and_strict_root() {
 let snapshot=snapshot(); assert_eq!(resolve(&snapshot,"rId1").unwrap(),(1,"xl/worksheets/ü.xml".as_bytes().to_vec()));
}
#[test] fn integrates_workbook_discovery_to_worksheet() {
 let snapshot=snapshot(); let mut book=stage::WorkbookDiscoveryCursor::default(); let mut path=vec![]; let mut found=false;
 for _ in 0..4000 { let (work,status)=book.advance(&snapshot,&mut path,1).unwrap(); assert!(work<=1); match status {
  stage::WorkbookDiscoveryStatus::NeedPathBytes(n) => path.resize(n,0),
  stage::WorkbookDiscoveryStatus::Sheet { name, relationship_id } => { assert_eq!(name,"Ä"); let owner=book.workbook_path(&path).unwrap(); assert_eq!(owner,b"xl/workbook.xml"); let mut child=worksheet_stage::WorksheetDiscoveryCursor::default(); let mut out=vec![]; for _ in 0..4000 { match child.advance(&snapshot,owner,relationship_id,&mut out,1).unwrap().1 { worksheet_stage::WorksheetDiscoveryStatus::NeedPathBytes(n) => out.resize(n,0), worksheet_stage::WorksheetDiscoveryStatus::Complete { part_index } => { assert_eq!(part_index,1); found=true; break; }, _ => () } } },
  stage::WorkbookDiscoveryStatus::Complete => break, _ => () } }
 assert!(found);
}
#[test] fn openpyxl_fixture_path_matches() {
 let mut snapshot=snapshot(); snapshot.opc.relationships.0[1].1[0].target="/xl/worksheets/sheet1.xml".into(); snapshot.xml_parts[1].path="xl/worksheets/sheet1.xml".into();
 assert_eq!(resolve(&snapshot,"rId1").unwrap(),(1,b"xl/worksheets/sheet1.xml".to_vec()));
}
#[test] fn missing_relationship_and_invalid_namespace_refuse() {
 let mut snapshot=snapshot(); assert_eq!(resolve(&snapshot,"missing"),Err("worksheet relationship missing"));
 snapshot.xml_parts[1].document.root=Some(node("worksheet",&[("xmlns","foreign")],vec![])); assert_eq!(resolve(&snapshot,"rId1"),Err("invalid worksheet root"));
}
#[test] fn first_duplicate_id_and_part_win_like_projection() {
 let mut snapshot=snapshot(); snapshot.opc.relationships.0[1].1.push(opc::Relationship { id:"rId1".into(),rel_type:"worksheet".into(),target:"other.xml".into() });
 snapshot.xml_parts.push(Part {path:"xl/worksheets/ü.xml".into(),document:Document {root:None}});
 assert_eq!(resolve(&snapshot,"rId1").unwrap().0,1);
}
}
'''
out = ticket / "🗑️generated/xlsx-worksheet-relationship-harness.rs"
out.write_text(header + tests)
print(out)
