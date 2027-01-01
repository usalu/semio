"""🔬 Independent source-decimal v-domain exclusion checks."""
import hashlib
import pathlib
import re
from fractions import Fraction

path = pathlib.Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc")
data = path.read_bytes()
assert hashlib.sha256(data).hexdigest() == "c3c5b0e6f4d659cef6efe7725ff6023d22126e3c471601804b7462f166624161"
text = data.decode()
for face, surface, curve, expected in [(131,122,48,Fraction(5,2)),(147,138,52,Fraction(1,2)),(163,154,56,Fraction(1,2)),(179,170,60,Fraction(3,2))]:
    line = re.search(rf"(?m)^#{surface}=([^\r\n]+)", text).group(1)
    knot = re.search(r",\(([-+0-9.]+),([-+0-9.]+)\),\.UNSPECIFIED\.\);$", line)
    lower = Fraction(knot.group(1))
    row = re.search(rf"(?m)^#{curve}= IFCPOLYLINE\(\((#[0-9]+),(#[0-9]+)\)\);", text)
    ys=[]
    for ref in row.groups():
        point = re.search(rf"(?m)^{ref}= IFCCARTESIANPOINT\(\(([^,]+),([^,]+)\)\);", text)
        ys.append(Fraction(point.group(2)))
    assert lower-max(ys) == expected
    print(face, surface, curve, "gap", expected)
