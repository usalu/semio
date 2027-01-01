"""🧮 Independently inspect exact rational derivative controls in both neutral sources."""
import hashlib
import json
import re
from fractions import Fraction
from pathlib import Path

ticket = Path(__file__).parent
case = json.loads((ticket / "ifc-authored-rectangle-cases.json").read_text())
output = []
for item in case["fixtures"]:
    raw = (ticket / item["file"]).read_bytes()
    text = raw.decode()
    match = re.search(r"(?m)^#" + str(item["surface"]) + r"=IFCBSPLINESURFACEWITHKNOTS\((.*)\);$", text)
    assert match
    rows = re.findall(r"\(#([0-9]+),#([0-9]+)\)", match.group(1))
    assert len(rows) == 4
    def point(key):
        found = re.search(r"(?m)^#" + key + r"=IFCCARTESIANPOINT\(\(([^()]*)\)\);$", text)
        assert found
        return tuple(Fraction(value) for value in found.group(1).split(","))
    points = [[point(key) for key in row] for row in rows]
    k, l = case["axis"], case["transverse"]
    assert all(row[0][k] == row[1][k] for row in points)
    slopes = [3*(points[i+1][j][k]-points[i][j][k]) for i in range(3) for j in range(2)]
    widths = [row[1][l]-row[0][l] for row in points]
    assert min(slopes) > 0 and min(widths) > 0
    assert min(slopes) * int(case["denominator"]) == int(item["derivativeMin"])
    assert min(widths) * int(case["denominator"]) == int(item["separationMin"])
    for i in range(9):
        u = Fraction(i, 8)
        bern2 = [(1-u)**2, 2*u*(1-u), u**2]
        bern3 = [(1-u)**3, 3*u*(1-u)**2, 3*u*u*(1-u), u**3]
        du = sum(bern2[j]*slopes[2*j] for j in range(3))
        dv = sum(bern3[j]*widths[j] for j in range(4))
        assert du >= min(slopes) and dv >= min(widths) and du*dv > 0
    output.append({"face":item["face"], "sha256":hashlib.sha256(raw).hexdigest(),
                   "minDerivative":str(min(slopes)), "minSeparation":str(min(widths))})
print(json.dumps(output))
