"""Compare rectangular reshape fixtures with LibreOffice and NumPy."""
import json
from pathlib import Path
from subprocess import run
import sys
import numpy as np

root = Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
arrays = json.loads((base / "🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧭️array-reshape.json").read_text())["arrays"]
assert np.array_equal(np.array([[1,2,3],[4,5,6]])[:,[2,0]], arrays[0]["result"])
assert np.array_equal(np.array([[1,2],[3,4],[5,6]])[[-1,0],:], arrays[1]["result"])
assert np.array_equal(np.array([[1,2],[3,4]]).reshape(-1,1), arrays[3]["result"])
assert np.array_equal(np.array([[1,2],[3,4]]).reshape(-1,1,order="F"), arrays[4]["result"])
assert np.array_equal(np.array([[1,2],[3,4]]).reshape(1,-1,order="F"), arrays[5]["result"])
assert np.array_equal(np.array([1,2,3,4,5,0]).reshape(2,3,order="F"), arrays[8]["result"])
assert np.array_equal(np.pad([[1,2],[3,4]], ((0,1),(0,1))), arrays[9]["result"])
print("Verified 7 NumPy reshape results",flush=True)
cases = [{"formula": item["formula"], "result": [[v["error"] if isinstance(v,dict) else v for v in row] for row in item["result"]]} for index, item in enumerate(arrays) if index not in (6, 12)]
output = Path(__file__).parent / "🗑️generated/reshape-oracle"
output.mkdir(parents=True,exist_ok=True)
source = output / "cases.json"
source.write_text(json.dumps(cases))
run([sys.executable,str(Path(__file__).parent / "libreoffice-oracle.py"),str(source),str(output)],check=True)
