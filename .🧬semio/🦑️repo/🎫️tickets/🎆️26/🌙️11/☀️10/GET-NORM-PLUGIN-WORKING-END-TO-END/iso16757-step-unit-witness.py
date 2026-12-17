import json
import shutil
import sqlite3
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

domain = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-step-geometry")
fixture = json.loads((domain / "🧪️tests/selection.json").read_text())
source = (domain / "🦀️.rs").read_text()
start = source.index("    fn match_box")
body = source[start:source.index("\n    ///", start)]
body = body.replace("semio_s_artifact_norm_iso16757_model::part_2::GeometryObject", "crate::static_box::GeometryObject")
catalogue = domain.parent.parent / "📐️static-box/🦀️.rs"
static_source = catalogue.read_text()
static_source = static_source[static_source.index("#[derive"):static_source.index("/// 🔐️")]
prelude = """
mod static_box {
    use std::collections::BTreeMap;
    pub(crate) enum GeometryNode { Primitive { kind: String, parameters: BTreeMap<String, f64> }, Empty }
    pub(crate) struct GeometryObject { pub parameter_bindings: Vec<()>, pub shape: Option<GeometryNode> }
"""
harness = """
}
struct StepBoxSelection;
impl StepBoxSelection {
BODY
}
fn check(target: &str, id: &str, dims: [f64; 3], expected: Result<Option<[f64; 3]>, static_box::BoxFault>) {
    let parameters = ["width", "height", "depth"].into_iter().zip(dims).map(|(key,value)| (key.to_owned(),value)).collect();
    let object = static_box::GeometryObject { parameter_bindings: vec![], shape: Some(static_box::GeometryNode::Primitive { kind: "box".into(), parameters }) };
    assert_eq!(StepBoxSelection::match_box(target, id, &object), expected);
}
fn main() {
"""
tests = []
oracle = sqlite3.connect(":memory:")
for item in fixture["items"]:
    target, id = fixture["target"], item["id"]
    width, height, depth = item["dimensions"]
    (result, x, y, z) = oracle.execute("""
       WITH params(id, target, w, h, d) AS (VALUES (?, ?, ?, ?, ?))
       SELECT CASE WHEN id <> target THEN 'skip'
                   WHEN min(w,h,d) <= 0 THEN 'invalid'
                   ELSE 'select' END, w,d,h
       FROM params
    """, (id, target, width, height, depth)).fetchone()
    assert result == item["result"], item
    if result == "select":
        assert [x, y, z] == item["xyz"], item
    expected = {"skip":"Ok(None)", "invalid":"Err(static_box::BoxFault::Invalid)"}.get(result)
    if expected is None:
        expected = "Ok(Some(" + repr([float(value) for value in item["xyz"]]) + "))"
    tests.append(f"check({json.dumps(target)}, {json.dumps(id)}, {[float(width), float(height), float(depth)]}, {expected});")
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="step-units-", dir=generated) as tmp:
    path = Path(tmp) / "main.rs"
    binary = Path(tmp) / "witness"
    rustc = shutil.which("rustc")
    assert rustc
    path.write_text(prelude + static_source + harness.replace("BODY", body) + "\n".join(tests) + "\n}")
    subprocess.run([rustc, "--edition=2024", "-Awarnings", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
if not any(generated.iterdir()):
    generated.rmdir()
print(f"{len(tests)} STEP selection cases matched isolated production Rust and independent SQLite in metres.")
