from pathlib import Path
import json
import sys
from shapely.geometry import LineString, Polygon

ticket = Path(sys.argv[1])
stage = json.loads((ticket / "🗑️generated/qn/patch-stage.json").read_text())
fixture = next(pin["path"] for pin in stage["inputs"] if "inferences" in pin["path"])
model = json.loads(Path(fixture).read_text())
south, east = [model["walls"][key] for key in ("w-ground-south", "w-ground-east")]
assert (south["location"], east["location"]) == ("Center", "Exterior")
def thickness(wall):
    return sum(layer["thickness"] for layer in model["wall_types"][wall["wall_type"]]["layers"])
def axis(wall):
    return LineString([(point["x"], point["y"]) for point in wall["axis"]["Line"].values()])
def extend(line):
    (x1, y1), (x2, y2) = line.coords
    return LineString([(2*x1-x2, 2*y1-y2), (2*x2-x1, 2*y2-y1)])
right, left = [axis(south).offset_curve(sign * thickness(south)/2) for sign in (-1, 1)]
outer, inner = [extend(axis(east).offset_curve(distance)) for distance in (0, thickness(east))]
outline = [right.coords[0], extend(right).intersection(outer).coords[0], extend(left).intersection(inner).coords[0], left.coords[0]]
assert abs(Polygon(outline).area - 2.3775) < 1e-12
print(f"House south wall endpoint footprint {outline}, area {Polygon(outline).area:.4f}")
