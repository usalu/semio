"""📚 Cross-check the live metered workbook-name scanner with independent XML selection."""

import json
import pathlib
import subprocess
import sys
import tempfile

from lxml import etree

ticket = pathlib.Path(__file__).parent
base = pathlib.Path(sys.argv[1]).resolve()
source = base / "🧬️schema/💡️inferences/🧭️cell-address"
qualified = base / "🧬️schema/🗣️vocabulary/🏷️qualified-names/🦀️.rs"
fixture = json.loads((source / "worksheet-names-stream.json").read_text())
encode = lambda value: json.dumps(value, ensure_ascii=False)

def rust_node(node, inherited):
    if not isinstance(node.tag, str):
        return "XmlNode::Other"
    local = etree.QName(node).localname
    name = f"{node.prefix}:{local}" if node.prefix else local
    declarations = [(f"xmlns:{prefix}" if prefix else "xmlns", uri)
                    for prefix, uri in node.nsmap.items() if inherited.get(prefix) != uri]
    attrs = list(declarations)
    for attribute, value in node.attrib.items():
        attr = etree.QName(attribute)
        if attr.namespace:
            prefix = next(key for key, uri in node.nsmap.items() if key and uri == attr.namespace)
            attrs.append((f"{prefix}:{attr.localname}", value))
        else:
            attrs.append((attr.localname, value))
    children = ", ".join(rust_node(child, node.nsmap) for child in node)
    attrs = ", ".join(f"Attribute {{ name: {encode(key)}.into(), value: {encode(value)}.into() }}" for key, value in attrs)
    return f"XmlNode::Element {{ name: {encode(name)}.into(), attrs: vec![{attrs}], children: vec![{children}] }}"

cases = []
for case in fixture:
    root = etree.fromstring(case["xml"].encode())
    names = []
    error = None
    for sheet in root.xpath("./x:sheets/x:sheet", namespaces={"x": case["namespace"]}):
        name = sheet.get("name")
        if name is None:
            error = "worksheet name missing"
            break
        names.append(name)
    assert (names, error) == (case["expected"], case.get("error")), case
    expected = ", ".join(map(encode, names))
    error = f"Some({encode(error)})" if error else "None"
    cases.append(f"check(&{rust_node(root, {})}, {encode(case['namespace'])}, &[{expected}], {error});")

selection = source.parents[1] / "📘️workbook-selection/📦️packages/🦀️rust/🦀️.rs"
owner = selection.read_text()
owner = owner[owner.index("/// 📚️ Resumable selection of the first SpreadsheetML"):owner.index("/// 📦️ Incremental first-match XML part lookup")]
vocab = qualified.read_text().split("use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;", 1)[1]
support = r"""
pub struct Attribute { name: String, value: String }
pub enum XmlNode { Element { name: String, attrs: Vec<Attribute>, children: Vec<XmlNode> }, Other }
const SPREADSHEETML_NAMESPACES: [&str; 2] = ["http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main"];
const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 2] = ["http://schemas.openxmlformats.org/officeDocument/2006/relationships", "http://purl.oclc.org/ooxml/officeDocument/relationships"];

fn check(root: &XmlNode, namespace: &str, expected: &[&str], expected_error: Option<&str>) {
    let XmlNode::Element { children, .. } = root else { panic!() };
    let mut discovery = WorkbookSheetsCursor::default();
    while !discovery.advance(root, 1).unwrap().1 {}
    let sheets = &children[discovery.child_index().unwrap()];
    for maximum in [1, 2, 7, 64] {
        let mut cursor = WorkbookSheetNameCursor::default();
        assert_eq!(cursor.advance(root, sheets, namespace, 0), Ok((0, WorkbookSheetNameStep::Pending)));
        let mut actual = Vec::new();
        let error = (0..4096).find_map(|_| match cursor.advance(root, sheets, namespace, maximum) {
            Ok((work, step)) => {
                assert!(work <= maximum);
                match step {
                    WorkbookSheetNameStep::Name { name, ordinal } => {
                        assert!(work > 0);
                        assert_eq!(ordinal, actual.len());
                        assert_eq!(cursor.current(sheets), Some((name, ordinal)));
                        assert_eq!(cursor.advance(root, sheets, namespace, 0), Ok((0, step)));
                        assert!(cursor.consume());
                        assert!(!cursor.consume());
                        actual.push(name);
                        None
                    }
                    WorkbookSheetNameStep::Pending => None,
                    WorkbookSheetNameStep::Complete => Some(None),
                }
            }
            Err(error) => Some(Some(error)),
        }).expect("cursor terminates");
        assert_eq!(actual, expected);
        assert_eq!(error, expected_error);
        for &name in expected {
            let mut matching = WorkbookSheetCursor::default();
            for _ in 0..4096 {
                let (work, complete) = matching.advance(root, sheets, name, maximum).unwrap();
                assert!(work <= maximum);
                if complete { break; }
            }
            let XmlNode::Element { children, .. } = sheets else { panic!() };
            assert_eq!(matching.attribute.value(&children[matching.child_index().unwrap()]), Some(name));
        }
    }
}
"""

