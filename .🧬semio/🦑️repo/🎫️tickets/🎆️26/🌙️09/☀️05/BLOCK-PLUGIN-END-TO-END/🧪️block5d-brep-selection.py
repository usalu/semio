"""🎯 Verify the exact 5D representation target selector against its neutral fixture."""
import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
import os

owner = Path("✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor") / "🎮️commands/📤️export-brep-source"
fixture = json.loads((owner / "🧪️tests/🔣️.json").read_text())
source = (owner / "🦀️.rs").read_text()
selector = re.search(r"^fn target\(.*?^\}", source, re.M | re.S)
assert selector, "production target router missing"
case_lines = []
for case in fixture:
    proposed = [value.removeprefix("representation:") for value in case["selection"] if value.startswith("representation:")]
    expected = proposed[0] if len(proposed) == 1 else "choose" if proposed else "unique"
    assert case["target"] == expected
    values = ", ".join("String::from(" + json.dumps(value, ensure_ascii=False) + ")" for value in case["selection"])
    case_lines.append("assert_eq!(choice(&[" + values + "]), " + json.dumps(expected, ensure_ascii=False) + ");")
program = """
enum Target<'a> { Unique, Exact(&'a str), Choose }
SELECTOR
fn choice(selection: &[String]) -> &str {
    match target(selection) { Target::Unique => "unique", Target::Choose => "choose", Target::Exact(id) => id }
}
fn main() {
CASES
}
""".replace("SELECTOR", selector[0]).replace("CASES", "\n".join(case_lines))
scratch = Path(__file__).parent / "🗑️generated"
with TemporaryDirectory(prefix="block5d-source-", dir=scratch) as work:
    work = Path(work)
    code = work / "check.rs"
    checked = work / ("check.exe" if os.name == "nt" else "check")
    code.write_text(program)
    compiler = os.environ.get("SEMIO_BREP_SELECTION_RUSTC")
    gate = ["repo", "capacity", "run", "--memory=256", "--cpu=1", "--", compiler] if compiler else ["repo", "tools", "exec", "--light", "rustc", "--"]
    subprocess.run([*gate, "--edition=2024", str(code), "-o", str(checked)], check=True)
    subprocess.run([checked], check=True)
print(f"Verified the actual 5D representation selector on {len(fixture)} neutral cases.")
