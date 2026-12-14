import sys
import json
import math
from pathlib import Path
import ifcopenshell

root = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
model = json.loads((root / "🖼️assets/🏡️house/📸️snapshot.json").read_text())
ifc = ifcopenshell.open(sys.argv[1]) if len(sys.argv)>1 else ifcopenshell.open(str(root / "🧪️tests/🧫️fixtures/🏢️ifc4/🏡️example-house/🏡️example-house.ifc"))
products = {row.Name: row for row in ifc.by_type("IfcAnnotation")}

for key, tag in model["tags"].items():
    elem = tag["element"]
    wall, opening, space = (model[name].get(elem) for name in ("walls", "openings", "spaces"))
    if wall:
        axis = wall["axis"]["Line"]
        x = (axis["start"]["x"] + axis["end"]["x"]) / 2
        y = (axis["start"]["y"] + axis["end"]["y"]) / 2
        label = wall["name"] if tag["category"] == "Name" else model["wall_types"][wall["wall_type"]]["name"]
    elif opening:
        axis = model["walls"][opening["host"]]["axis"]["Line"]
        dx, dy = axis["end"]["x"] - axis["start"]["x"], axis["end"]["y"] - axis["start"]["y"]
        length = math.hypot(dx, dy)
        x, y = axis["start"]["x"] + opening["offset"] * dx / length, axis["start"]["y"] + opening["offset"] * dy / length
        typ = model["door_types"][opening["kind"]["Door"]["door_type"]]
        precision = model["annotation_styles"][tag["style"]]["precision"]
        label = f"{opening.get('width', typ['width']):.{precision}f} × {opening.get('height', typ['height']):.{precision}f}"
    elif space:
        seed = space["boundary"]["Bounded"]["seed"]
        x, y, label = seed["x"], seed["y"], space["number"]
    else:
        raise AssertionError(key)
    x, y = x + tag["offset"]["x"], y + tag["offset"]["y"]
    height = model["annotation_styles"][tag["style"]]["text_height"]
    product = products[key]
    text = product.Representation.Representations[0].Items[0]
    assert product.Description == label and text.Literal == label and text.Path == "LEFT" and text.BoxAlignment == "bottom-middle"
    assert all(math.isclose(a,b,abs_tol=1e-10) for a,b in zip(text.Placement.Location.Coordinates, (x,y)))
    assert math.isclose(text.Extent.SizeInX, len(label)*height*0.55, abs_tol=1e-10) and math.isclose(text.Extent.SizeInY,height,abs_tol=1e-10)

for key, note in model["text_notes"].items():
    product = products[key]
    text = product.Representation.Representations[0].Items[0]
    height = model["annotation_styles"][note["style"]]["text_height"]
    assert product.Description == note["text"] and text.Literal == note["text"]
    assert all(math.isclose(a,b,abs_tol=1e-10) for a,b in zip(text.Placement.Location.Coordinates,(note["position"]["x"], note["position"]["y"])))
    assert all(math.isclose(a,b,abs_tol=1e-10) for a,b in zip(text.Placement.RefDirection.DirectionRatios,(math.cos(note["rotation"]), math.sin(note["rotation"]))))
    assert math.isclose(text.Extent.SizeInX,len(note["text"])*height*0.55,abs_tol=1e-10) and math.isclose(text.Extent.SizeInY,height,abs_tol=1e-10)
print("IfcOpenShell verified",len(model["tags"]),"tags and",len(model["text_notes"]),"notes against authored source")
