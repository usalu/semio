"""✍️ Compiles the draft readers of the ISO 16757 editor from the live source with rustc against hand stubs of the plugin crates and runs the table of refused drafts. Needs the output of iso16757-checks-witness.py. It does not replace the cargo tests."""
import copy, json, subprocess, sys
from pathlib import Path
rustc, output = sys.argv[1], Path(sys.argv[2])
root = next(p for p in Path(__file__).resolve().parents if (p / "CLAUDE.md").exists())
subset = next((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*"))
editor, fixtures, work = subset / "✏️editor", subset / "🧪️tests/🧫️fixtures", output / "drafts"
work.mkdir(exist_ok=True)
read = lambda path: path.read_text()


def between(source, start, end):
    begin = source.index(start)
    return source[begin:source.index(end, begin)]


def pointer(tree, at):
    keys = at.strip("/").split("/")
    for key in keys[:-1]: tree = tree[int(key) if isinstance(tree, list) else key]
    return tree, int(keys[-1]) if isinstance(tree, list) else keys[-1]


document = json.loads(read(fixtures / "🧬️mutations/🚦️change-script-limits/✅apply/🔣️.before.json"))
cases = json.loads(read(fixtures / "✍️draft-refusals/🔣️.json"))
for case in cases:
    tree = copy.deepcopy(document)
    for edit in case.pop("edits"):
        holder, key = pointer(tree, edit["at"])
        holder[key] = [holder[key][0]] * edit["repeat"] if "repeat" in edit else edit["value"]
    case["document"] = tree
(work / "cases.json").write_text(json.dumps(cases, ensure_ascii=False))
local = lambda text: text.replace("use semio_framework_diagnostic", "use crate::stub").replace("use semio_plugin", "use crate::stub").replace("use semio_ui_locale", "use crate::stub")
drafts = local(read(editor / "📤️export-faults/✍️drafts/🦀️.rs").split("#[cfg(test)]")[0]).replace("//! ", "// ")
selection = between(read(editor / "🎯️selection-draft/🦀️.rs"), "const LABELS_EN", "#[cfg(test)]")
evidence_source = read(editor / "🔍️type5-evidence/🦀️.rs")
evidence = between(evidence_source, "const LABELS_EN", "pub(crate) fn render(") + between(evidence_source, "/// 🎯️ The product a draft path belongs to", "#[cfg(test)]")
symbolic = between(read(editor / "📐️symbolic-draft/🦀️.rs"), "pub(crate) fn resolve_path(", "pub(crate) fn render(")
field = between(read(editor / "🎮️commands/✏️set-field/🦀️.rs"), "/// ✍️ What one entry writes", "pub fn handle(")
class_of = between(read(subset / "🖐️handcrafted/🧮️projection/🦀️.rs"), "pub fn class_of(", "const TYPE5_VARIANT_COLLECTION")
selector = "pub fn selector_safe(id: &str) -> bool { !id.is_empty() && !id.contains(['.', '[', ']', '=']) }"
(work / "main.rs").write_text(f'''
use semio_s_artifact_norm_iso16757_model as model; use model::Iso16757Snapshot;
mod stub {{
    #[derive(Clone, Debug, PartialEq)] pub struct TextSpan {{ pub line: u32, pub column: u32 }} impl TextSpan {{ pub fn at(line: u32, column: u32) -> Self {{ Self {{ line, column }} }} }}
    pub enum FaultOrigin {{ App }} pub struct FaultCode(pub String); impl FaultCode {{ pub fn new(code: &str) -> Self {{ Self(code.into()) }} }}
    pub struct Fault {{ pub code: FaultCode, pub span: Option<TextSpan>, pub value: String }}
    impl Fault {{ pub fn new(_: FaultOrigin, code: FaultCode, _: &str) -> Self {{ Self {{ code, span: None, value: String::new() }} }} pub fn with_param(mut self, _: &str, value: String) -> Self {{ self.value = value; self }} }}
    pub struct LocalizedLabel(pub String, pub String); impl LocalizedLabel {{ pub fn native(en: &str, de: &str) -> Self {{ Self(en.into(), de.into()) }} }}
    pub fn to_json_string<T: std::fmt::Debug>(value: &T) -> String {{ format!("{{value:?}}") }}
}}
mod export_faults {{ pub mod drafts {{ {drafts} }} }}
mod handcrafted {{ pub mod projection {{ use crate::model::Iso16757Snapshot; {class_of} {selector} }} }}
mod selection_draft {{ use crate::export_faults::drafts::*; use crate::stub::to_json_string; use crate::model::{{CatalogueValue, Iso16757Snapshot, part_1::{{ConstraintOperator, SelectionConstraint}}}}; pub(crate) const PATH: &str = "selection.conditionDraft"; {selection} }}
mod type5_evidence {{ use crate::export_faults::drafts::*; use crate::stub::to_json_string; use crate::model::{{Iso16757Snapshot, part_1::{{RecognitionAssessment, RecognitionResult, Type5Evidence, valid_type5_assessed_at}}, part_2::shape_fingerprint}}; {evidence} }}
mod symbolic_draft {{ use crate::model::Iso16757Snapshot; {symbolic} }}
mod set_field {{ use crate::export_faults::drafts::*; use crate::model::Iso16757Snapshot; pub struct SetField {{ pub path: String, pub value_json: String }} {field} }}
fn main() {{
    use semio_framework_value::{{Json, Read}};
    let get = |row: &Json, name: &str| -> Json {{ let Json::Map(rows) = row else {{ panic!("map") }}; rows.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()).expect("field") }};
    let Json::List(cases) = Json::parse(&std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap()) else {{ panic!("list") }};
    let notices: Vec<_> = export_faults::drafts::notices().collect(); let (mut wrong, mut seen) = (0, std::collections::BTreeSet::new());
    for case in &cases {{
        let id = String::read(&get(case, "id")); let refusal = get(case, "refusal");
        let payload = set_field::SetField {{ path: String::read(&get(case, "path")), value_json: String::read(&get(case, "text")) }};
        let found = set_field::entry(&Iso16757Snapshot::read(&get(case, "document")), &payload).map_err(stub::Fault::from);
        let ok = match (&found, &refusal) {{
            (Ok(_), Json::Null) => true,
            (Err(fault), Json::Map(_)) => {{ seen.insert(fault.code.0.clone()); fault.code.0 == String::read(&get(&refusal, "code")) && fault.span.as_ref().map(|s| s.line) == Option::<u32>::read(&get(&refusal, "line")) && fault.value == String::read(&get(&refusal, "value")) }}
            _ => false,
        }};
        wrong += usize::from(!ok);
        match &found {{ Ok(entry) => println!("{{}} {{id}}: {{entry:?}}", if ok {{ "ok" }} else {{ "WRONG" }}), Err(fault) => {{ let text = &notices.iter().find(|(code, _)| *code == fault.code.0).expect("notice").1; println!("{{}} {{id}} [{{:?}}]: {{}} | {{}}", if ok {{ "ok" }} else {{ "WRONG" }}, fault.span.as_ref().map(|s| s.line), text.0.replace("{{value}}", &fault.value), text.1.replace("{{value}}", &fault.value)) }} }}
    }}
    println!("{{}} cases, {{wrong}} wrong, without a case: {{:?}}", cases.len(), notices.iter().map(|(code, _)| *code).filter(|code| !seen.contains(*code)).collect::<Vec<_>>());
    std::process::exit(i32::from(wrong > 0));
}}
''')
names = ["semio_framework_value", "semio_s_artifact_norm_iso16757_model"]
subprocess.run([rustc, "--edition", "2024", "-Copt-level=1", "-Aunused", "-Adead_code", "-L", str(output), *[p for n in names for p in ("--extern", f"{n}={output}/lib{n}.rlib")], str(work / "main.rs"), "-o", str(work / "driver")], check=True)
sys.exit(subprocess.run([work / "driver", work / "cases.json"]).returncode)
