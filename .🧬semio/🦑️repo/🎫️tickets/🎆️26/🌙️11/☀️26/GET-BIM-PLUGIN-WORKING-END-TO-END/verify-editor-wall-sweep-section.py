import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
expected = json.loads((ticket / "editor-wall-sweep-section.vectors.json").read_text())
source = json.loads(Path(expected["snapshot"]).read_text())["wall_sweeps"]
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    order = []
    for authored_index, run_index, member_id, relation_id in expected["runs"]:
        tag = expected["authored_tags"][authored_index]
        authored = source[tag]
        member, relation = model.by_id(member_id), model.by_id(relation_id)
        assert member.is_a("IfcMember") and member.Tag == tag
        assert [(r.RepresentationIdentifier, r.RepresentationType) for r in member.Representation.Representations] == [("Body", "SweptSolid")]
        assert relation.is_a("IfcRelDefinesByProperties") and tuple(relation.RelatedObjects) == (member,)
        section = relation.RelatingPropertyDefinition
        assert section.Name == "Semio_WallSweep"
        values = {row.Name: row.NominalValue.wrappedValue for row in section.HasProperties}
        assert list(values) == expected["properties"]
        values["Profile"] = json.loads(values["Profile"])
        assert values == {"SweepId": tag, "Run": run_index, **{name.title(): authored[name] for name in ("host", "side", "height", "inset", "material", "profile")}}
        order.append(relation_id)
    relations = [e.id() for e in model.by_type("IfcRelDefinesByProperties")
                 if getattr(e.RelatingPropertyDefinition, "Name", None) == "Semio_WallSweep"]
    assert order == sorted(relations)
    assert model.by_id(expected["first_column_profile"]).is_a("IfcCircleProfileDef")
print(f"Seven authored wall sweep runs and the first column profile matched in {len(captures)} retained IFC captures")
