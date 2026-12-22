"""Check shape transforms against Python and LibreOffice."""
import json
from pathlib import Path
from subprocess import run
import sys

root = Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
arrays = json.loads((base / "🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧩️array-transform.json").read_text())["arrays"]
assert sorted([["b",1],["a",2],["c",3]],key=lambda row: {"a":1,"b":2,"c":3}[row[0]]) == arrays[0]["result"]
assert [row.split(",") for row in "a,b;c,d".split(";")] == arrays[6]["result"]
assert [[part for part in "a,,b".split(",") if part]] == arrays[7]["result"]
grid = [[1,2,None],[3,4,None],[5,6,None],[None,None,None]]
while grid and all(value is None for value in grid[-1]): grid.pop()
while grid and all(row[-1] is None for row in grid):
    for row in grid: row.pop()
assert grid == arrays[4]["result"]
print("Verified 4 Python sort/split/trim results",flush=True)
cases = [{"formula": item["formula"], "result": [[v["error"] if isinstance(v,dict) else v for v in row] for row in item["result"]]} for index, item in enumerate(arrays) if index not in (4,5,12,13,14,15)]
output = Path(__file__).parent / "🗑️generated/transform-oracle"
output.mkdir(parents=True,exist_ok=True)
source = output / "cases.json"
source.write_text(json.dumps(cases))
run([sys.executable,str(Path(__file__).parent / "libreoffice-oracle.py"),str(source),str(output)],check=True)
