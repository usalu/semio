"""🧪 Exercise the current worksheet operation finalizer against independent workbook namespaces."""

import io
import json
import pathlib
import subprocess
import sys
import tempfile
import zipfile

from lxml import etree
import openpyxl

ticket = pathlib.Path(__file__).parent
base = pathlib.Path(sys.argv[1]).resolve()
vocabulary = (base / "🧬️schema/🗣️vocabulary/🦀️.rs").read_text()
inventory = (base / "🧬️schema/💡️inferences/📚️inventory/🦀️.rs").read_text()
editor = (base / "✏️editor/🧭️edit-rules/🦀️.rs").read_text()
cases = json.loads((base / "✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/worksheet-operation-identity.json").read_text())
writers = vocabulary[vocabulary.index("pub fn namespace_scope("):vocabulary.index("/// 🔗️ The namespaces a workbook")]
lookup = inventory[inventory.index("fn workbook_sheet_container"):inventory.index("/// 📦 Borrows the package names")].strip()
finalizer = editor[editor.index("pub fn finalize_sheet_identities("):editor.index("/// 📚 No document field")]
main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
strict_main = "http://purl.oclc.org/ooxml/spreadsheetml/main"
rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
strict_rel = "http://purl.oclc.org/ooxml/officeDocument/relationships"
old, new = "old-relationship-id", "next-relationship-id"
j = lambda value: json.dumps(value, ensure_ascii=False)

def model(node):
    parent = node.getparent()
    inherited = parent.nsmap if parent is not None else {}
    names = [(f"xmlns:{prefix}" if prefix else "xmlns", value) for prefix, value in node.nsmap.items() if inherited.get(prefix) != value]
    for attr, value in node.attrib.items():
        name = etree.QName(attr)
        prefix = next((key for key, uri in node.nsmap.items() if key and name.namespace == uri), None)
        names.append((f"{prefix}:{name.localname}" if prefix else name.localname, value))
    attrs = ", ".join(f"XmlAttr {{ name: {j(name)}.into(), value: {j(value)}.into() }}" for name, value in names)
    children = ", ".join(model(child) for child in node if isinstance(child.tag, str))
    name = etree.QName(node).localname
    qualified = f"{node.prefix}:{name}" if node.prefix else name
    return f"XmlNode::Element {{ name: {j(qualified)}.into(), attrs: vec![{attrs}], children: vec![{children}] }}"

book = openpyxl.Workbook()
book.active.title = "Original"
book.create_sheet("Authored")
output = io.BytesIO()
book.save(output)
with zipfile.ZipFile(io.BytesIO(output.getvalue())) as archive:
    owner = etree.fromstring(archive.read("xl/workbook.xml"))
    original = owner.findall(f".//{{{main}}}sheet")[0]
    assert original.get(f"{{{rel}}}id")

checks = []
for case in cases:
    foreign = case["prefix"]
    namespace = case["namespace"]
    local = case["binding"] == "local"
    prefix = "local" if local else "r"
    owner_declaration = "" if local else f' xmlns:r="{rel}"'
    entry_declaration = f' xmlns:local="{rel}"' if local else ""
    existing_declaration = f' xmlns:r="{rel}"' if local else ""
    target = f'<sheet xmlns:{foreign}="{namespace}"{entry_declaration} {foreign}:id="{old}" name="Authored" {prefix}:id="{old}"/>'
    xml = f'<workbook xmlns="{main}"{owner_declaration}><sheets><sheet{existing_declaration} name="Original" r:id="{original.get(f"{{{rel}}}id")}"/>{target}</sheets></workbook>'
    tree = etree.fromstring(xml.encode())
    entry = tree.findall(f".//{{{main}}}sheet")[1]
    assert entry.get(f"{{{namespace}}}id") == entry.get(f"{{{rel}}}id") == old
    entry.set(f"{{{rel}}}id", new)
    assert entry.get(f"{{{namespace}}}id") == old and entry.get(f"{{{rel}}}id") == new
    assert f'{prefix}:id="{new}"' in etree.tostring(entry).decode()
    source = etree.fromstring(xml.encode())
    source_entry = source.findall(f".//{{{main}}}sheet")[1]
    checks.append(f"check({model(source)}, {model(source_entry)}, {j(f'{foreign}:id')}, {j(f'{prefix}:id')});")

