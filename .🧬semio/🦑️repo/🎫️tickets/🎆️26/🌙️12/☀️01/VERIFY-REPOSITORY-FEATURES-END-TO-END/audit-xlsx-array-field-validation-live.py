"""🧪 Run the live array field cursor with the actual A1 range parser."""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
editor = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store/🦀️.rs").parents[2]
range_source = editor.parent / "🧬️schema/💡️inferences/🧮️array-formula/📐️range/🦀️.rs"
owner = editor / "📨️array-input/🔎️validation/🦀️.rs"
unit = editor / "🧪️tests/🔬️unit/🦀️.rs"
fixture = editor / "🧪️tests/🧫️fixtures/🧮️array-field-validation/🧾️.tsv"
assert fixture.read_bytes() == (ticket / "xlsx-array-field-cases.tsv").read_bytes()
live = owner.read_text().split("\n", 2)[2]
law = unit.read_text()
law = law[law.index("#[test]\nfn retained_array_validation_has_one_unit_parity"):]
law = law[:law.index("\n}") + 2]
law = law.replace("use super::array_input::{ArrayFieldStatus, ArrayFieldValidation};", "")
law = law.replace("../🧫️fixtures/🧮️array-field-validation/🧾️.tsv", "cases.tsv")
header = f'''const XLSX_MAX_COLUMN: u32 = 16383;
const XLSX_MAX_ROW: u32 = 1048576;
#[path = "{range_source.resolve().as_posix()}"] mod range;
use range::ArrayRangeCursor;
'''
with tempfile.TemporaryDirectory(prefix="live-array-field-", dir=ticket / "🗑️generated") as work:
    place = Path(work)
    src = place / "law.rs"
    src.write_text(header + live + law, encoding="utf-8")
    (place / "cases.tsv").write_bytes(fixture.read_bytes())
    executable = place / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([shutil.which("rustc"), "--edition=2021", "--test", str(src), "-o", str(executable)], check=True, timeout=30)
    subprocess.run([str(executable)], check=True, timeout=10)
