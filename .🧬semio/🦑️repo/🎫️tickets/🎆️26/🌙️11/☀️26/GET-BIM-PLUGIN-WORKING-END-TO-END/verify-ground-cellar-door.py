"""🚪 Verify the authored Cellar Stair Door, reuse and fill against IFC captures."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
vector = json.loads((ticket / "remaining-ceiling-vectors.json").read_text())
source = json.loads(Path(vector["source"]).read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
key = "o-g-cellar-door"
authored = source["openings"][key]
kind = source["door_types"][authored["kind"]["Door"]["door_type"]]


def check(model):
    opening, void = model.by_id(1154), model.by_id(1155)
    frame, leaf = model.by_id(1164), model.by_id(1168)
    door, fill = model.by_id(1171), model.by_id(1172)
    assert opening.Tag == key and void.RelatedOpeningElement == opening
    assert void.RelatingBuildingElement.Tag == authored["host"]
    assert door.is_a("IfcDoor") and door.Tag == key and door.Name == authored["name"]
    assert door.OverallWidth == kind["width"] and door.OverallHeight == kind["height"]
    operation = f"SINGLE_SWING_{kind['swing'].upper()}" if kind["leaves"] == "Single" else "DOUBLE_DOOR_SINGLE_SWING"
    assert door.OperationType == operation
    assert door.ObjectPlacement.PlacementRelTo == opening.ObjectPlacement
    assert door.ObjectPlacement.RelativePlacement == model.by_id(937)
    assert frame.Position == model.by_id(951) and frame.Depth == kind["frame_depth"]
    assert leaf.Position == model.by_id(957) and leaf.Depth == 0.04
    dims = leaf.SweptArea
    assert abs(dims.XDim - (kind["width"] - 2 * kind["frame_width"])) < 1e-12
    assert abs(dims.YDim - (kind["height"] - 2 * kind["frame_width"])) < 1e-12
    rep, = door.Representation.Representations
    assert rep.id() == 1169 and tuple(rep.Items) == (frame, leaf)
    assert fill.RelatingOpeningElement == opening and fill.RelatedBuildingElement == door


def reject(model, entity, field, wrong):
    prior = getattr(entity, field)
    setattr(entity, field, wrong)
    try:
        check(model)
    except AssertionError:
        pass
    else:
        raise AssertionError(f"mutation for {entity.id()}.{field} was accepted")
    finally:
        setattr(entity, field, prior)


for capture in captures:
    file = ticket / capture["path"]
    assert hashlib.sha256(file.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(file))
    check(model)
    reject(model, model.by_id(1171), "OperationType", "SINGLE_SWING_RIGHT")
    reject(model, model.by_id(1172), "RelatingOpeningElement", model.by_id(934))
    reject(model, model.by_id(1169), "Items", tuple(reversed(model.by_id(1169).Items)))
    check(model)
    print(capture["path"], "Cellar Stair Door and three mutations passed")
