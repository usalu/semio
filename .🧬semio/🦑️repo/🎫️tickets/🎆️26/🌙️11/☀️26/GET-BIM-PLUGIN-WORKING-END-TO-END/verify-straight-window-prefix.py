"""🪟️ Verify the five straight basement-window graphs in pinned IFC captures."""
import hashlib
import json
from pathlib import Path

import ifcopenshell

root = Path(__file__).parent
fixture = json.loads((root / "ifc-straight-window-prefix-vectors.json").read_text())
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]

def check(model):
    shared = fixture["shared"]
    for row in fixture["windows"]:
        product, fill, opening = (model.by_id(row[key]) for key in ("product", "fill", "opening"))
        assert product.is_a("IfcWindow") and product.Tag == row["tag"]
        assert fill.is_a("IfcRelFillsElement") and opening.is_a("IfcOpeningElement")
        assert fill.RelatingOpeningElement.id() == row["opening"]
        assert fill.RelatedBuildingElement.id() == row["product"]
        assert product.ObjectPlacement.id() == row["placement"]
        assert product.ObjectPlacement.RelativePlacement.id() == shared["windowAxis"]
        assert product.Representation.id() == row["definition"]
        body, = product.Representation.Representations
        assert body.RepresentationIdentifier == "Body" and body.RepresentationType == "SweptSolid"
        frame, glazing = body.Items
        assert (frame.id(), glazing.id()) == (row["frame"], row["glazing"])
        assert frame.Position.id() == shared["frameDatum"]
        assert glazing.Position.id() == shared["datum"]
        assert glazing.ExtrudedDirection.id() == shared["up"]
        assert glazing.SweptArea.Position.id() == shared["rectangleAxis"]
        assert glazing.Depth == shared["glazingDepth"]

for capture in captures:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    check(model)
    first, last = fixture["windows"][0], fixture["windows"][-1]
    fill = model.by_id(last["fill"])
    original = fill.RelatingOpeningElement
    fill.RelatingOpeningElement = model.by_id(first["opening"])
    try:
        try:
            check(model)
        except AssertionError:
            pass
        else:
            raise AssertionError("accepted stale opening predecessor")
    finally:
        fill.RelatingOpeningElement = original
    check(model)
    print(capture["path"], "five basement windows and wrong-predecessor negative passed")
