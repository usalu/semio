import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / "editor-roof-wall-attachments.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    for expected in vectors["attachments"]:
        relation = model.by_id(expected["id"])
        assert relation.is_a("IfcRelDefinesByProperties")
        assert [wall.Tag for wall in relation.RelatedObjects] == [expected["wall"]]
        attachment = relation.RelatingPropertyDefinition
        assert attachment.Name == vectors["property_set"]
        assert [prop.Name for prop in attachment.HasProperties] == vectors["property_names"]
print(f"{len(vectors['attachments'])} attachment relations matched in each of {len(captures)} retained IFC captures")
