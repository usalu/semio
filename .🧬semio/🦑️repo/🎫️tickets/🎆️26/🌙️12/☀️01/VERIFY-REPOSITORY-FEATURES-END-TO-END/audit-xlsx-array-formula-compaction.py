"""🧪 Exercise actual XLSX formula compaction and allocation preservation."""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
editor = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store/🦀️.rs").parents[2]
base = editor / "📨️array-input/🧮️formula"
text = (base / "🦀️.rs").read_text()
body = text[text.index("struct FormulaBytes"):text.index("/// 📦 Owns the original formula")]
tests = (base / "🧪️/🦀️.rs").read_text().replace("use super::*;", "")
tests = tests.replace("../../../🧪️tests/🧫️fixtures/🧮️array-field-validation/🧾️.tsv", "cases.tsv")
fixture = editor / "🧪️tests/🧫️fixtures/🧮️array-field-validation/🧾️.tsv"
with tempfile.TemporaryDirectory(prefix="formula-compaction-", dir=ticket / "🗑️generated") as work:
    place = Path(work)
    src = place / "law.rs"
    src.write_text(body + tests, encoding="utf-8")
    (place / "cases.tsv").write_bytes(fixture.read_bytes())
    executable = place / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([shutil.which("rustc"), "--edition=2021", "--test", "-O", str(src), "-o", str(executable)], check=True, timeout=30)
    subprocess.run([str(executable)], check=True, timeout=10)
