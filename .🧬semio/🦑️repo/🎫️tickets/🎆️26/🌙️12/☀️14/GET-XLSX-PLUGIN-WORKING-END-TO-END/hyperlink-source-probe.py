"""🔗 Validate worksheet-owned hyperlink metadata and run the actual projection source."""
import json
import subprocess
from pathlib import Path
from xml.dom import minidom
from lxml import etree

from openpyxl.utils.cell import range_boundaries

here = Path(__file__).parent
scope = {"__file__": str(here / "targeted-protection-probe.py")}
exec((here / "targeted-protection-probe.py").read_text(encoding="utf-8").split("out=here/")[0], scope)
base = scope["base"]
q = scope["q"]
vocabulary = scope["vocab"]
fixture = json.loads((base / "👁️viewer/🧪️tests/🧫️fixtures/hyperlink-preview.json").read_text(encoding="utf-8"))
strict_main = "http://purl.oclc.org/ooxml/spreadsheetml/main"
transitional_main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
strict_rel = "http://purl.oclc.org/ooxml/officeDocument/relationships"
transitional_rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
opc = "http://schemas.openxmlformats.org/package/2006/relationships"
checks = []

for case in fixture["cases"]:
    main, rel = (strict_main, strict_rel) if case["profile"] == "strict" else (transitional_main, transitional_rel)
    root = etree.Element(f"{{{main}}}worksheet", nsmap={None: main, "r": rel})
    links = etree.SubElement(root, f"{{{main}}}hyperlinks")
    link = etree.SubElement(links, f"{{{main}}}hyperlink", ref=case["reference"])
    if case["id"] is not None:
        link.set(f"{{{rel}}}id", case["id"])
    if case["location"] is not None:
        link.set("location", case["location"])
    relation_tree = etree.Element(f"{{{opc}}}Relationships")
    for item in case["relationships"]:
        name = transitional_rel + "/hyperlink" if item["type"] == "transitional-hyperlink" else rel + "/" + item["type"]
        etree.SubElement(relation_tree, f"{{{opc}}}Relationship", Id=item["id"], Type=name, TargetMode=item["mode"], Target=item["target"])
    data = etree.tostring(root)
    link = etree.fromstring(data).find(f"{{{main}}}hyperlinks/{{{main}}}hyperlink")
    reference = link.get("ref")
    actual_target = None
    try:
        left, top, right, bottom = range_boundaries(reference)
        valid = None not in (left, top, right, bottom) and 1 <= left <= right <= 16384 and 1 <= top <= bottom <= 1048576
    except ValueError:
        valid = False
    if not valid:
        actual_scope = "ignored"
    elif link.get(f"{{{rel}}}id") is not None:
        matches = [item for item in relation_tree if item.get("Id") == link.get(f"{{{rel}}}id") and item.get("Type") == rel + "/hyperlink" and item.get("TargetMode") == "External"]
        actual_scope = "external" if len(matches) == 1 else "unavailable"
        actual_target = matches[0].get("Target") if len(matches) == 1 else None
    else:
        actual_target = link.get("location")
        actual_scope = "workbook" if actual_target is not None else "unavailable"
    assert (actual_scope, actual_target) == (case["scope"], case["target"]), case["name"]
    node = scope["node"](minidom.parseString(data).documentElement)
    plans = []
    for item in relation_tree:
        plans.append(f'LinkRelation {{ id: {q(item.get("Id"))}.into(), rel_type: {q(item.get("Type"))}.into(), target: {q(item.get("Target"))}.into(), target_mode: OpcTargetMode::{item.get("TargetMode")} }}')
    option = lambda value: "None" if value is None else f"Some({q(value)})"
    checks.append(f'projection::check({node}, vec![{",".join(plans)}], {q(actual_scope)}, {option(actual_target)}, {option(case["location"])});')

