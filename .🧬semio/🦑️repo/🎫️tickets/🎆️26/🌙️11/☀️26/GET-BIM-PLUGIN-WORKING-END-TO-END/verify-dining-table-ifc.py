"""🪑️ Verify the Dining Table placement, authored type and occurrence overrides."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
source_document = json.loads((ticket / "remaining-ceiling-vectors.json").read_text())
source = json.loads(Path(source_document["source"]).read_text())
key = "cmp-table-dining"
component = source["components"][key]
overrides = {row["name"]: row["value"] for row in source["component_overrides"].values() if row["component"] == key}

def check(model):
    table = model.by_id(2290)
    family = model.by_id(2282)
    type_link = model.by_id(4166)
    assert table.is_a("IfcFurniture") and table.Tag == key and table.Name == component["name"]
    assert family.is_a("IfcFurnitureType") and family.Tag == component["family"]
    assert type_link.is_a("IfcRelDefinesByType") and type_link.RelatingType == family
    assert tuple(type_link.RelatedObjects) == (table,)
    placement = table.ObjectPlacement
    axes = placement.RelativePlacement
    expected = (component["position"]["x"], component["position"]["y"], component["elevation"])
    assert placement.PlacementRelTo.id() == 488 and tuple(axes.Location.Coordinates) == expected
    assert axes.Axis.id() == 522 and axes.RefDirection.id() == 973
    override_link = model.by_id(2294)
    override_set = override_link.RelatingPropertyDefinition
    assert override_link.is_a("IfcRelDefinesByProperties") and tuple(override_link.RelatedObjects) == (table,)
    assert override_set.Name == "Semio_ComponentOverrides"
    assert [row.Name for row in override_set.HasProperties] == sorted(overrides)
    assert {row.Name: row.NominalValue.wrappedValue for row in override_set.HasProperties} == overrides

for capture in captures:
    witness = ticket / capture["path"]
    assert hashlib.sha256(witness.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(witness))
    check(model)
    width = model.by_id(2292)
    old = width.NominalValue
    width.NominalValue = model.create_entity("IfcLabel", "0.9 m")
    try:
        check(model)
    except AssertionError:
        pass
    else:
        raise AssertionError("incorrect table width was accepted")
    width.NominalValue = old
    print(capture["path"], "Dining Table placement, authored type, two overrides and wrong-width refusal verified")
