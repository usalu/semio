"""Independent arithmetic of `foreign-document.json`: ring reversal, zone origin and per-area conversion with the standard library only."""
import json
from pathlib import Path

law = json.loads((Path(__file__).resolve().parent / "foreign-document.json").read_text())
document, expected = law["document"], law["expected"]
zone = document["Zone"]["South"]
ring = [(v["vertex_x_coordinate"], v["vertex_y_coordinate"]) for v in document["BuildingSurface:Detailed"]["Floor"]["vertices"]]
first = ring[::-1][0]
assert [first[0] + zone["x_origin"], first[1] + zone["y_origin"]] == expected["firstFloorVertexXY"]
area = abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1]))) / 2
assert document["People"]["Staff"]["number_of_people"] / area == expected["peoplePerAreaM2"]
assert document["Lights"]["Ceiling lights"]["lighting_level"] / area == expected["lightingWattsPerM2"]
print("ok")
