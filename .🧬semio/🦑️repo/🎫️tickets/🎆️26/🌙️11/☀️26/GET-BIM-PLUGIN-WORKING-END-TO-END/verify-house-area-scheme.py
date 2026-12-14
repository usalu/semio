"""📐 Verify House area scheme groups and their authored metadata independently."""
import hashlib
import json
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / "house-area-scheme.vectors.json").read_text())
source_ref = json.loads((ticket / "house-zone-and-wall-frontier.vectors.json").read_text())
source_bytes = Path(source_ref["source"]).read_bytes()
assert hashlib.sha256(source_bytes).hexdigest() == source_ref["sourceSha256"]
source = json.loads(source_bytes)["area_schemes"]
assert sorted(source) == [row["key"] for row in vectors["groups"]]

reference = ifcopenshell.file(schema="IFC4")
for row in vectors["groups"]:
    reference.create_entity(
        "IfcGroup", GlobalId=row["guid"], Name=source[row["key"]]["name"], ObjectType="AreaScheme"
    )
roundtrip = ifcopenshell.file.from_string(reference.to_string())
assert [g.GlobalId for g in roundtrip.by_type("IfcGroup")] == [row["guid"] for row in vectors["groups"]]

for cut in vectors["captureCuts"]:
    graph = ifcopenshell.open(str(ticket / cut))
    for row in vectors["groups"]:
        authored = source[row["key"]]
        group = graph.by_id(row["id"])
        assert group.is_a() == "IfcGroup"
        assert (group.GlobalId, group.Name, group.Description, group.ObjectType, group.OwnerHistory) == (
            row["guid"], authored["name"], None, "AreaScheme", None
        )
        sets = [
            relation.RelatingPropertyDefinition for relation in group.IsDefinedBy
            if relation.is_a("IfcRelDefinesByProperties")
            and relation.RelatingPropertyDefinition.Name == "Semio_Authoring"
        ]
        assert len(sets) == 1
        data = {prop.Name: prop.NominalValue.wrappedValue for prop in sets[0].HasProperties}
        assert data["Id"] == row["key"] and data["Measure"] == authored["measure"]
        assert json.loads(data["Usages"]) == authored["usages"]
        assert json.loads(data["Zones"]) == authored["zones"]
    print(f"{cut}: four source-ordered area groups and deferred authoring properties")
