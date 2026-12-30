"""💬 Check scoped threaded comment previews against an independent lxml reading."""
import re
from collections import Counter

namespace = "http://schemas.microsoft.com/office/spreadsheetml/2018/threadedcomments"
legacy = {"__file__": __file__}
from pathlib import Path
here = Path(__file__).parent
exec((here / "legacy-note-source-probe.py").read_text(encoding="utf-8").split("checks = []")[0], legacy)
base = legacy["base"]
vocabulary = legacy["vocabulary"]
scope = legacy["scope"]
q = legacy["q"]
source_node = legacy["source_node"]
xml = legacy["etree"]
json = legacy["json"]
subprocess = legacy["subprocess"]
minidom = legacy["minidom"]
fixture = json.loads((base / "👁️viewer/🧪️tests/🧫️fixtures/threaded-comment-preview.json").read_text(encoding="utf-8"))

def guid(number):
    return "{00000000-0000-0000-0000-%012X}" % number

def position(address):
    if address is None:
        return None
    col, row = legacy["coordinate_from_string"](address)
    return row, legacy["column_index_from_string"](col) - 1

persons = xml.Element(f"{{{namespace}}}personList", nsmap={None: namespace})
for person in fixture["people"]:
    xml.SubElement(persons, f"{{{namespace}}}person", id=person["id"], displayName=person["name"], providerId="example", userId="not displayed")
labels = {node.get("id").lower(): node.get("displayName") for node in persons}
people_node = source_node(minidom.parseString(xml.tostring(persons)).documentElement)
checks = []

for case in fixture["cases"]:
    threads = xml.Element(f"{{{namespace}}}ThreadedComments", nsmap={None: namespace})
    for message in case["messages"]:
        person = message["person"]
        author = fixture["people"][person]["id"] if person < len(fixture["people"]) else guid(999)
        node = xml.SubElement(threads, f"{{{namespace}}}threadedComment", id=guid(message["id"]), personId=author)
        if "parent" in message:
            node.set("parentId", guid(message["parent"]).lower())
        if "ref" in message:
            node.set("ref", message["ref"])
        if message.get("done"):
            node.set("done", "1")
        xml.SubElement(node, f"{{{namespace}}}text").text = message["text"]
    raw = xml.tostring(threads)
    records = list(xml.fromstring(raw))
    ids = Counter(record.get("id").lower() for record in records)
    candidates = [record for record in records if ids[record.get("id").lower()] == 1 and record.get("parentId") is None]
    points = Counter(position(record.get("ref")) for record in candidates)
    actual = []
    for root in sorted(candidates, key=lambda record: position(record.get("ref"))):
        row, column = position(root.get("ref"))
        if points[row, column] != 1 or row in case["hiddenRows"] or column in case["hiddenColumns"]:
            continue
        replies = [record for record in records if ids[record.get("id").lower()] == 1 and record.get("parentId") == root.get("id").lower() and position(record.get("ref")) in (None, (row, column))]
        for message in [root, *replies]:
            role = "reply" if message is not root else "resolved" if message.get("done") == "1" else "open"
            actual.append([root.get("ref"), labels.get(message.get("personId").lower(), ""), role, message.find(f"{{{namespace}}}text").text])
    assert actual == case["expected"], case["id"]
    expected = ",".join(f'({q(address)}, {q(author)}, {q(role)}, {q(text)})' for address, author, role, text in actual)
    root_node = source_node(minidom.parseString(raw).documentElement)
    checks.append(f'thread_preview::check({root_node}, {people_node}, &{case["hiddenRows"]}, &{case["hiddenColumns"]}, &[{expected}]);')

