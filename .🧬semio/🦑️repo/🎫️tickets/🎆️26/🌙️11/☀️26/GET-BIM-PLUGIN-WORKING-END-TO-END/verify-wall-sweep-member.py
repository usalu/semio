"""🪵️ Verify the first authored sweep's IFC members, shape and property links."""
import json
from pathlib import Path
import runpy

root = Path(__file__).parent
frame = runpy.run_path(str(root / "verify-wall-sweep-run-frame.py"))
fixture = json.loads((root / "ifc-wall-sweep-member-vectors.json").read_text())

def check_member(model, run, index):
    member = model.by_id(run["member"])
    solid, shape, definition, placement = (model.by_id(run["base"] + offset) for offset in range(4))
    assert member.is_a("IfcMember") and member.GlobalId == run["guid"]
    assert member.Name == run.get("name", fixture["name"]) and member.Tag == run.get("tag", fixture["tag"])
    assert member.PredefinedType == "USERDEFINED" and member.ObjectType == "WallSweep"
    assert member.ObjectPlacement == placement and member.Representation == definition
    assert placement.PlacementRelTo.id() == fixture["storeyPlacement"]
    assert placement.RelativePlacement.id() == fixture["identityAxis"]
    assert definition.Representations == (shape,) and shape.Items == (solid,)
    assert shape.ContextOfItems.id() == fixture["shapeContext"]
    assert (shape.RepresentationIdentifier, shape.RepresentationType, solid.Depth) == ("Body", "SweptSolid", run["length"])
    link = model.by_id(member.id() + 10)
    prop_set = link.RelatingPropertyDefinition
    assert link.is_a("IfcRelDefinesByProperties") and link.RelatedObjects == (member,)
    assert prop_set.id() == member.id() + 9 and prop_set.Name == "Semio_WallSweep"
    assert prop_set.GlobalId == run["setGuid"] and link.GlobalId == run["relationGuid"]
    assert [prop.id() for prop in prop_set.HasProperties] == list(range(member.id() + 1, member.id() + 9))
    actual = {prop.Name: prop.NominalValue.wrappedValue for prop in prop_set.HasProperties}
    actual["Profile"] = json.loads(actual["Profile"])
    assert actual == {**fixture["properties"], **run.get("properties", {}), "Run": run.get("run", index)}

for capture in frame["fixture"]["captures"]:
    model = frame["ifcopenshell"].open(str(root / capture["path"]))
    for index, run in enumerate(fixture["members"]):
        check_member(model, run, index)
    assert [member.id() for member in model.by_type("IfcMember") if member.ObjectType == "WallSweep"] == [run["member"] for run in fixture["members"]]
    linked = model.by_id(fixture["members"][0]["member"] + 10)
    original = linked.RelatedObjects
    linked.RelatedObjects = (model.by_id(fixture["members"][1]["member"]),)
    try:
        try:
            check_member(model, fixture["members"][0], 0)
        except AssertionError:
            pass
        else:
            raise AssertionError("foreign sweep property target accepted")
    finally:
        linked.RelatedObjects = original
    print(capture["path"], "all seven sweep members and foreign-property-target rejection passed")
