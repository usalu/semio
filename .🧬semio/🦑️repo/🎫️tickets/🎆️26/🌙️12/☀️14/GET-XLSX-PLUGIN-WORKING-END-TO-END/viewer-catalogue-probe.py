"""Compare the packed worksheet catalogue with openpyxl and count its source reads."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
from zipfile import ZipFile
from lxml import etree
from openpyxl import load_workbook

ticket = Path(__file__).parent
base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
model = base / "🧬️schema"
source = (model / "💡️inferences/📘️workbook/🦀️.rs").read_text()
vocabulary = (model / "🗣️vocabulary/🦀️.rs").read_text()
score = lambda text, start, end: text[text.index(start):text.index(end, text.index(start))]
namespace = score(vocabulary, "pub fn namespace_scope", "/// 🔗️ The namespaces a workbook part binds").replace("semio_s_artifact_stdio_xml::schema::snapshot::", "")
constants = "\n".join(line for line in vocabulary.splitlines() if line.startswith(("pub const SML_NS:", "pub const SML_NS_STRICT:", "pub const R_NS:", "pub const R_NS_STRICT:")))
workbook = score(source, "const SPREADSHEETML_NAMESPACES", "fn shared_strings_from_xml")
sheet_parser = score(source, "fn workbook_sheets_from_xml", "//#endregion 🔖️WorkbookXml").replace("    let bad =", "    SHEET_READS.fetch_add(1, Ordering::Relaxed);\n    let bad =", 1)
catalogue = score(source, "pub fn project_worksheet_index", "#[derive(Clone, Copy)]\nstruct WorksheetRowCheckpoint")

fixture = base / "📌️worksheet-pin/🧪️tests/🧫️fixtures/active-tab.xlsx"
third_party = load_workbook(fixture)
names = third_party.sheetnames
visible = [sheet.sheet_state == "visible" for sheet in third_party.worksheets]
active = third_party.index(third_party.active)
with ZipFile(fixture) as archive:
    root = etree.fromstring(archive.read("xl/workbook.xml"))

def string(value):
    return json.dumps(value, ensure_ascii=False)

def tree(element, declare=False):
    key = etree.QName(element)
    name = f"{element.prefix}:{key.localname}" if element.prefix else key.localname
    attrs = []
    inherited = {} if declare else element.getparent().nsmap
    attrs.extend(("xmlns" if prefix is None else f"xmlns:{prefix}", value) for prefix, value in element.nsmap.items() if inherited.get(prefix) != value)
    for name_key, value in element.attrib.items():
        attr = etree.QName(name_key)
        prefix = next((prefix for prefix, uri in element.nsmap.items() if uri == attr.namespace and prefix), None)
        attrs.append((f"{prefix}:{attr.localname}" if prefix else attr.localname, value))
    attributes = ",".join(f"({string(key)},{string(value)})" for key, value in attrs)
    children = ",".join(tree(child) for child in element if isinstance(child.tag, str))
    return f"xml({string(name)}, &[{attributes}], vec![{children}])"

mock = """
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
static SHEET_READS: AtomicUsize = AtomicUsize::new(0);
pub struct Attr { name: String, value: String }
pub enum XmlNode { Element { name: String, attrs: Vec<Attr>, children: Vec<XmlNode> }, Text { text: String } }
struct XmlDocument { root: Option<XmlNode> }
struct Part { document: XmlDocument }
struct XlsxSnapshot { part: Part, lookups: Cell<usize> }
impl XlsxSnapshot {
    fn workbook_part_path(&self) -> Option<String> { Some("xl/workbook.xml".into()) }
    fn xml_part(&self, _: &str) -> Option<&Part> { self.lookups.set(self.lookups.get() + 1); Some(&self.part) }
}
struct SheetRef { name: String, r_id: String, state: Option<String> }
#[derive(Debug)]
enum XlsxError { MissingWorkbookRelationship, MissingPart(String), Malformed(String), Xml { part: String, detail: String } }
struct PreparedWorksheet<'a> { snapshot: &'a XlsxSnapshot, id: String, name: String }
fn prepare_worksheet_source<'a>(snapshot: &'a XlsxSnapshot, path: &str, id: &str, name: String) -> Result<PreparedWorksheet<'a>, XlsxError> {
    assert_eq!(path, "xl/workbook.xml");
    Ok(PreparedWorksheet { snapshot, id: id.into(), name })
}
fn xml(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name, value)| Attr { name: (*name).into(), value: (*value).into() }).collect(), children }
}
"""
names = ",".join(map(string, names))
visible_rust = ",".join(str(flag).lower() for flag in visible)
check = f"""
fn main() {{
    let snapshot = XlsxSnapshot {{ part: Part {{ document: XmlDocument {{ root: Some({tree(root, declare=True)}) }} }}, lookups: Cell::new(0) }};
    let packed = project_worksheet_catalogue(&snapshot).unwrap();
    assert_eq!(packed.sheets.iter().map(|(_, name)| name.as_str()).collect::<Vec<_>>(), [{names}]);
    assert_eq!(packed.visible, [{visible_rust}]);
    assert_eq!(packed.initial, Some({active}));
    let (active_id, active_name) = &packed.sheets[packed.initial.unwrap()];
    let selected = packed.prepare(active_id).unwrap();
    assert!(std::ptr::eq(selected.snapshot, &snapshot));
    assert_eq!(&selected.id, active_id);
    assert_eq!(&selected.name, active_name);
    assert!(packed.prepare("absent").is_err());
    assert_eq!(snapshot.lookups.get(), 1);
    assert_eq!(SHEET_READS.swap(0, Ordering::Relaxed), 1);
    snapshot.lookups.set(0);
    assert_eq!(project_worksheet_index(&snapshot).unwrap(), packed.sheets);
    assert_eq!(project_worksheet_visibility(&snapshot).unwrap(), packed.visible);
    assert_eq!(project_initial_worksheet(&snapshot).unwrap(), packed.initial);
    assert_eq!(snapshot.lookups.get(), 3);
    assert_eq!(SHEET_READS.load(Ordering::Relaxed), 3);
}}
"""
directory = ticket / "🗑️generated"
directory.mkdir(exist_ok=True)
rustc = shutil.which("rustc") or Path.home() / ".cargo/bin/rustc"
with tempfile.TemporaryDirectory(dir=directory) as work:
    work = Path(work)
    code = work / "catalogue.rs"
    active_source = (model / "💡️inferences/📘️workbook/active-tab.rs").read_text().split("\n", 1)[1]
    code.write_text("\n".join((mock, constants, namespace, workbook, sheet_parser, catalogue, "mod active_tab {", active_source, "}", check)))
    binary = work / "catalogue"
    subprocess.run([rustc, "--edition=2024", "-Awarnings", "-o", binary, code], check=True)
    subprocess.run([binary], check=True)
for profile in (base, base.parent / "🔒️strict", base.parent / "🌉️transitional"):
    editor = (profile / "✏️editor/🦀️.rs").read_text()
    assert "main::render_committed(doc, cfg, view_state, interaction," in editor, profile
editor_grid = (base / "✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs").read_text()
assert "catalogue.prepare(id)" in editor_grid
print("Actual worksheet catalogue agrees with openpyxl and reads the workbook and sheet declarations once.")
