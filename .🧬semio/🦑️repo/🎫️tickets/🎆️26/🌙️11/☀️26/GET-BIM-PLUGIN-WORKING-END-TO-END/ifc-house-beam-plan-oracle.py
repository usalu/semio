import json, math
from pathlib import Path
v=json.loads(Path(__file__).with_name("ifc-house-beam-plan.vectors.json").read_text())
a,b=v["start"],v["end"]; c=v["column"]; radius=c["diameter"] / 2
assert math.isclose(math.dist(a,b),v["length"],rel_tol=0,abs_tol=1e-12)
assert all(math.dist(p,c["center"]) > radius for p in (a,b))
assert math.dist(a,v["nearColumn"]) < radius
p=v["profile"]; assert 0 < p["web"] < p["width"] and 0 < 2*p["flange"] < p["depth"]
print("House beam geometry and endpoint enclosure agree")
