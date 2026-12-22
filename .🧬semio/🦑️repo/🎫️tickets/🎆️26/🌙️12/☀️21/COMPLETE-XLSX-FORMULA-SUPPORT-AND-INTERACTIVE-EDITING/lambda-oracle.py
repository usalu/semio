"""Validate the numeric lambda fixture with independent SymPy lambdas."""
import json
from pathlib import Path
from sympy import Lambda, Eq, symbols

root = Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
case = json.loads((base / "🧪️tests/🧫️fixtures/🧮️formula-recalculation/λ️lambda.json").read_text())["cases"][0]
expected = case["expected"]
x, y, n = symbols("x y n")
values = {
 "A1": Lambda(x,x+1)(2),
 "A2": Lambda((x,y),x*y)(3,4),
 "A3": Lambda((),42)(),
 "A4": Lambda(x,x+n).subs(n,10)(5),
 "A5": Lambda(x,Lambda(y,x+y)(3))(4),
 "A6": Lambda(x,x*2)(5),
 "A7": Lambda(x,x+n).subs(n,3)(2),
 "A13": Lambda(x,Lambda(y,x+y))(2)(3),
}
missing = 1000000007
is_omitted = Lambda(x, Eq(x, missing))
values["A14"] = is_omitted(missing)
values["A15"] = is_omitted(0)
values["A16"] = 3 if is_omitted(missing) else 3 + missing
values["A17"] = 3 if is_omitted(4) else 3 + 4
values["A18"] = Lambda((x,y),x*y)(2,3)
for address, actual in values.items():
    assert actual == expected["S!"+address], (address,actual,expected["S!"+address])
print(f"Verified {len(values)} SymPy lambda values")