support = f"""
const SPREADSHEETML_NAMESPACES: [&str; 2] = [{j(main)}, {j(strict_main)}];
const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 2] = [{j(rel)}, {j(strict_rel)}];
const OLD: &str = {j(old)};
const NEW: &str = {j(new)};
""" + r"""
extern crate self as semio_s_artifact_stdio_xml;
extern crate self as semio_plugin;
pub mod schema {
    pub mod snapshot {
        #[derive(Clone, Debug)]
        pub struct XmlAttr { pub name: String, pub value: String }
        #[derive(Clone, Debug)]
        pub enum XmlNode {
            Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> },
            Unknown,
        }
    }
}
use schema::snapshot::{XmlAttr, XmlNode};
pub type Fault = String;
pub struct AppOperationContext;
impl AppOperationContext {
    fn entity_id(&self, _: &str, _: &str) -> Result<String, Fault> { Ok(NEW.to_string()) }
}
pub struct Emit<T> { pub artifact_mutations: Vec<T>, pub interaction_writes: Vec<Write> }
pub struct Write { pub domain: &'static str, pub targets: Vec<Target> }
pub struct Target { pub granularity: &'static str, pub id: String }
pub mod worksheet_pin {
    pub const SHEETS_DOMAIN: &str = "sheets";
    pub mod windows { pub const SHEET_GRANULARITY: &str = "sheet"; }
}
struct Relationship { id: String }
struct Slot { entry: XmlNode, relationship: Relationship }
pub enum XlsxMutation { InsertSheet(InsertSheet), Other }
pub struct InsertSheet { slot: Option<Slot> }
pub struct XlsxSnapshot { root: XmlNode, opc: Opc }
impl XlsxSnapshot {
    fn workbook_part_path(&self) -> Option<String> { Some("xl/workbook.xml".into()) }
}
struct Opc;
impl Opc { fn relationships_for(&self, _: &str) -> &[Relationship] { &[] } }
fn part_root<'a>(snapshot: &'a XlsxSnapshot, _: &str) -> Result<&'a XmlNode, String> { Ok(&snapshot.root) }

fn check(root: XmlNode, entry: XmlNode, foreign: &str, relation: &str) {
    let before = XlsxSnapshot { root, opc: Opc };
    let slot = Slot { entry, relationship: Relationship { id: OLD.into() } };
    let started = Emit {
        artifact_mutations: vec![XlsxMutation::InsertSheet(InsertSheet { slot: Some(slot) })],
        interaction_writes: vec![Write { domain: "sheets", targets: vec![Target { granularity: "sheet", id: OLD.into() }] }],
    };
    let accepted = finalize_sheet_identities(started, &before, &AppOperationContext).unwrap();
    let [XlsxMutation::InsertSheet(InsertSheet { slot: Some(slot) })] = accepted.artifact_mutations.as_slice() else { panic!("slot") };
    let XmlNode::Element { attrs, .. } = &slot.entry else { panic!("entry") };
    let value = |name| attrs.iter().find(|attr| attr.name == name).unwrap().value.as_str();
    assert_eq!(value(foreign), OLD);
    assert_eq!(value(relation), NEW);
    assert_eq!(accepted.interaction_writes[0].targets[0].id, NEW);
    assert_eq!(slot.relationship.id, NEW);
}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "worksheet_operation_identity.rs"
    path.write_text(support + writers + lookup + finalizer + "fn main() {" + "\n".join(checks) + "}")
    binary = path.parent / "probe"
    subprocess.run([rustc, "--edition=2021", "-A", "dead_code", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print(f"Bound namespace resolution and operation writes matched the independent lxml oracle for {len(cases)} cases")
