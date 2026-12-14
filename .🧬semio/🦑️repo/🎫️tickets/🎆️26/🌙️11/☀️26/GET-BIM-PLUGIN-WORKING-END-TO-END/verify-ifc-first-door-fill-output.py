"""🚪️ Verify the matched opening, two-solid door shape and fill link."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]

def representation_matches(shape, frame, leaf):
    return shape.is_a("IfcShapeRepresentation") and (
        shape.ContextOfItems.id(), shape.RepresentationIdentifier,
        shape.RepresentationType, tuple(item.id() for item in shape.Items)
    ) == (5, "Body", "SweptSolid", (frame.id(), leaf.id()))

for capture in captures:
    path = ticket / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    frame, leaf = (model.by_id(identifier) for identifier in (952, 958))
    shape = model.by_id(959)
    assert representation_matches(shape, frame, leaf)
    definition = model.by_id(960)
    assert definition.is_a("IfcProductDefinitionShape") and definition.Representations == (shape,)
    door = model.by_id(961)
    assert door.is_a("IfcDoor") and door.Tag == "o-b-door"
    assert door.ObjectPlacement.id() == 938 and door.Representation == definition
    assert (door.OverallHeight, door.OverallWidth, door.OperationType) == (2.0, 0.9, "SINGLE_SWING_LEFT")
    relation = model.by_id(962)
    assert relation.is_a("IfcRelFillsElement")
    assert relation.RelatingOpeningElement.id() == 934 and relation.RelatedBuildingElement == door
    assert relation in door.FillsVoids
    shape.Items = (leaf, frame)
    assert not representation_matches(shape, frame, leaf)
    shape.Items = (frame, leaf)
    assert representation_matches(shape, frame, leaf)
    print(capture["path"], "matches the door fill and rejects swapped frame and leaf")
