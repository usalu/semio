from pathlib import Path
import json
import subprocess
import tempfile

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema")
workbook_path = base / "💡️inferences/📘️workbook"
fixture = json.loads((workbook_path / "cell-lexemes.json").read_text())
workbook = (workbook_path / "🦀️.rs").read_text()
vocabulary = (base / "🗣️vocabulary/🦀️.rs").read_text()
escaped = (base / "🗣️vocabulary/🔤️escaped-text/🦀️.rs").read_text()

def section(source, start, end):
    return source[source.index(start):source.index(end, source.index(start))]

actual = "\n".join((
    section(vocabulary, "pub fn namespace_scope", "/// 🔗️ The namespaces a workbook part binds"),
    section(workbook, "fn child_text", "/// 🧭️ One worksheet cell"),
    section(workbook, "fn formula_element", "/// 📋️ The master of every shared-formula"),
    section(workbook, "fn record_shared_master", "/// 🌳 Projects sparse cells"),
)).replace("semio_s_artifact_stdio_xml::schema::snapshot::", "")
for line in vocabulary.splitlines():
    if line.startswith("pub const SML_NS:"):
        actual += line + "\n"

harness = """
use std::{alloc::{GlobalAlloc, Layout, System}, borrow::Cow, collections::HashMap, sync::atomic::{AtomicUsize, Ordering}};
struct Count;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOCATOR: Count = Count;
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, size) }
    }
}
pub struct Attr { name: String, value: String }
pub enum XmlNode {
    Element { name: String, attrs: Vec<Attr>, children: Vec<XmlNode> },
    Text { text: String },
    CData { text: String },
}
fn xml(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name, value)| Attr { name: (*name).into(), value: (*value).into() }).collect(), children }
}
fn element(name: &str, namespace: &str, fragments: &[&str], cdata: bool) -> XmlNode {
    let children = fragments.iter().enumerate().map(|(index, text)| {
        let text = (*text).into();
        if cdata && index > 0 { XmlNode::CData { text } } else { XmlNode::Text { text } }
    }).collect();
    match namespace {
        "local" => xml(&format!("local:{name}"), &[("xmlns:local", SML_NS)], children),
        "foreign" => xml(name, &[("xmlns", "urn:fixture:foreign")], children),
        _ => xml(name, &[], children),
    }
}
#[derive(Debug, PartialEq)]
pub enum XlsxCellValue { Number(f64), SharedString(usize), InlineString(String), Boolean(bool), Error(String), IsoDate(String), Formula { expr: String, cached: Option<Box<XlsxCellValue>> }, Empty }
#[derive(Debug)]
pub enum XlsxError { Xml { part: String, detail: String }, Malformed(String) }
pub struct SharedMaster { expr: String, row: u32, col: u32 }
pub type SharedFormulas = HashMap<String, SharedMaster>;
fn expand_shared_formula(master: &SharedMaster, row: u32, col: u32) -> String {
    format!("{} shifted {row}:{col}", master.expr)
}
fn rich_string_text(_: &XmlNode, _: &[(String, String)], _: &str) -> Result<String, String> { Ok("text".into()) }
fn validate_rich_string(_: &XmlNode, _: &[(String, String)], _: &str) -> Result<(), String> { Ok(()) }
fn verify(name: &str, children: Vec<XmlNode>, kind: Option<&str>, expected: Result<XlsxCellValue, &str>, limit: Option<usize>, validation_limit: Option<usize>) {
    let scope = vec![(String::new(), SML_NS.into())];
    let masters = SharedFormulas::new();
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    let result = extract_cell_value(&children, &scope, SML_NS, kind, 2, "worksheet", &masters, None);
    let allocations = ALLOCATIONS.load(Ordering::Relaxed) - before;
    let has_formula = formula_element(&children, &scope, SML_NS).unwrap().is_some();
    let before_validation = ALLOCATIONS.load(Ordering::Relaxed);
    let validation = read_cell_payload::<false>(&children, &scope, SML_NS, kind, 2, "worksheet", has_formula);
    let validation_allocations = ALLOCATIONS.load(Ordering::Relaxed) - before_validation;
    if let Some(maximum) = validation_limit {
        assert!(validation_allocations <= maximum, "{name} validation allocated {validation_allocations} times, expected at most {maximum}");
    }
    match expected {
        Ok(expected) => {
            assert_eq!(result.unwrap(), expected, "{name}");
            assert_eq!(validation.unwrap(), None, "{name} validated without projecting storage");
        }
        Err(expected) => {
            assert!(matches!(result, Err(XlsxError::Malformed(message)) if message == expected), "{name}");
            assert!(matches!(validation, Err(XlsxError::Malformed(message)) if message == expected), "{name} validation differs");
        }
    }
    if let Some(maximum) = limit {
        assert!(allocations <= maximum, "{name} allocated {allocations} times, expected at most {maximum}");
    }
}
fn main() {
"""
def q(value):
    return json.dumps(value, ensure_ascii=False)