window = base / "👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main"
source = (window / "thread-preview.rs").read_text(encoding="utf-8")
notes = (window / "note-preview.rs").read_text(encoding="utf-8")
helpers = vocabulary[vocabulary.index("pub fn namespace_scope("):vocabulary.index("/// 🔗️ The namespaces a workbook part binds")]
letters = vocabulary[vocabulary.index("pub fn column_letter("):vocabulary.index("//#endregion 🔖️ColumnLetters")]
rich = vocabulary[vocabulary.index("pub fn append_escaped_cell_text("):vocabulary.index("//#region 🔖️Constants")]
escapes = (base / "🧬️schema/🗣️vocabulary/🔤️escaped-text/🦀️.rs").read_text(encoding="utf-8").split("\n", 1)[1]
preamble = scope["preamble"].split("struct XlsxSnapshot", 1)[0].replace("},Text}", "},Text{text:String},CData{text:String}}")
model = r"""
#[derive(PartialEq, Eq)] enum OpcTargetMode { External, Internal }
struct Relation { rel_type: String, target: String, target_mode: OpcTargetMode }
struct Opc { sheet: Vec<Relation>, workbook: Vec<Relation> }
impl Opc { fn relationships_for(&self, owner: &str) -> &[Relation] { if owner == "sheet" { &self.sheet } else { &self.workbook } } }
fn resolve_relationship_target(_: &str, target: &str) -> String { target.into() }
struct XmlDocument { root: Option<XmlNode> }
struct XmlPart { document: XmlDocument, content_type: String }
struct XlsxSnapshot { opc: Opc, threads: XmlPart, persons: XmlPart }
impl XlsxSnapshot {
    fn xml_part(&self, path: &str) -> Option<&XmlPart> {
        match path { "threads" => Some(&self.threads), "persons" => Some(&self.persons), _ => None }
    }
    fn workbook_part_path(&self) -> Option<String> { Some("workbook".into()) }
}
struct PreparedWorksheet<'a>(&'a XmlNode);
impl PreparedWorksheet<'_> { fn source(&self) -> (&str, &XmlNode) { ("sheet", self.0) } }
struct WorksheetVisibility(Vec<u32>);
impl WorksheetVisibility { fn visible_at(&self, coordinate: u32) -> Option<u32> { (!self.0.contains(&coordinate)).then_some(coordinate) } }
#[derive(Clone, Copy)] enum Locale { En, De }
"""
tests = r"""
pub(super) fn check(threads: XmlNode, persons: XmlNode, hidden_rows: &[u32], hidden_columns: &[u32], expected: &[(&str, &str, &str, &str)]) {
    let source = XlsxSnapshot {
        opc: Opc {
            sheet: vec![Relation { rel_type: THREAD_REL.into(), target: "threads".into(), target_mode: OpcTargetMode::Internal }],
            workbook: vec![Relation { rel_type: PERSON_REL.into(), target: "persons".into(), target_mode: OpcTargetMode::Internal }],
        },
        threads: XmlPart { document: XmlDocument { root: Some(threads) }, content_type: THREAD_TYPE.into() },
        persons: XmlPart { document: XmlDocument { root: Some(persons) }, content_type: PERSON_TYPE.into() },
    };
    let worksheet = xml("worksheet", &[("xmlns", SML_NS)], Vec::new());
    let sheet = PreparedWorksheet(&worksheet);
    let result = previews(&source, &sheet, &WorksheetVisibility(hidden_rows.iter().map(|row| row - 1).collect()), &WorksheetVisibility(hidden_columns.to_vec()));
    let values = result.items.iter().map(|((row, column), author, role, text)| {
        let role = match role { Role::Open => "open", Role::Resolved => "resolved", Role::Reply => "reply" };
        (format!("{}{row}", column_letter(*column)), author.unwrap_or(""), role, text.as_str())
    }).collect::<Vec<_>>();
    assert_eq!(values.iter().map(|(address, author, role, text)| (address.as_str(), *author, *role, *text)).collect::<Vec<_>>(), expected);
    assert_eq!(result.captions(Locale::De).count(), expected.len());
}
"""
rich = rich.replace("    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;\n", "").replace(scope["model"], "XmlNode")
extra = "use super::note_preview::{bounded_text, children, display, one_child, point, related_part, Point};"
rust = "\n".join([preamble, model, helpers.replace(scope["model"], "XmlNode"), letters, escapes, rich,
    "mod note_preview { use super::*;", notes[notes.index("const NOTE_CONTENT_TYPE"):], "}",
    "mod thread_preview { use super::*;", extra, source[source.index("const THREAD_NS"):], tests, "}",
    "fn main() {", "\n".join(checks), "}"])
output = here / "🗑️generated"
output.mkdir(exist_ok=True)
generated = output / "threaded-comment-source-probe.rs"
binary = output / "threaded-comment-source-probe"
generated.write_text(rust, encoding="utf-8")
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
subprocess.run([rustc, "--edition=2024", "-Awarnings", "-o", binary, generated], check=True)
subprocess.run([binary], check=True)
print(f'{len(fixture["cases"])} independent lxml threaded comment cases agree with the actual preview source')
