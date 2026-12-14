import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
expected = json.loads((ticket / "editor-ground-upper-wall-run.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    for record in expected["walls"]:
        wall = model.by_id(record["id"])
        usage = model.by_id(record["material"])
        assert wall.is_a("IfcWall") and wall.Tag == record["tag"], record["tag"]
        assert usage.is_a("IfcMaterialLayerSetUsage"), record["tag"]
        assert any(relation.RelatingMaterial == usage for relation in wall.HasAssociations if relation.is_a("IfcRelAssociatesMaterial")), record["tag"]
        actual = sorted([rep.RepresentationIdentifier, rep.RepresentationType] for rep in wall.Representation.Representations)
        assert actual == expected["representations"], (record["tag"], actual)
print(f"{len(expected['walls'])} ground and upper walls and material usages matched in {len(captures)} retained IFC captures")
