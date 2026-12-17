import json
import sys
from pathlib import Path

from manifold3d import Manifold


fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
size = fixture["stockSize"]
stock = Manifold.cube((size, size, size), center=True)
tool = Manifold.cylinder(fixture["depth"], fixture["diameter"] / 2, quality=512, center=True)
removed = stock.volume() - (stock - tool.translate(fixture["position"])).volume()
assert abs(removed - fixture["removedVolume"]) < 1e-5, removed
print(removed)
