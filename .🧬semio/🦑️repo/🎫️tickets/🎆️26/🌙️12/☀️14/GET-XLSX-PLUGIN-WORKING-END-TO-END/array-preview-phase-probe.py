"""🧮 Check array creation's actual phase preview with a neutral fixture."""

import json
from pathlib import Path
import shutil
import subprocess
import tempfile

ticket = Path(__file__).parent
editor = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor")
source = (editor / "array-creation-work.rs").read_text()
start = source.index("    pub fn progress_preview(")
end = source.index("\n    }", start) + len("\n    }")
method = source[start:end]
model = """
struct Publication(bool);
impl Publication { fn has_proof(&self) -> bool { self.0 } }
struct ArrayCreationWork { preview: Option<()>, numeric: Option<()>, publication: Publication }
"""
cases = json.loads((ticket / "array-preview-phase.json").read_text())
statements = []
for case in cases:
    present = lambda key: "Some(())" if case[key] else "None"
    publishing = str(case["publishing"]).lower()
    statements.append(f'let owner = ArrayCreationWork {{ preview: {present("preview")}, numeric: {present("numeric")}, publication: Publication({publishing}) }};')
    statements.append('println!("{}", std::str::from_utf8(owner.progress_preview()).unwrap());')

generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
rustc = shutil.which("rustc") or Path.home() / ".cargo/bin/rustc"
with tempfile.TemporaryDirectory(dir=generated) as directory:
    work = Path(directory)
    unit = work / "phase.rs"
    binary = work / ("phase.exe" if __import__("os").name == "nt" else "phase")
    unit.write_text("\n".join((model, "impl ArrayCreationWork {", method, "}", "fn main() {", *statements, "}")))
    subprocess.run([rustc, "--edition=2024", "-o", binary, unit], check=True)
    actual = [json.loads(row) for row in subprocess.check_output([binary], text=True).splitlines()]
expected = [{key: case[key] for key in ("en", "de")} for case in cases]
assert actual == expected, (actual, expected)
job = (editor / "array-command-job.rs").read_text()
assert job.count("preview: self.creation.progress_preview()") == 2, "progress and pending must publish the same phase"
retained = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command")
contract = (retained / "🔖️checkpoint-and-work-contract/🦀️.rs").read_text()
driver = (retained / "🧵️retained-command-job/🦀️.rs").read_text()
assert "fn publishes_checkpoints(&self) -> bool { self.reports_progress() }" in contract
assert "fn publishes_checkpoints(&self) -> bool { (**self).publishes_checkpoints() }" in contract
assert "self.checkpoint_pending = self.work.as_ref().is_none_or(|work| work.publishes_checkpoints());" in driver
assert 'fn publishes_checkpoints(&self) -> bool { false }' in job
assert 'fn reports_progress(&self) -> bool { false }' not in job
print(f"{len(cases)} actual array preview states match the two-locale JSON fixture")
