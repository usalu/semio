import json
from pathlib import Path

root = Path.cwd()
base = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address'
source = (base / '🦀️.rs').read_text()
names = (base.parents[1] / "🗣️vocabulary/🏷️qualified-names/🦀️.rs").read_text()
names = names[names.index('/// 🏷️ Incrementally splits'):]
attrs = source[source.index('/// 🏷️ Resumable selection of a sheet'):source.index('/// 📄️ Resumable selection of the first named')]
cursor = base / '🔎️worksheet-cells/🦀️.rs'
out = Path(__file__).parent / '🗑️generated/xlsx-sheet-data-proof.rs'
cases = json.loads((Path(__file__).parent / 'xlsx-sheet-data-proof-cases.json').read_text())
case_rows = ','.join(f'({json.dumps(c["namespace"])}, {c["preceding"]}, {c.get("index", 0)}, {str("error" in c).lower()})' for c in cases)
out.write_text('''#![allow(dead_code)]
#[derive(Clone, Debug)] struct XmlAttr { name: String, value: String }
#[derive(Clone, Debug)] enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text }
const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 0] = [];
const SPREADSHEETML_NAMESPACES: [&str; 2] = ["http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main"];
#[derive(Clone, Copy)] enum WorksheetAxis { Rows, Columns(u32) }
impl WorksheetAxis { fn coordinate(self, _: Option<&str>, previous: Option<u32>) -> Result<u32, String> { Ok(previous.unwrap_or(0) + 1) } }
#[derive(Clone, Copy, Debug, Default)] struct WorksheetCoordinateCursor;
impl WorksheetCoordinateCursor {
 fn advance(&mut self, _: WorksheetAxis, _: &str, _: usize) -> (usize, bool) { unreachable!() }
 fn position(&self, _: WorksheetAxis, _: &str) -> Result<u32, String> { unreachable!() }
}
''' + names + attrs + f'\n#[path = "{cursor}"] mod cells;\n' + '''
fn element(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
 XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name,value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
}
fn main() {
 const NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
 const STRICT: &str = "http://purl.oclc.org/ooxml/spreadsheetml/main";
 for (ns, preceding, expected, invalid) in CASES {
   let mut children = (0..preceding).map(|_| XmlNode::Text).collect::<Vec<_>>();
   children.push(element("sheetData", &[], vec![]));
   let root = element("worksheet", &[("xmlns",ns)], children);
   let mut cursor = cells::WorksheetCellCursor::default();
   assert!(cursor.sheet_data_index(&root).is_err());
   loop { let (work,status) = cursor.advance(&root, 4).unwrap(); assert!(work <= 4); if status == cells::WorksheetCellStatus::Complete { break } }
   if invalid { assert_eq!(cursor.sheet_data_index(&root).unwrap_err(), "worksheet root is not a SpreadsheetML worksheet element"); }
   else { assert_eq!(cursor.sheet_data_index(&root).unwrap(), expected); }
 }
 let root = element("worksheet", &[("xmlns",NS)], vec![XmlNode::Text]);
 let mut cursor = cells::WorksheetCellCursor::default();
 loop { if cursor.advance(&root, 4).unwrap().1 == cells::WorksheetCellStatus::Complete { break } }
 assert_eq!(cursor.sheet_data_index(&root).unwrap_err(), "worksheet has no SpreadsheetML sheetData element");
 println!("neutral retained sheetData proofs passed");
}
'''.replace('CASES', '[' + case_rows + ']'))
