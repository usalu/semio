"""🧪 Compare retained calculation placement with the live workbook planner."""
from pathlib import Path
import json
import re
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
schema = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema")
address = (schema / "🗣️vocabulary/🏷️qualified-names/🦀️.rs").read_text()
vocabulary = (schema / "🗣️vocabulary/🦀️.rs").read_text()
calc = schema / "🧬️mutations/🔁️calculation-properties"
planner = (calc / "🦀️.rs").read_text()
cases = json.loads((calc / "🧪️tests/🔣️.json").read_bytes())
stage = (ticket / "xlsx-calculation-placement-stage.rs").read_text().split("\n", 2)[2]
cursor_begin = address.rfind("#[derive", 0, address.index("pub struct WorksheetQualifiedNameCursor"))
cursor_end = len(address)
helpers = vocabulary[vocabulary.index("pub fn namespace_scope"):vocabulary.index("/// 🧭️ Resolves an attribute")].replace("semio_s_artifact_stdio_xml::schema::snapshot::XmlNode", "XmlNode")
constants = re.findall(r"^pub const SML_NS(?:_STRICT)?: &str = .*?;$", vocabulary, re.M)
assert len(constants) == 2
cold = planner[planner.index("struct CalculationProperties"):planner.index("/// 🔄️ Requests calculation")]
edit_stage = (ticket / "xlsx-calculation-edit-stage.rs").read_text().split("\n", 2)[2]
cold_edit = planner[planner.index("pub(super) fn plan_full_calculation("):planner.index("impl protocol::MutationKind<XlsxSnapshot")]
cold_edit = cold_edit.replace("pub(super) fn", "fn")
xml_schema = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema")
diff_source = (xml_schema / "🔺️diff/🦀️.rs").read_text()
kinds = []
for name in ("XmlNodeDiff", "XmlElementDiff", "XmlAttributesDiff", "XmlChildrenDiff", "XmlChildAdded", "XmlChildModified", "XmlAttrModified"):
    found = re.findall(rf"^pub (?:struct|enum) {name} {{\n.*?^}}", diff_source, flags=re.M | re.S)
    assert len(found) == 1, name
    body = re.sub(r"^\s*#\[.*?\]\s*\n", "", found[0], flags=re.M)
    default = ", Default" if name.endswith("Diff") and name != "XmlNodeDiff" else ""
    kinds.append(f"#[derive(Clone, Debug, PartialEq{default})]\n{body}")
header = r"""
#[derive(Clone, Debug, PartialEq)]
pub struct XmlAttr { name: String, value: String }
type XmlAttrAdded = XmlAttr;
#[derive(Clone, Debug, PartialEq)]
pub enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text }
struct Document { root: Option<XmlNode> }
struct Part { path: String, document: Document }
struct XlsxSnapshot { target: String, workbook: Part }
#[derive(Clone, Debug, PartialEq)]
pub struct SetCalculationProperties { part_path: String, node: Option<XmlNode>, index: Option<usize> }
#[derive(Debug, PartialEq)]
enum XlsxMutation { SetCalculationProperties(SetCalculationProperties) }
type XlsxDiff = Vec<(String, XmlNodeDiff)>;
struct XlsxPlan { diff: XlsxDiff, inverse: Vec<XlsxMutation> }
fn root_edits_diff(edits: XlsxDiff) -> XlsxDiff { edits }

impl XlsxSnapshot {
    fn workbook_part_path(&self) -> Option<String> { Some(self.target.clone()) }
    fn xml_part(&self, path: &str) -> Option<&Part> { (path.trim_start_matches('/') == self.workbook.path).then_some(&self.workbook) }
}
"""
rows = []
for case in cases:
    attrs = case.get("original")
    attrs = "None" if attrs is None else "Some(&[" + ",".join(f"({json.dumps(k)},{json.dumps(v)})" for k,v in attrs.items()) + "])"
    target = json.dumps(case.get("resolvedTarget", "xl/workbook.xml"))
    stored = json.dumps(case.get("storedKey", "xl/workbook.xml"))
    rows.append(f"({json.dumps(case.get('namespace') or 'TRANSITIONAL')}, {attrs}, {target}, {stored})")
