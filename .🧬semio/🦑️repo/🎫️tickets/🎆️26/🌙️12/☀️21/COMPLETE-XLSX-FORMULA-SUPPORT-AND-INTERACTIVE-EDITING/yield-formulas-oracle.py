"""Check YIELD numeric fixtures with independent formulas package."""
import json, math
from pathlib import Path
import formulas
root=Path(__file__).resolve().parents[7]
base=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
cases=json.loads((base/"🧪️tests/🧫️fixtures/🧮️formula-recalculation/💹️yield.json").read_text())["cases"]
count=0
for case in cases:
    for key,expected in case["expected"].items():
        _,address=key.rsplit("!",1)
        if isinstance(expected,dict) or address=="A7": continue
        expr=case["sheets"][0]["cells"][address]
        actual=float(formulas.Parser().ast(expr)[1].compile()())
        assert math.isclose(actual,expected,rel_tol=1e-9,abs_tol=1e-9),(case["id"],address,actual,expected)
        count+=1
print(f"Verified {count} formulas package YIELD cases")
