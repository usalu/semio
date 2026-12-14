"""🪟️ Verify the next House opening's source geometry and host relationships."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]

def assert_opening(model):
    point = model.by_id(963)
    assert point.is_a("IfcCartesianPoint") and point.Coordinates == (7.0, 8.0, 1.75)
    axis = model.by_id(964)
    assert axis.Location == point and axis.Axis.id() == 522 and axis.RefDirection.id() == 936
    placement = model.by_id(965)
    assert placement.RelativePlacement == axis and placement.PlacementRelTo.id() == 641
    rectangle = model.by_id(966)
    assert rectangle.Position.id() == 929 and rectangle.XDim == 0.8 and rectangle.YDim == 0.37
    extrusion = model.by_id(967)
    assert extrusion.SweptArea == rectangle and extrusion.Position.id() == 2
    assert extrusion.ExtrudedDirection == axis.Axis and extrusion.Depth == 0.5
    representation = model.by_id(968)
    assert representation.ContextOfItems.id() == 5 and representation.Items == (extrusion,)
    definition = model.by_id(969)
    assert definition.Representations == (representation,)
    opening = model.by_id(970)
    assert opening.Tag == "o-b-light-n1" and opening.ObjectPlacement == placement
    assert opening.Representation == definition
    relation = model.by_id(971)
    assert relation.RelatedOpeningElement == opening
    assert relation.RelatingBuildingElement.id() == 647
    assert relation.RelatingBuildingElement.Tag == "w-b-north"

for capture in captures:
    path = ticket / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    assert_opening(model)
    for row, field, alternate in [
        (966, "Position", model.by_id(954)),
        (971, "RelatingBuildingElement", model.by_id(675)),
    ]:
        instance = model.by_id(row)
        before = getattr(instance, field)
        setattr(instance, field, alternate)
        try:
            assert_opening(model)
        except AssertionError:
            pass
        else:
            raise AssertionError(f"unexpected {field} accepted")
        setattr(instance, field, before)
    assert_opening(model)
    print(capture["path"], "matches the Basement North opening and rejects alternate profile and host")
