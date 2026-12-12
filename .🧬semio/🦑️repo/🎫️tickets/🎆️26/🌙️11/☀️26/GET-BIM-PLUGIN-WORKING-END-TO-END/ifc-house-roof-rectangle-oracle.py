import hashlib
import json
from pathlib import Path
from shapely.geometry import Polygon, box

asset = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json")
raw = asset.read_bytes()
assert hashlib.sha256(raw).hexdigest() == "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b"
roof = json.loads(raw)["roofs"]["rf-main"]
vertices = roof["footprint"]
assert len(vertices) == 4 and all(v["bulge"] == 0 for v in vertices)
points = [(v["point"]["x"], v["point"]["y"]) for v in vertices]
assert points == [(0, 0), (10, 0), (10, 8), (0, 8)]
polygon = Polygon(points)
assert polygon.is_valid and polygon.equals(box(0, 0, 10, 8)) and polygon.area == 80
assert roof["shape"] == {"Gable": {"pitch": 0.6109, "ridge_direction": 0}}
assert roof["overhang"] == 0.5 and roof["base_offset"] == 0.9
print("pinned House gable authored rectangle and scalar parameters verified by GEOS")
