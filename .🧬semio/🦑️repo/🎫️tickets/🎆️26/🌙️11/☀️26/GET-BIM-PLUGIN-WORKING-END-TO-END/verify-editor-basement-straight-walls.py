import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
expected = json.loads((ticket / "editor-basement-straight-walls.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    for record in expected["walls"]:
        wall = model.by_id(record["id"])
        usage = model.by_id(record["material"])
        assert wall.is_a("IfcWall") and wall.Tag == record["tag"]
        assert usage.is_a("IfcMaterialLayerSetUsage")
        assert [relation.RelatingMaterial for relation in wall.HasAssociations if relation.is_a("IfcRelAssociatesMaterial")] == [usage]
        representations = sorted([rep.RepresentationIdentifier, rep.RepresentationType] for rep in wall.Representation.Representations)
        assert representations == expected["representations"]
        openings = sorted([relation.id(), relation.RelatedOpeningElement.id()] for relation in wall.HasOpenings)
        assert openings == record["openings"]
print(f"{len(expected['walls'])} straight basement walls, material usages and opening relations matched in {len(captures)} retained IFC captures")
