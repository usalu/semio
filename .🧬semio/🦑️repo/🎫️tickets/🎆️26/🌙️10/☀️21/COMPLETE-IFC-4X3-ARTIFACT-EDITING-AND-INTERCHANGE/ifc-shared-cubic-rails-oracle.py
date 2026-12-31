"""🧮 Independently compare exact source boundary controls and a rational curve point."""
import hashlib
import json
import re
from fractions import Fraction
from pathlib import Path

ticket = Path(__file__).parent
case = json.loads((ticket / "ifc-shared-cubic-rails-cases.json").read_text())
source = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc").read_bytes()
assert hashlib.sha256(source).hexdigest() == case["source"]
text = source.decode()
def point(identifier):
    match = re.search(r"(?m)^#" + str(identifier) + r"= IFCCARTESIANPOINT\(\(([^()]*)\)\);", text)
    assert match
    values = tuple(Fraction(value) for value in match.group(1).split(","))
    assert len(values) == 3
    return values

out = []
for rail in case["rails"]:
    a, b = ([point(identifier) for identifier in side] for side in rail["controls"])
    assert a == b
    assert point(rail["curvePoints"][0]) == a[0]
    assert point(rail["curvePoints"][1]) == a[3]
    t = Fraction(1, 3)
    weights = ((1-t)**3, 3*(1-t)**2*t, 3*(1-t)*t*t, t**3)
    delta = [sum(weights[i]*a[i][k] for i in range(4)) - ((1-t)*a[0][k]+t*a[3][k]) for k in range(3)]
    assert any(delta)
    bound = [Fraction(value, 4*10**16) for value in rail["boundNumerators"]]
    precision = Fraction(case["precision"])
    assert sum(bound) < precision
    for i in range(101):
        u = Fraction(i, 100)
        w = ((1-u)**3, 3*(1-u)**2*u, 3*(1-u)*u*u, u**3)
        difference = [sum(w[j]*a[j][k] for j in range(4)) - ((1-u)*a[0][k]+u*a[3][k]) for k in range(3)]
        assert all(abs(difference[k]) <= bound[k] for k in range(3))
    out.append({"edge": rail["edge"], "delta": [str(value) for value in delta], "l1Bound": str(sum(bound)), "precision": str(precision)})
print(json.dumps(out))