identity_file = source / "🧭️worksheet-identity/🦀️.rs"
identity = identity_file.read_text()
identity_fixture = json.loads(identity_file.with_name("sheet-list-source.json").read_text())
for case in identity_fixture:
    root = etree.fromstring(case["xml"].encode())
    uri = case["namespace"]
    sheets = root.find(f"{{{uri}}}sheets")
    error = "invalid workbook root" if root.tag != f"{{{uri}}}workbook" else "workbook sheets missing" if sheets is None else None
    names = [] if error else [elem.get("name") for elem in sheets.findall(f"{{{uri}}}sheet")]
    assert (names, error) == (case.get("names", []), case.get("error")), case
    expected = ", ".join(map(encode, names))
    error = f"Some({encode(error)})" if error else "None"
    cases.append(f"check_source({rust_node(root, {})}, {encode(uri)}, &[{expected}], {error});")

selection_api = identity[identity.index("    pub fn advance_workbook_sheets"):identity.index("    /// 🔎 Resolves and validates the worksheet")]
source_accessors = identity[identity.index("    fn workbook_root"):identity.index("    fn sheet_node")]
work_driver = identity[identity.index("    pub fn advance(&mut self, snapshot"):identity.index("    fn advance_dispatched")]
start = identity.index("            3 => {")
root_stages = identity[start:identity.index("            6 => {", start)]
stage_macro = next(line for line in identity.splitlines() if "macro_rules! step" in line)
identity_support = r"""
struct Document { root: Option<XmlNode> }
struct Part { document: Document }
pub struct XlsxSnapshot { xml_parts: Vec<Part> }
struct WorkbookPart;
impl WorkbookPart { fn part_index(&self) -> Option<usize> { Some(0) } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetIdentityStatus { Progress, NeedBudget(usize), Complete }
struct WorksheetIdentityPaths<'a> { workbook: &'a mut [u8], worksheet: &'a mut [u8], shared_strings: &'a mut [u8] }
struct RevisionTreeFrame;
struct WorksheetIdentityCursor {
    phase: u8,
    dispatch_paid: bool,
    workbook_part: WorkbookPart,
    workbook_name: WorksheetQualifiedNameCursor,
    workbook_namespace: WorksheetNamespaceCursor,
    sheets: WorkbookSheetsCursor,
}
impl WorksheetIdentityCursor {
"""
mock_dispatch = r"""
    fn advance_dispatched(&mut self, snapshot: &XlsxSnapshot, _: &str, paths: WorksheetIdentityPaths<'_>, _: &mut [RevisionTreeFrame], budget: usize) -> Result<(usize, WorksheetIdentityStatus), &'static str> {
        use WorksheetIdentityStatus as S;
        let _ = (paths.workbook, paths.worksheet, paths.shared_strings);
"""
identity_body = identity_support + selection_api + source_accessors + work_driver + mock_dispatch + stage_macro + "\n        match self.phase {\n" + root_stages + "\n            _ => panic!(\"worked beyond sheet list\"),\n        }\n    }\n}\n"
identity_test = r"""
fn check_source(root: XmlNode, namespace: &str, expected: &[&str], expected_error: Option<&str>) {
    let snapshot = XlsxSnapshot { xml_parts: vec![Part { document: Document { root: Some(root) } }] };
    for maximum in [1, 7, 64] {
        let mut cursor = WorksheetIdentityCursor { phase: 3, dispatch_paid: false, workbook_part: WorkbookPart, workbook_name: Default::default(), workbook_namespace: Default::default(), sheets: Default::default() };
        assert!(cursor.workbook_sheets_source(&snapshot).is_err());
        let outcome = (0..4096).find_map(|_| match cursor.advance_workbook_sheets(&snapshot, &mut [], maximum) {
            Ok((work, status)) => {
                assert!(work <= maximum);
                (status == WorksheetIdentityStatus::Complete).then_some(None)
            }
            Err(error) => Some(Some(error)),
        }).expect("discovery terminates");
        assert_eq!(outcome, expected_error);
        if outcome.is_some() { continue; }
        assert_eq!(cursor.advance_workbook_sheets(&snapshot, &mut [], maximum), Ok((0, WorksheetIdentityStatus::Complete)));
        let (root, sheets, found_namespace) = cursor.workbook_sheets_source(&snapshot).unwrap();
        assert_eq!(found_namespace, namespace);
        let mut actual = Vec::new();
        let mut names = WorkbookSheetNameCursor::default();
        for _ in 0..4096 {
            match names.advance(root, sheets, namespace, maximum).unwrap().1 {
                WorkbookSheetNameStep::Name { name, .. } => { actual.push(name); assert!(names.consume()); }
                WorkbookSheetNameStep::Pending => {},
                WorkbookSheetNameStep::Complete => break,
            }
        }
        assert_eq!(actual, expected);
    }
}
"""

