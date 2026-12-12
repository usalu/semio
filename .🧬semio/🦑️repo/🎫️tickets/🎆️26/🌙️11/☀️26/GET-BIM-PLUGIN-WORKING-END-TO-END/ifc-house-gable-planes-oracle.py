import hashlib, json, math
from pathlib import Path
from shapely.geometry import Polygon, box
from shapely.ops import unary_union
asset=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json")
raw=asset.read_bytes()
assert hashlib.sha256(raw).hexdigest()=="739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b"
r=json.loads(raw)["roofs"]["rf-main"]
p=[(v["point"]["x"],v["point"]["y"]) for v in r["footprint"]]
assert p==[(0,0),(10,0),(10,8),(0,8)] and all(v["bulge"]==0 for v in r["footprint"])
assert r["shape"]=={"Gable":{"pitch":0.6109,"ridge_direction":0}} and r["overhang"]==0.5
m=r["overhang"]
grown=Polygon(p).buffer(m,join_style="mitre")
low=Polygon([(-m,-m),(10+m,-m),(10+m,4),(-m,4)])
high=Polygon([(-m,4),(10+m,4),(10+m,8+m),(-m,8+m)])
assert grown.equals(box(-.5,-.5,10.5,8.5))
assert unary_union([low,high]).equals(grown) and low.intersection(high).area==0
s=math.tan(.6109)
assert math.isclose(s*4+.5*s,4.5*s) and math.isclose(-s*4+8.5*s,4.5*s)
assert math.isclose(s*(-.5)+.5*s,0,abs_tol=1e-14) and math.isclose(-s*8.5+8.5*s,0,abs_tol=1e-14)
print("GEOS verifies two non-overlapping frames and expanded coverage; relative ridge",4.5*s)
