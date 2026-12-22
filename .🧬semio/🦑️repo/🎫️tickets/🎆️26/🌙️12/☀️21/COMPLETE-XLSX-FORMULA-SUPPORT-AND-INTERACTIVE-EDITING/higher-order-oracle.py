"""Verify numeric higher-order worksheet fixture with NumPy and SymPy."""
import json
from pathlib import Path
from functools import reduce
from itertools import accumulate
import numpy as np
from sympy import Lambda, symbols

root = Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
f = json.loads((base / "🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧑‍🔬️higher-order.json").read_text())
a = f["arrays"]; x,y=symbols("x y"); plus=Lambda((x,y),x+y)
source = np.array([[1,2],[3,4]])
assert np.array_equal(source*2,a[0]["result"])
assert np.array_equal(source+source*10,a[1]["result"])
assert np.array_equal(source.sum(axis=1,keepdims=True),a[2]["result"])
assert np.array_equal(source.sum(axis=0,keepdims=True),a[3]["result"])
assert np.array_equal(np.array(list(accumulate(source.flat,plus))).reshape(2,2),a[4]["result"])
assert [list(accumulate([1,2,3],plus))] == a[5]["result"]
e=f["scalar"]["cases"][0]["expected"]
assert reduce(plus,source.flat,0)==e["S!A1"]
assert reduce(lambda a,b:a+1,[20,30],10)==e["S!A2"]
assert reduce(lambda a,b:a*b,[2,3,4],1)==e["S!A3"]
assert np.array_equal(np.multiply.outer([1,2,3],[1,2,3]),a[7]["result"])
assert np.array_equal(np.add.outer([1,2],[1,2,3]),a[8]["result"])
print("Verified 11 NumPy/SymPy higher-order cases")