import re

ids_fixture = json.loads((source / "worksheet-id-stream.json").read_text())
unsigned_long = etree.XMLSchema(etree.fromstring(b'<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"><xs:element name="id" type="xs:unsignedLong"/></xs:schema>'))
for case in ids_fixture:
    root = etree.fromstring(case["xml"].encode())
    accepted = []
    error = None
    for sheet in root.xpath("./x:sheets/x:sheet", namespaces={"x": case["namespace"]}):
        name = sheet.get("sheetId")
        if name is None:
            accepted.append(None)
            continue
        token = etree.Element("id")
        token.text = name
        if not re.fullmatch(r"\+?[0-9]+", name) or not unsigned_long.validate(token):
            error = "worksheet sheetId is not an unsigned integer"
            break
        accepted.append(int(name))
    assert (accepted, error) == (case["expected"], case.get("error")), case
    result = ", ".join("None" if value is None else f"Some({value})" for value in accepted)
    expected_error = f"Some({encode(error)})" if error else "None"
    free = next((candidate for candidate in range(1, len(accepted) + 2) if candidate not in accepted), None) if error is None else None
    assert free == case.get("free"), case
    expected_free = f"Some({free})" if free is not None else "None"
    cases.append(f"check_ids(&{rust_node(root, {})}, {encode(case['namespace'])}, &[{result}], {expected_error}, {expected_free});")

ids_path = encode(str(source / "worksheet-sheet-id.rs"))
vocab_path = encode(str(base / "🧬️schema/🗣️vocabulary/sheet-id.rs"))
ids_support = f"""
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
pub mod standards {{ pub mod v_ecma_376 {{ pub mod subsets {{ pub mod base {{ pub mod schema {{ pub mod vocabulary {{
    #[path = {vocab_path}] pub mod sheet_id;
}} }} }} }} }} }}
#[path = {ids_path}]
mod worksheet_sheet_id;
use worksheet_sheet_id::{{WorkbookSheetIdAllocator, WorkbookSheetIdCursor, WorkbookSheetIdStep}};
""" + r"""
fn check_ids(root: &XmlNode, namespace: &str, expected: &[Option<u64>], expected_error: Option<&str>, free: Option<u32>) {
    let XmlNode::Element { children, .. } = root else { panic!() };
    let mut discovery = WorkbookSheetsCursor::default();
    while !discovery.advance(root, 1).unwrap().1 {}
    let sheets = &children[discovery.child_index().unwrap()];
    for maximum in [1, 2, 7, 64, usize::MAX] {
        let mut cursor = WorkbookSheetIdCursor::default();
        assert_eq!(cursor.advance(root, sheets, namespace, 0), Ok((0, WorkbookSheetIdStep::Pending)));
        let mut actual = Vec::new();
        let error = (0..32768).find_map(|_| match cursor.advance(root, sheets, namespace, maximum) {
            Ok((work, step)) => {
                assert!(work <= maximum);
                match step {
                    WorkbookSheetIdStep::Id { id, ordinal } => {
                        assert_eq!(ordinal, actual.len());
                        actual.push(id);
                        None
                    }
                    WorkbookSheetIdStep::Pending => None,
                    WorkbookSheetIdStep::Complete => Some(None),
                }
            }
            Err(error) => Some(Some(error)),
        }).expect("cursor terminates");
        assert_eq!(actual, expected);
        assert_eq!(error, expected_error);

        let mut allocator = WorkbookSheetIdAllocator::default();
        let mut words = vec![u64::MAX; WorkbookSheetIdAllocator::required_words(sheets).unwrap()];
        assert!(allocator.advance(root, sheets, namespace, &mut [], 1).is_err());
        assert_eq!(allocator.advance(root, sheets, namespace, &mut words, 0), Ok((0, None)));
        let allocated = (0..32768).find_map(|_| match allocator.advance(root, sheets, namespace, &mut words, maximum) {
            Ok((work, id)) => {
                assert!(work <= maximum);
                id.map(Ok)
            }
            Err(error) => Some(Err(error)),
        }).expect("allocation terminates");
        assert_eq!(allocated, free.ok_or_else(|| expected_error.unwrap()));
        if let Some(id) = free {
            assert_eq!(allocator.advance(root, sheets, namespace, &mut words, 0), Ok((0, Some(id))));
        }
    }
}
"""

rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "probe.rs"
    path.write_text(support + vocab + owner + identity_body + identity_test + ids_support + "fn main() {" + "\n".join(cases) + "}")
    binary = path.parent / "probe"
    subprocess.run([rustc, "--edition=2021", "-A", "private_interfaces", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print(f"Actual namespace, lookup and stream cursors matched lxml in {len(fixture) * 4 + len(identity_fixture) * 3} cases")
print(f"Bound worksheet ID streams and allocations matched lxml schema and XML namespace selections in {len(ids_fixture) * 5} grant cases")
