"""📐️ Judges both dumps against shapely's union of the projected triangles."""
import json, sys
from shapely.geometry import Polygon
from shapely.ops import unary_union
from shapely import make_valid

def region(rings):
    out = Polygon()
    for ring in rings:
        if len(ring) >= 3:
            out = out.symmetric_difference(make_valid(Polygon(ring)))
    return out

truth, before, after = (json.load(open(p)) for p in sys.argv[1:4])
for key, triangles in truth.items():
    exact = unary_union([p for p in (Polygon(t) for t in triangles) if p.area > 1e-12])
    for name, dump in (("before", before), ("after", after)):
        got = region(dump[key])
        print(f"{name:6} {key}: {got.symmetric_difference(exact).area / exact.area:.2e} of {exact.area:.6f}")