source = (base / "🧬️schema/hyperlink.rs").read_text(encoding="utf-8")
ui = (base / "👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/link-preview.rs").read_text(encoding="utf-8")
helpers = vocabulary[vocabulary.index("pub fn namespace_scope("):vocabulary.index("/// 🔗️ The namespaces a workbook part binds")]
letters = vocabulary[vocabulary.index("pub fn column_letter("):vocabulary.index("//#endregion 🔖️ColumnLetters")]
preamble = scope["preamble"].split("struct XlsxSnapshot", 1)[0]
model = r"""
const R_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const R_NS_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships";
#[derive(PartialEq, Eq)] enum OpcTargetMode { External, Internal }
struct LinkRelation { id: String, rel_type: String, target: String, target_mode: OpcTargetMode }
struct LinkOpc(Vec<LinkRelation>);
impl LinkOpc { fn relationships_for(&self, _: &str) -> &[LinkRelation] { &self.0 } }
struct XlsxSnapshot { opc: LinkOpc }
struct PreparedWorksheet<'a>(&'a XmlNode);
impl PreparedWorksheet<'_> { fn source(&self) -> (&str, &XmlNode) { ("sheet", self.0) } }
struct WorksheetVisibility(Vec<(u32, u32)>);
impl WorksheetVisibility {
    fn visible_before(&self, boundary: u32) -> u32 {
        boundary - self.0.iter().map(|&(start, end)| boundary.min(end).saturating_sub(start)).sum::<u32>()
    }
}
#[derive(Clone, Copy)] enum Locale { En, De }
"""
tests = r"""
impl LinkPreviews<'_> { fn captions(&self, locale: Locale) -> impl Iterator<Item=String> + '_ { self.items.iter().map(move |(area,_,target)| caption(*area,target,locale)) } }
pub(super) fn check(root: XmlNode, relations: Vec<LinkRelation>, category: &str, expected: Option<&str>, location: Option<&str>) {
    let source = XlsxSnapshot { opc: LinkOpc(relations) };
    let sheet = PreparedWorksheet(&root);
    let whole = WorksheetVisibility(Vec::new());
    let result = previews(&source, &sheet, &whole, &whole);
    assert!(!result.incomplete);
    match category {
        "ignored" => assert_eq!(result.len(), 0),
        "external" => assert_eq!(result.items[0].2, Target::External(expected.unwrap(), location)),
        "workbook" => assert_eq!(result.items[0].2, Target::Workbook(expected.unwrap())),
        "unavailable" => assert_eq!(result.items[0].2, Target::Unavailable),
        _ => unreachable!(),
    }
    if let Some((bounds, _, target)) = result.items.first() {
        let resolved = external_target(&source, &sheet, *bounds);
        assert_eq!(resolved, match target { Target::External(url, _) => Some(*url), _ => None });
    }
    for caption in result.captions(Locale::De) {
        assert!(caption.len() <= 340);
    }
}
pub(super) fn axis_filters() {
    let hyperlink = |reference| xml("hyperlink", &[("ref", reference), ("location", "Main!A1")], vec![]);
    let prefix = |entries| xml("worksheet", &[("xmlns", SML_NS)], vec![xml("hyperlinks", &[], entries)]);
    let root = prefix(vec![hyperlink("A1"), hyperlink("B2"), hyperlink("C2:D4"), hyperlink("D6"), hyperlink("D6")]);
    let source = XlsxSnapshot { opc: LinkOpc(Vec::new()) };
    let sheet = PreparedWorksheet(&root);
    let rows = WorksheetVisibility(vec![(1, 2)]);
    let columns = WorksheetVisibility(vec![(1, 2)]);
    let result = previews(&source, &sheet, &rows, &columns);
    assert!(result.incomplete);
    assert_eq!(external_target(&source, &sheet, ((6, 3), (6, 3))), None);
    assert_eq!(result.captions(Locale::En).collect::<Vec<_>>(), ["Workbook link at A1 → Main!A1", "Workbook link at C2:D4 → Main!A1"]);
    assert_eq!(display("a\u{202e}b\u{0007}c"), "a�b�c");
}
"""
rust = "\n".join([preamble, model, helpers.replace(scope["model"], "XmlNode"), letters, "mod projection { use super::*;", source[source.index("const TRANSITIONAL_HYPERLINK"):], ui[ui.index("fn display("):], tests, "}", "fn main() {", "\n".join(checks), "projection::axis_filters(); }"])
output = here / "🗑️generated"
output.mkdir(exist_ok=True)
generated = output / "hyperlink-source-probe.rs"
binary = output / "hyperlink-source-probe"
generated.write_text(rust, encoding="utf-8")
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
subprocess.run([rustc, "--edition=2024", "-Awarnings", "-o", binary, generated], check=True)
subprocess.run([binary], check=True)
print(f'{len(fixture["cases"])} independent and actual-source hyperlink cases passed')
