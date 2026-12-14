import json
from pathlib import Path

rows = json.loads(Path(__file__).with_name("ifc-sweep-rectangle-extents.vectors.json").read_text())["cases"]
for row in rows:
    w, d = row["width"], row["depth"]
    corners = [(-w / 2, -d / 2), (w / 2, -d / 2), (w / 2, d / 2), (-w / 2, d / 2)]
    low = tuple(min(p[i] for p in corners) for i in range(2))
    actual = [max(p[i] - low[i] for p in corners) for i in range(2)]
    assert actual == row["extents"], (row, actual)
print(f"{len(rows)} rectangle vectors agree")
