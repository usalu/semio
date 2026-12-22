"""Check maturity-security and accrual fixtures with formulas."""
import json,math
from pathlib import Path
import formulas
root=Path(__file__).resolve().parents[7]
base=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-recalculation"
count=0
for filename in ("🧾️maturity-security.json","🪙️accrintm.json"):
    cases=json.loads((base/filename).read_text())["cases"]
    for case in cases:
        for key,expected in case["expected"].items():
            _,address=key.rsplit("!",1)
            if isinstance(expected,dict):continue
            if filename.startswith("🪙") and address in ("A6","A7","A13"):continue
            expr=case["sheets"][0]["cells"][address]
            actual=float(formulas.Parser().ast(expr)[1].compile()())
            assert math.isclose(actual,expected,rel_tol=1e-10,abs_tol=1e-10),(case["id"],address,actual,expected)
            count+=1
print(f"Verified {count} formulas maturity/accrual cases")
