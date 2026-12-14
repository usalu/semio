"""Compare authored bulged slab rings with captured IFC QTO via Shapely."""
import hashlib
import json
import math
import sys
from pathlib import Path
from shapely.geometry import LinearRing, Polygon
import ifcopenshell

ticket = Path(__file__).resolve().parent
workspace = Path.cwd()
default_snapshot = workspace / "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json"
source = Path(sys.argv[1]) if len(sys.argv) > 1 else default_snapshot
raw = source.read_bytes()
assert hashlib.sha256(raw).hexdigest() == "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b", "snapshot differs from historical pinned House"
slabs = json.loads(raw)["slabs"]
vectors = json.loads((ticket / "house-horizontal-quantity-vectors.json").read_text())["groups"][:4]
captures = [Path(p) for p in sys.argv[2:]] or [
    ticket / "🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",
    ticket / "🗑️generated/house-content-preview/ifc-flight-without-body.ifc",
]
SAGITTA = 1e-9
TOLERANCE = 2e-8

def densify(ring):
    result = []
    for a, b in zip(ring, ring[1:] + ring[:1]):
        p = a["point"]
        q = b["point"]
        x, y = p["x"], p["y"]
        dx, dy = q["x"] - x, q["y"] - y
        bulge = a.get("bulge", 0.0)
        result.append((x, y))
        if not bulge:
            continue
        chord = math.hypot(dx, dy)
        assert chord > 0
        radius = chord * (1 + bulge * bulge) / (4 * abs(bulge))
        factor = (1 - bulge * bulge) / (4 * bulge)
        cx = (x + q["x"]) / 2 - dy * factor
        cy = (y + q["y"]) / 2 + dx * factor
        start = math.atan2(y - cy, x - cx)
        sweep = 4 * math.atan(bulge)
        max_angle = 2 * math.acos(max(-1.0, 1 - SAGITTA / radius))
        count = max(1, math.ceil(abs(sweep) / max_angle))
        for i in range(1, count):
            angle = start + sweep * i / count
            result.append((cx + radius * math.cos(angle), cy + radius * math.sin(angle)))
    result.append(result[0])
    return result

def signed_area(points):
    return sum(a[0]*b[1] - b[0]*a[1] for a,b in zip(points, points[1:])) / 2

def near(a, b):
    return math.isclose(a, b, rel_tol=0.0, abs_tol=TOLERANCE)

measures = {}
for group in vectors:
    slab = slabs[group["key"]]
    outer = densify(slab["boundary"])
    holes = [densify(ring) for ring in slab["holes"]]
    polygon = Polygon(outer, holes)
    assert polygon.is_valid
    outer_ring = LinearRing(outer)
    gross = Polygon(outer).area
    net = polygon.area
    perimeter = outer_ring.length + sum(LinearRing(h).length for h in holes)
    width, expected_perimeter, expected_gross, expected_net, gross_vol, net_vol = group["values"]
    assert near(gross, expected_gross), (group["key"], gross, expected_gross)
    assert near(net, expected_net), (group["key"], net, expected_net)
    assert near(perimeter, expected_perimeter), (group["key"], perimeter, expected_perimeter)
    assert near(gross * width, gross_vol) and near(net * width, net_vol)
    measures[group["key"]] = (gross, net, perimeter, signed_area(outer), [signed_area(h) for h in holes])
    print(group["key"], "gross/net/perimeter/signed_outer/signed_holes", measures[group["key"]])
for path in captures:
    f = ifcopenshell.open(str(path))
    for group in vectors:
        rel = f.by_id(group["relation_id"])
        assert rel.RelatedObjects[0].Tag == group["key"]
        assert [q.id() for q in rel.RelatingPropertyDefinition.Quantities] == group["quantity_ids"]
        assert all(near(q[3], value) for q, value in zip(rel.RelatingPropertyDefinition.Quantities, group["values"]))
    print(path.name, "matched four authored GEOS measurements")
