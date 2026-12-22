"""Verify fixture matrices with NumPy and spreadsheet caches with LibreOffice."""
import json
from pathlib import Path
from subprocess import run
import sys
import numpy as np

root = Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
fixture = json.loads((base / "🧪️tests/🧫️fixtures/🧮️formula-recalculation/📐️matrix.json").read_text())
case = fixture["scalar"]["cases"][0]
cells, expected = case["sheets"][0]["cells"], case["expected"]
assert np.isclose(np.linalg.det([[1, 2], [3, 4]]), expected["S!A1"])
assert np.isclose(np.linalg.det([[0, 1], [2, 3]]), expected["S!A2"])
assert np.isclose(np.linalg.det([[1, 2], [2, 4]]), expected["S!A3"])
arrays = fixture["arrays"]
assert np.allclose(np.eye(3), arrays[0]["result"])
assert np.allclose(np.linalg.inv([[1, 2], [3, 4]]), arrays[1]["result"])
assert np.allclose(np.matmul([[1, 2, 3], [4, 5, 6]], [[7, 8], [9, 10], [11, 12]]), arrays[2]["result"])
try:
    np.linalg.inv([[1, 2], [2, 4]])
except np.linalg.LinAlgError:
    pass
else:
    raise AssertionError("singular inverse must fail")
print("Verified 7 NumPy matrix results", flush=True)
cases = []
for address, formula in cells.items():
    result = expected["S!" + address]
    cases.append({"formula": formula[1:], "result": result["error"] if isinstance(result, dict) else result})
for item in arrays[:3] + arrays[4:]:
    result = [[value["error"] if isinstance(value, dict) else value for value in row] for row in item["result"]]
    cases.append({"formula": item["formula"], "result": result})
output = Path(__file__).parent / "🗑️generated/matrix-oracle"
output.mkdir(parents=True, exist_ok=True)
source = output / "cases.json"
source.write_text(json.dumps(cases))
run([sys.executable, str(Path(__file__).parent / "libreoffice-oracle.py"), str(source), str(output)], check=True)
