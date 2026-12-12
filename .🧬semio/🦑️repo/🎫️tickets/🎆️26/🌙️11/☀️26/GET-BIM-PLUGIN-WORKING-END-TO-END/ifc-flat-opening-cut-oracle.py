import json
from pathlib import Path
from shapely.geometry import LineString, box

fixture = json.loads(Path(__file__).with_name("ifc-flat-opening-cut-fixture.json").read_text())
host = fixture["host"]
outer = box(0, 0, host["length"], host["height"])
lower, upper = host["trim"]
trim = box(lower, 0, upper, host["height"])
open_edges = [LineString([(x, 0), (x, host["height"])]) for x in (lower, upper)]
open_edges.append(LineString([(lower, host["height"]), (upper, host["height"])]))

def cut_box(value):
    s_min, s_max, z_min, z_max = value
    return box(s_min, z_min, s_max, z_max)

for case in fixture["cases"]:
    cut = cut_box(case["cut"])
    contained = outer.covers(cut) and trim.covers(cut) and not any(cut.intersects(edge) for edge in open_edges)
    overlap = any(cut.intersection(cut_box(sibling)).area > 0 for sibling in case["siblings"])
    assert (contained and not overlap) == case["valid"], case
print("Six flat opening cases matched independent GEOS containment, boundary and overlap checks")
