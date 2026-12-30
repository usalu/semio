from pathlib import Path
import json
import shutil
import sqlite3
import subprocess

ticket = Path(__file__).resolve().parent
root = Path.cwd()
inspection = root / "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔎️inspection"
source = (inspection / "🎛️controls/🦀️.rs").read_text()
start = source.index("pub(super) fn quality_has_results(")
end = source.index("/// 🪪️ The window kind", start)
fragment = source[start:end].replace("pub(super) fn", "fn")
assert "quality_missing_words(quality_has_results(scene))" in source
out = ticket / "🗑️generated/28/quality-unavailable-isolated"
out.mkdir(parents=True, exist_ok=True)
code = """struct Results { sparse: Option<()>, dense: Option<()>, trajectory: Option<()>, qc: Option<()> }
struct RemodelingSnapshot { results: Results }
""" + fragment + """
fn main() {
    for mask in 0..16 {
        let scene = RemodelingSnapshot { results: Results { sparse: (mask & 1 != 0).then_some(()), dense: (mask & 2 != 0).then_some(()), trajectory: (mask & 4 != 0).then_some(()), qc: (mask & 8 != 0).then_some(()) } };
        let (en, de) = quality_missing_words(quality_has_results(&scene));
        println!("{mask}\\t{en}\\t{de}");
    }
}
"""
(out / "main.rs").write_text(code)
subprocess.run([shutil.which("rustc"), "--edition=2021", str(out / "main.rs"), "-o", str(out / "probe")], check=True, timeout=30)
lines = subprocess.check_output([str(out / "probe")], text=True, timeout=10).splitlines()
expected = json.loads((inspection / "🧪️tests/🧫️fixtures/🔣️.json").read_text())["qualityUnavailable"]
db = sqlite3.connect(":memory:")
for mask, line in enumerate(lines):
    present = bool(db.execute("SELECT (? & 1) != 0 OR (? & 2) != 0 OR (? & 4) != 0 OR (? & 8) != 0", (mask,) * 4).fetchone()[0])
    row = next(row for row in expected if row["hasResults"] == present)
    assert line == f"{mask}\t{row['en']}\t{row['de']}"
print("actual extracted Rust matches the neutral messages and SQLite oracle for 16 result states")
