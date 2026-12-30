"""⚖️ shapely compares the regions of two dumps shape by shape: symmetric difference and area within a millionth of the area."""
import json, sys
from shapely.geometry import Polygon
from shapely import make_valid

def region(rings):
    out = Polygon()
    for ring in rings:
        if len(ring) >= 3:
            out = out.symmetric_difference(make_valid(Polygon(ring)))
    return out

a, b = (json.load(open(p)) for p in sys.argv[1:3])
failed, worst, errors = [], 0.0, [k for k in a if " error " in k]
if a.keys() != b.keys():
    print("keys differ", sorted(a.keys() ^ b.keys())[:10])
for key in a.keys() & b.keys():
    if a[key] == b[key]:
        continue
    x, y = region(a[key]), region(b[key])
    apart = x.symmetric_difference(y).area
    relative = apart / x.area if x.area > 0 else apart
    worst = max(worst, relative)
    if apart > 1e-6 * x.area + 1e-12:
        failed.append((relative, key, x.area, y.area))
identical = sum(a[k] == b.get(k) for k in a)
print(f"{len(a)} shapes, {identical} identical, {len(a) - identical} compared by region, worst relative symmetric difference {worst:.2e}, {len(failed)} beyond 1e-6, {len(errors)} refused alike")
for row in sorted(failed, reverse=True)[:15]:
    print(row)
