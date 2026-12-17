import json
import sys
from pathlib import Path

from manifold3d import Manifold


fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
size = fixture["stockSize"]
stock = Manifold.cube((size, size, size), center=True)
for row in fixture["tools"]:
    lengths = row["lengths"]
    if row["recipe"]["recipe"] == "discCut":
        tool = Manifold.cylinder(lengths["kerf"], lengths["diameter"] / 2, quality=512, center=True).rotate([0, 90, 0])
    else:
        tool = Manifold.cube((lengths["kerf"], lengths["length"], lengths["depth"]), center=True)
    bounds = tool.bounding_box()
    extent = [bounds[axis + 3] - bounds[axis] for axis in range(3)]
    assert all(abs(actual - expected) < 1e-10 for actual, expected in zip(extent, row["extent"])), row["machine"]
    removed = stock.volume() - (stock - tool.translate(fixture["inside"])).volume()
    assert abs(removed - row["removedVolume"]) < 1e-6, row["machine"]
    assert abs((stock - tool.translate(fixture["pastKerfAxis"])).volume() - stock.volume()) < 1e-10, row["machine"]
    print(row["machine"], extent, removed)
