import json
import pathlib
import sqlite3
import subprocess
import tempfile

root = pathlib.Path(__file__).parent
cases = json.loads((root / "child-generation-fence.json").read_text())["cases"]
assert any(case["binding"] == "captured" and case["current"] != case["captured"] and not case["committed"] and case["action"] == "reject" for case in cases)
legacy = ["continue" for _ in cases]
assert any(actual != case["action"] for actual, case in zip(legacy, cases))
db = sqlite3.connect(":memory:")
for case in cases:
    actual = db.execute("select case when ? = 'independent' or ? = ? then 'continue' when ? then 'finish' else 'reject' end", (case["binding"], str(case["captured"]), str(case["current"]), case["committed"])).fetchone()[0]
    assert actual == case["action"]
module = (root / "child-generation-fence-draft.rs").resolve()
lines = [f'#[path = {json.dumps(str(module), ensure_ascii=False)}] mod fence;', 'use fence::{ToolRunChildGeneration as Binding, ToolRunChildGenerationAction as Action};', 'fn main() {']
for case in cases:
    binding = "Binding::Independent" if case["binding"] == "independent" else f'Binding::Captured({case["captured"]}u64)'
    expected = {"continue":"Continue", "reject":"RejectStale", "finish":"FinishCommitted"}[case["action"]]
    lines.append(f'assert_eq!({binding}.observe({case["current"]}u64, {str(case["committed"]).lower()}), Action::{expected});')
lines.append('println!("child generation fence cases passed"); }')
(root / "🗑️generated").mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=root / "🗑️generated") as temp:
    source = pathlib.Path(temp) / "check.rs"
    binary = pathlib.Path(temp) / "check"
    source.write_text("\n".join(lines))
    subprocess.run(["rustc", "--edition=2021", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("SQLite independent decision oracle passed; parent-only watcher misses child-only invalidation")