fixture = ",\n".join(rows)
law = r"""
fn node(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
}
fn run(root: &XmlNode, uri: &str) -> Result<CalculationPlacement, &'static str> {
    let mut cursor = CalculationPlacementCursor::default();
    assert_eq!(cursor.advance(root, uri, 0), Ok((0, None)));
    for _ in 0..10000 {
        let (work, result) = cursor.advance(root, uri, 1)?;
        assert_eq!(work, 1);
        if let Some(result) = result {
            assert_eq!(cursor.advance(root, uri, 1), Ok((0, Some(result))));
            return Ok(result);
        }
    }
    panic!("placement did not finish")
}
#[test]
fn same_insertion_and_existing_calc_flag_as_live_planner() {
    let cases: &[(&str, Option<&[(&str, &str)]>, &str, &str)] = &[__FIXTURE__];
    for &(uri, attrs, target, stored) in cases {
        let uri = if uri == "TRANSITIONAL" { SML_NS } else { uri };
        let mut children = vec![XmlNode::Text, node("other:calcPr", &[], vec![]), node("sheets", &[], vec![])];
        if let Some(attrs) = attrs { children.push(node("s:calcPr", attrs, vec![])); }
        children.push(node("extLst", &[], vec![]));
        children.push(node("pivotCaches", &[], vec![]));
        let root = node("s:workbook", &[("xmlns", uri), ("xmlns:s", uri), ("xmlns:other","foreign")], children);
        let snapshot = XlsxSnapshot { target: target.into(), workbook: Part { path: stored.into(), document: Document { root: Some(root) } } };
        let expected = properties(&snapshot, target).unwrap();
        let actual = run(snapshot.workbook.document.root.as_ref().unwrap(), uri).unwrap();
        assert_eq!(actual.insertion, expected.insertion);
        let location = expected.existing.map(|(index, node)| {
            let XmlNode::Element { attrs, .. } = node else { unreachable!() };
            let full = attrs.iter().position(|attr| attr.name == "fullCalcOnLoad");
            CalculationLocation { index, full_calc_attribute: full, already_enabled: full.is_some_and(|i| matches!(attrs[i].value.as_str(), "true" | "1")) }
        });
        assert_eq!(actual.existing, location);
        let layout = actual;
        let old = expected.existing.map(|(_, node)| node);
        let make_parts = || {
            let mut forward = old.cloned().unwrap_or_else(|| node("s:calcPr", &[], vec![]));
            let XmlNode::Element { attrs, .. } = &mut forward else { unreachable!() };
            attrs.reserve(1);
            CalculationEditParts {
                forward_path: stored.into(), inverse_path: target.into(),
                original: old.cloned(), forward: Some(forward),
                flag: Some(XmlAttr { name: "fullCalcOnLoad".into(), value: "1".into() }),
                modified: if old.is_some() { Vec::with_capacity(1) } else { Vec::new() },
                added: if old.is_none() { Vec::with_capacity(1) } else { Vec::new() },
            }
        };
        let Some(expected_edit) = plan_full_calculation(&snapshot, true).unwrap() else {
            assert!(CalculationEditCursor::new(layout, make_parts()).is_err());
            continue;
        };
        let expected_edit = expected_edit.plan(&snapshot, true).unwrap();
        for steps in 0..=2 {
            let parts = make_parts();
            let original_forward = parts.forward.clone();
            let flag = parts.flag.as_ref().unwrap().value.as_ptr();
            let mut cursor = CalculationEditCursor::new(layout, parts).ok().unwrap();
            assert!(!cursor.advance(0));
            for _ in 0..steps { cursor.advance(1); }
            let owned = cursor.cancel();
            assert_eq!(owned.forward, original_forward);
            assert_eq!(owned.flag.unwrap().value.as_ptr(), flag);
            assert!(owned.modified.is_empty() && owned.added.is_empty());
        }
        let mut cursor = CalculationEditCursor::new(layout, make_parts()).ok().unwrap();
        assert!(!cursor.advance(1));
        assert!(cursor.advance(1));
        let result = cursor.finish().ok().unwrap();
        assert_eq!(vec![(result.forward_path, result.forward)], expected_edit.diff);
        assert_eq!(vec![XlsxMutation::SetCalculationProperties(result.inverse)], expected_edit.inverse);
        assert_eq!(result.displaced_flag.is_some(), layout.existing.is_some_and(|location| location.full_calc_attribute.is_some()));

    }
}
#[test]
fn duplicate_calc_properties_and_unbound_namespace_refuse() {
    let duplicate = node("workbook", &[("xmlns",SML_NS)], vec![node("calcPr", &[("fullCalcOnLoad","true")], vec![]), node("calcPr", &[], vec![])]);
    assert_eq!(run(&duplicate, SML_NS), Err("duplicate workbook calculation properties"));
    let unbound = node("workbook", &[("xmlns",SML_NS)], vec![node("bad:calcPr", &[], vec![])]);
    assert_eq!(run(&unbound, SML_NS), Err("unbound workbook child namespace"));
}
""".replace("__FIXTURE__", fixture)
rustc = shutil.which("rustc")
assert rustc is not None
with tempfile.TemporaryDirectory(prefix="calc-location-", dir=ticket / "🗑️generated") as work:
    source = Path(work) / "law.rs"
    source.write_text("\n".join([header,*constants,helpers,address[cursor_begin:cursor_end],cold, *kinds, cold_edit, stage, edit_stage, law]), encoding="utf-8")
    exe = Path(work) / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([rustc,"--edition=2021","--test","-A","dead_code",str(source),"-o",str(exe)],check=True,timeout=30)
    subprocess.run([str(exe),"--nocapture"],check=True,timeout=10)
