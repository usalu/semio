import json
import shutil
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

domain = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any") / "🧬️schema/🔺️diff"
source = (domain / "🗂️keyed-row-sections/🦀️.rs").read_text()
start = source.index("pub struct Iso16757SelectionConstraintsInserted")
stop = source.index("/// 🔑️ A `part_number_inputs`", start)
body = "\n".join(line for line in source[start:stop].splitlines() if not line.startswith("#["))
body = body.replace("pub struct Iso16757", "#[derive(Clone, Debug, PartialEq)]\npub struct Iso16757")
fixtures = json.loads((domain / "🧪️tests/🔬️unit/selection-sequence.json").read_text())
vectors = []
for case in fixtures:
    def rows(ids):
        return "vec![" + ",".join("row(" + json.dumps(id) + ")" for id in ids) + "]"

    steps = []
    for step in case["steps"]:
        if insert := step["inserted"]:
            steps.append(f'Step::insert({insert["index"]}, row({json.dumps(insert["row"]["id"])}))')
        else:
            remove = step["removed"]
            steps.append(f'Step::remove({remove["index"]}, {json.dumps(remove["expectedId"])}.into())')
    expected = "None" if case["expected"] is None else "Some(" + rows(case["expected"]) + ")"
    name = json.dumps(case["name"])
    vectors.append(f'check({name}, {rows(case["base"])}, vec![{",".join(steps)}], {expected});')

prelude = """
mod protocol {
    #[derive(Debug)]
    pub struct MutationApplyError;
    impl MutationApplyError {
        pub fn new(_: &str, _: &str) -> Self { Self }
        pub fn at(self, _: [String; 1]) -> Self { self }
    }
}
mod semio_s_artifact_norm_iso16757_model {
    pub mod part_1 {
        #[derive(Clone, Debug, PartialEq)]
        pub struct SelectionConstraint { pub id: String }
    }
}
mod actual {
    use crate::{protocol, semio_s_artifact_norm_iso16757_model};
"""
harness = """
}
use actual::{Iso16757SelectionConstraintsRows as Edit, Iso16757SelectionConstraintsStep as Step};
use semio_s_artifact_norm_iso16757_model::part_1::SelectionConstraint as Row;
fn row(id: &str) -> Row { Row { id: id.into() } }
fn check(name: &str, base: Vec<Row>, steps: Vec<Step>, expected: Option<Vec<Row>>) {
    let mut edit = Edit { steps: vec![] };
    for step in steps {
        edit.absorb_rows(Edit { steps: vec![step] });
    }
    let applied = edit.apply_rows(&base).ok();
    assert_eq!(applied, expected, "{name}");
    if let Some(after) = applied {
        assert_eq!(edit.inverse_rows(&base).apply_rows(&after).unwrap(), base, "{name}");
    }
}
fn main() {
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="selection-", dir=generated) as tmp:
    source = Path(tmp) / "main.rs"
    binary = Path(tmp) / "witness"
    source.write_text(prelude + body + harness + "\n".join(vectors) + "\n}")
    compiler = shutil.which("rustc")
    if compiler is None:
        raise RuntimeError("rustc is unavailable")
    subprocess.run([compiler, "--edition=2024", "-Awarnings", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
if not any(generated.iterdir()):
    generated.rmdir()
print(f"{len(vectors)} selection vectors passed in the isolated production Rust implementation")
