"""Check shared Excel literal-array cases against LibreOffice XLSX output."""
import json
from pathlib import Path
from subprocess import run
import sys

root = Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
fixture = json.loads((base / "🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧱️array-literals.json").read_text())
case = fixture["scalar"]["cases"][0]
cells, expected = case["sheets"][0]["cells"], case["expected"]
cases = []
for address in ("A1", "A2", "A3", "A4", "A5", "A8", "A9"):
    result = expected["S!" + address]
    cases.append({"formula": cells[address][1:], "result": result["error"] if isinstance(result, dict) else result})
cases.extend(fixture["arrays"][:4])
output = Path(__file__).parent / "🗑️generated/array-literal-oracle"
output.mkdir(parents=True, exist_ok=True)
source = output / "cases.json"
source.write_text(json.dumps(cases))
run([sys.executable, str(Path(__file__).parent / "libreoffice-oracle.py"), str(source), str(output)], check=True)
