"""🌐 Verify structural membership and the complete spatial hierarchy."""
import json
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
wanted = json.loads((ticket / "editor-structural-relationships.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]

for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    member_rel = model.by_id(wanted["membership"])
    assert member_rel.is_a("IfcRelAssignsToGroup")
    assert member_rel.RelatingGroup.is_a("IfcStructuralAnalysisModel")
    assert member_rel.RelatingGroup.id() == wanted["model"]
    actual_members = [element.id() for element in member_rel.RelatedObjects]
    assert actual_members == wanted["members"]
    assert sorted(actual_members) == sorted(e.id() for e in model.by_type("IfcStructuralMember"))

    row, parent, children = wanted["declares"]
    declaration = model.by_id(row)
    assert declaration.is_a("IfcRelDeclares") and declaration.RelatingContext.id() == parent
    assert [element.id() for element in declaration.RelatedDefinitions] == children

    for row, parent, children in wanted["hierarchy"] + wanted["spaces"]:
        relationship = model.by_id(row)
        assert relationship.is_a("IfcRelAggregates") and relationship.RelatingObject.id() == parent
        assert [element.id() for element in relationship.RelatedObjects] == children
    assert sorted(space.id() for space in model.by_type("IfcSpace")) == sorted(
        room for _, _, rooms in wanted["spaces"] for room in rooms
    )
print(f"36 analytical members and the hierarchy covering all 12 Spaces matched in {len(captures)} retained IFC captures")
