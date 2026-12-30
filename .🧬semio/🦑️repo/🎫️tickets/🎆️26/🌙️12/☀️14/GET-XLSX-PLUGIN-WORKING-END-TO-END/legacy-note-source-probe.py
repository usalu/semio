"""📝 Check legacy note XML through independent workbook libraries and the actual preview source."""
import json
import re
import subprocess
from collections import Counter
from io import BytesIO
from pathlib import Path
from xml.dom import minidom
from zipfile import ZipFile

from lxml import etree
from openpyxl import Workbook, load_workbook
from openpyxl.comments import Comment
from openpyxl.utils.cell import column_index_from_string, coordinate_from_string, get_column_letter
from openpyxl.utils.escape import unescape
from openpyxl.utils.exceptions import CellCoordinatesException

here = Path(__file__).parent
scope = {"__file__": str(here / "targeted-protection-probe.py")}
exec((here / "targeted-protection-probe.py").read_text(encoding="utf-8").split("out=here/")[0], scope)
base = scope["base"]
vocabulary = scope["vocab"]
q = scope["q"]
fixture = json.loads((base / "👁️viewer/🧪️tests/🧫️fixtures/legacy-notes.json").read_text(encoding="utf-8"))
strict = "http://purl.oclc.org/ooxml/spreadsheetml/main"
transitional = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"

def source_node(element):
    if element.nodeType in (element.TEXT_NODE, element.CDATA_SECTION_NODE):
        variant = "Text" if element.nodeType == element.TEXT_NODE else "CData"
        return f'XmlNode::{variant} {{ text: {q(element.data)}.into() }}'
    attrs = ",".join(f'({q(element.attributes.item(index).name)}, {q(element.attributes.item(index).value)})' for index in range(element.attributes.length))
    children = ",".join(source_node(child) for child in element.childNodes if child.nodeType in (element.ELEMENT_NODE, element.TEXT_NODE, element.CDATA_SECTION_NODE))
    return f'xml({q(element.tagName)}, &[{attrs}], vec![{children}])'

checks = []
for case in fixture["cases"]:
    ns = strict if case["profile"] == "strict" else transitional
    root = etree.Element(f"{{{ns}}}comments", nsmap={None: ns})
    authors = etree.SubElement(root, f"{{{ns}}}authors")
    for author in case["authors"]:
        etree.SubElement(authors, f"{{{ns}}}author").text = author
    comments = etree.SubElement(root, f"{{{ns}}}commentList")
    for note in case["notes"]:
        element = etree.SubElement(comments, f"{{{ns}}}comment", ref=note["ref"], authorId=str(note["author"]))
        element.append(etree.fromstring(f'<text xmlns="{ns}">{note["xml"]}</text>'))
    raw = etree.tostring(root)
    parsed = etree.fromstring(raw)
    hits = []
    points = Counter()
    for note in parsed.findall(f"{{{ns}}}commentList/{{{ns}}}comment"):
        try:
            column_label, row = coordinate_from_string(note.get("ref"))
            column = column_index_from_string(column_label)
        except (ValueError, CellCoordinatesException):
            continue
        if not (1 <= row <= 1048576 and 1 <= column <= 16384) or row in case["hiddenRows"] or column - 1 in case["hiddenColumns"]:
            continue
        points[row, column] += 1
        author_id = int(note.get("authorId"))
        if author_id >= len(case["authors"]):
            continue
        author = unescape(case["authors"][author_id])
        if re.search(r"tc=\{[a-fA-F0-9]{8}(?:-[a-fA-F0-9]{4}){3}-[a-fA-F0-9]{12}\}", author):
            continue
        text = "".join(unescape(node.text or "") for node in note.xpath("s:text/s:t|s:text/s:r/s:t", namespaces={"s": ns}))
        hits.append((row, column, author, text))
    actual = [[f"{get_column_letter(column)}{row}", author, text] for row, column, author, text in sorted(hits) if points[row, column] == 1]
    assert actual == case["expected"], case["name"]
    node = source_node(minidom.parseString(raw).documentElement)
    expected = ",".join(f'({q(address)}, {q(author)}, {q(text)})' for address, author, text in actual)
    checks.append(f'projection::check({node}, {q(ns)}, &{case["hiddenRows"]}, &{case["hiddenColumns"]}, &[{expected}]);')

book = Workbook()
sheet = book.active
sheet["A1"].comment = Comment("Inspect totals", "Workbook author")
sheet["B1"].comment = Comment("Do not display", "Workbook author")
sheet.column_dimensions["B"].hidden = True
binary_workbook = BytesIO()
book.save(binary_workbook)
binary_workbook.seek(0)
assert load_workbook(binary_workbook).active["A1"].comment.text == "Inspect totals"
with ZipFile(binary_workbook) as container:
    [owner] = [path for path in container.namelist() if path.endswith("sheet1.xml.rels")]
    relations = etree.fromstring(container.read(owner))
    [relationship] = [item for item in relations if item.get("Type").endswith("/comments")]
    assert relationship.get("TargetMode", "Internal") == "Internal"
    assert relationship.get("Target").lstrip("/") in container.namelist()
    node = source_node(minidom.parseString(container.read(relationship.get("Target").lstrip("/"))).documentElement)
    checks.append(f'projection::check({node}, {q(transitional)}, &[], &[1], &[("A1", "Workbook author", "Inspect totals")]);')