def typed(value):
    kind = value[0]
    if kind == "empty":
        return "XlsxCellValue::Empty"
    if kind == "formula":
        cache = "None" if value[2] is None else f"Some(Box::new({typed(value[2])}))"
        return f"XlsxCellValue::Formula {{ expr: {q(value[1])}.into(), cached: {cache} }}"
    variant = {"number":"Number","shared":"SharedString","boolean":"Boolean","text":"InlineString","error":"Error"}[kind]
    if kind == "number":
        item = str(float(value[1]))
    elif kind == "boolean":
        item = str(value[1]).lower()
    elif kind == "shared":
        item = str(value[1])
    else:
        item = q(value[1]) + ".into()"
    return f"XlsxCellValue::{variant}({item})"

checks = []
for case in fixture:
    elements = [
        f'element({q(element["name"])}, {q(element.get("namespace", ""))}, &{q(element["text"])}, {str(bool(element.get("cdata"))).lower()})'
        for element in case["elements"]
    ]
    expected = f'Err({q(case["error"])})' if "error" in case else f'Ok({typed(case["expected"])})'
    kind = f'Some({q(case["type"])})' if "type" in case else "None"
    limit = f'Some({case["allocations"]})' if "allocations" in case else "None"
    validation_limit = f'Some({case["validationAllocations"]})' if "validationAllocations" in case else "None"
    checks.append(f'verify({q(case["name"])}, vec![{", ".join(elements)}], {kind}, {expected}, {limit}, {validation_limit});')
checks.append("""
    verify("plain-formula", vec![element("f", "", &["A1+1"], false), element("v", "", &["3"], false)], None, Ok(XlsxCellValue::Formula { expr: "A1+1".into(), cached: Some(Box::new(XlsxCellValue::Number(3.0))) }), Some(2), Some(0));
    verify("plain-text", vec![element("v", "", &["Hello _x000A_"], false)], Some("str"), Ok(XlsxCellValue::InlineString("Hello \n".into())), Some(1), Some(0));
    verify("plain-error", vec![element("v", "", &["#REF!"], false)], Some("e"), Ok(XlsxCellValue::Error("#REF!".into())), Some(1), Some(0));
    verify("inline-rich", vec![element("is", "", &["text"], false)], Some("inlineStr"), Ok(XlsxCellValue::InlineString("text".into())), Some(1), Some(0));
    let scope = vec![(String::new(), SML_NS.into())];
    let mut masters = SharedFormulas::new();
    let node = xml("c", &[], vec![xml("f", &[("t", "shared"), ("si", "3")], vec![XmlNode::Text { text: "A1".into() }])]);
    record_shared_master(&mut masters, &node, &scope, SML_NS, (1, 0)).unwrap();
    let master = masters.get("3").unwrap();
    assert_eq!((&*master.expr, master.row, master.col), ("A1", 1, 0));
    let follower = vec![xml("f", &[("t", "shared"), ("si", "3")], vec![])];
    let projected = extract_cell_value(&follower, &scope, SML_NS, None, 2, "worksheet", &masters, Some((2, 0))).unwrap();
    assert_eq!(projected, XlsxCellValue::Formula { expr: "A1 shifted 2:0".into(), cached: None });
""")
checks.append(f'println!("{len(fixture)} actual Rust projection cases passed, including absolute allocation counts and shared formula metadata");')
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as temporary:
    directory = Path(temporary)
    rust = directory / "lexemes.rs"
    rust.write_text("\n".join((actual, "mod escaped {", escaped, "}\nuse escaped::decode_cell_text;", harness, *checks, "}")))
    binary = directory / "lexemes"
    subprocess.run([Path.home() / ".cargo/bin/rustc", "--edition=2024", "-A", "dead_code", "-o", binary, rust], check=True)
    subprocess.run([binary], check=True)
