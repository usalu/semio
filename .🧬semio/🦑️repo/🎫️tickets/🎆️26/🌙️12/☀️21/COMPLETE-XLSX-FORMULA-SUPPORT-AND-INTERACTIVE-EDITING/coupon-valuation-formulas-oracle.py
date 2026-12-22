"""Check valuation fixture with the independent formulas package."""
import json, math
from pathlib import Path
import formulas
root=Path(__file__).resolve().parents[7]
base=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
cases=json.loads((base/"🧪️tests/🧫️fixtures/🧮️formula-recalculation/💵️coupon-valuation.json").read_text())["cases"]
coupon=100*0.06/2
single=(100+coupon)/(1+(0.08/2)*(1-62/184))-coupon*62/184
for case in cases: assert math.isclose(single,case["expected"]["S!A7"],rel_tol=1e-12)
count=0
for case in cases:
    for key,expected in case["expected"].items():
        sheet,address=key.rsplit("!",1)
        if isinstance(expected,dict) or address=="A7" or (case["id"]=="coupon-valuation-1900" and address=="A16") or (case["id"]=="coupon-valuation-1904" and address=="A10"): continue
        expr=case["sheets"][0]["cells"][address]
        actual=float(formulas.Parser().ast(expr)[1].compile()())
        assert math.isclose(actual,expected,rel_tol=1e-10,abs_tol=1e-10),(case["id"],address,actual,expected)
        count+=1
print(f"Verified {count} formulas package valuation cases")
