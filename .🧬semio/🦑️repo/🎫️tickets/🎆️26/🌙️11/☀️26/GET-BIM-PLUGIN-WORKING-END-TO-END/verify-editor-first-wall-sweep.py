import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
expected = json.loads((ticket / "editor-first-wall-sweep.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
source = json.loads(Path(expected["snapshot"]).read_text())["wall_sweeps"]
authored = source[expected["tag"]]
for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    member = model.by_id(expected["member"])
    relation = model.by_id(expected["relation"])
    assert member.is_a("IfcMember") and member.Tag == expected["tag"]
    assert [[r.RepresentationIdentifier, r.RepresentationType] for r in member.Representation.Representations] == [["Body", "SweptSolid"]]
    assert relation.is_a("IfcRelDefinesByProperties") and list(relation.RelatedObjects) == [member]
    section = relation.RelatingPropertyDefinition
    assert section.Name == "Semio_WallSweep"
    values = {row.Name: row.NominalValue.wrappedValue for row in section.HasProperties}
    assert list(values) == expected["properties"]
    assert values["SweepId"] == expected["tag"] and values["Run"] == 0
    assert values["Host"] == authored["host"] and values["Side"] == authored["side"]
    assert values["Height"] == authored["height"] and values["Inset"] == authored["inset"]
    assert values["Material"] == authored["material"] and json.loads(values["Profile"]) == authored["profile"]
print(f"Wall sweep member and eight ordered authored properties matched in {len(captures)} retained IFC captures")