source = (base / "👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/note-preview.rs").read_text(encoding="utf-8")
helpers = vocabulary[vocabulary.index("pub fn namespace_scope("):vocabulary.index("/// 🔗️ The namespaces a workbook part binds")]
letters = vocabulary[vocabulary.index("pub fn column_letter("):vocabulary.index("//#endregion 🔖️ColumnLetters")]
rich = vocabulary[vocabulary.index("pub fn append_escaped_cell_text("):vocabulary.index("//#region 🔖️Constants")]
escapes = (base / "🧬️schema/🗣️vocabulary/🔤️escaped-text/🦀️.rs").read_text(encoding="utf-8").split("\n", 1)[1]
preamble = scope["preamble"].split("struct XlsxSnapshot", 1)[0].replace("},Text}", "},Text{text:String},CData{text:String}}")
model = r"""
#[derive(PartialEq, Eq)] enum OpcTargetMode { External, Internal }
struct Relation { rel_type: String, target: String, target_mode: OpcTargetMode }
struct Opc(Vec<Relation>);
impl Opc { fn relationships_for(&self, _: &str) -> &[Relation] { &self.0 } }
fn resolve_relationship_target(_: &str, target: &str) -> String { target.into() }
struct XmlDocument { root: Option<XmlNode> }
struct XmlPart { document: XmlDocument, content_type: String }
struct XlsxSnapshot { opc: Opc, part: Option<XmlPart> }
impl XlsxSnapshot { fn xml_part(&self, _: &str) -> Option<&XmlPart> { self.part.as_ref() } }
struct PreparedWorksheet<'a>(&'a XmlNode);
impl PreparedWorksheet<'_> { fn source(&self) -> (&str, &XmlNode) { ("sheet", self.0) } }
struct WorksheetVisibility(Vec<u32>);
impl WorksheetVisibility { fn visible_at(&self, coordinate: u32) -> Option<u32> { (!self.0.contains(&coordinate)).then_some(coordinate) } }
#[derive(Clone, Copy)] enum Locale { En, De }
"""
tests = r"""
pub(super) fn check(root: XmlNode, namespace: &str, hidden_rows: &[u32], hidden_columns: &[u32], expected: &[(&str, &str, &str)]) {
    let source = XlsxSnapshot {
        opc: Opc(vec![Relation { rel_type: if namespace == SML_NS_STRICT { STRICT_NOTES.into() } else { LEGACY_NOTES.into() }, target: "notes".into(), target_mode: OpcTargetMode::Internal }]),
        part: Some(XmlPart { document: XmlDocument { root: Some(root) }, content_type: NOTE_CONTENT_TYPE.into() }),
    };
    let worksheet = xml("worksheet", &[("xmlns", namespace)], Vec::new());
    let sheet = PreparedWorksheet(&worksheet);
    let result = previews(&source, &sheet, &WorksheetVisibility(hidden_rows.iter().map(|row| row - 1).collect()), &WorksheetVisibility(hidden_columns.to_vec()));
    let values = result.items.iter().map(|((row, column), author, text)| (format!("{}{row}", column_letter(*column)), author.as_str(), text.as_str())).collect::<Vec<_>>();
    assert_eq!(values.iter().map(|(address, author, text)| (address.as_str(), *author, *text)).collect::<Vec<_>>(), expected);
    assert_eq!(result.captions(Locale::De).count(), expected.len());
}
pub(super) fn overflow() {
    let txt = XmlNode::Text { text: "Z".repeat(MAX_TEXT + 1) };
    assert!(!bounded_text(&txt));
    let range = XmlNode::Text { text: "abc\u{202e}d\u{0007}".into() };
    assert!(bounded_text(&range));
    assert_eq!(display("abc\u{202e}d\u{0007}", 64), "abc�d�");
}
"""
rich = rich.replace("    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;\n", "").replace(scope["model"], "XmlNode")
rust = "\n".join([preamble, model, helpers.replace(scope["model"], "XmlNode"), letters, escapes, rich, "mod projection { use super::*;", source[source.index("const NOTE_CONTENT_TYPE"):], tests, "}", "fn main() {", "\n".join(checks), "projection::overflow(); }"])
output = here / "🗑️generated"
output.mkdir(exist_ok=True)
generated = output / "note-source-probe.rs"
binary = output / "note-source-probe"
generated.write_text(rust, encoding="utf-8")
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
subprocess.run([rustc, "--edition=2024", "-Awarnings", "-o", binary, generated], check=True)
subprocess.run([binary], check=True)
print(f'{len(fixture["cases"])} neutral note cases and the openpyxl workbook agree with the actual preview source')
