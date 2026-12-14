from hashlib import sha256
import json
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
manifest = json.loads((ticket / "ground-bay-history.vectors.json").read_text())
model_path = json.loads((ticket / "house-zone-and-wall-frontier.vectors.json").read_text())["source"]
model = json.loads(Path(model_path).read_text())
key = "w-g-south"
assert sorted(model["walls"])[16] == key
assert model["walls"][key]["phase"] == "New"
assert model["properties"][key]["Pset_WallCommon"]["ThermalTransmittance"] == {"Real": {"value": 0.18}}
for capture in manifest["captures"]:
    path = ticket / capture["path"]
    assert sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    source = ifcopenshell.open(str(path))
    wall = source.by_id(762)
    assert (wall.Name, wall.Tag) == ("Ground South", key)
    sets = [
        relation.RelatingPropertyDefinition
        for relation in wall.IsDefinedBy
        if relation.is_a("IfcRelDefinesByProperties")
        and relation.RelatingPropertyDefinition.is_a("IfcPropertySet")
    ]
    assert all(group.Name != "Semio_Authoring" for group in sets)
    values = [
        prop.NominalValue.wrappedValue
        for group in sets if group.Name == "Pset_WallCommon"
        for prop in group.HasProperties if prop.Name == "ThermalTransmittance"
    ]
    assert values == [0.18]
    print(capture["path"], wall.id(), wall.Tag, values[0])
