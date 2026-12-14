from hashlib import sha256
from pathlib import Path
import json

import ifcopenshell

ticket = Path(__file__).parent
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
expected = [
    (5122, 483, "Attic", 2, "1fcRKHsEJwWsW7EUHSD3LE", "2fa3EjQZtbLkyXRFUujXCs"),
    (5125, 487, "Basement", -1, "0Sa4ShAdw19LYX5KkkRspC", "1Ma97QmTkqYPTF2$jcb0Po"),
    (5128, 489, "Ground Floor", 0, "3DtumdShRC9E5XQDNCh0LX", "1m$vt6PjoZUSZ5G_xvh0HI"),
    (5131, 493, "Upper Floor", 1, "3xEnB2ZqGXuMYP81r9Wu8r", "25fUnqgUJ9b8oZQ_fmsifG"),
]
for capture in captures:
    artifact = ticket / capture["path"]
    assert sha256(artifact.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(artifact))
    assert model.schema == "IFC4"
    for first, target, name, level, set_guid, relation_guid in expected:
        value, properties, relation = (model.by_id(first + offset) for offset in range(3))
        storey = model.by_id(target)
        assert storey.is_a("IfcBuildingStorey") and storey.Name == name, (target, storey.Name)
        assert value.is_a("IfcPropertySingleValue") and value.Name == "Level"
        assert value.Description is None and value.Unit is None
        assert value.NominalValue.is_a("IfcInteger") and value.NominalValue.wrappedValue == level
        assert properties.is_a("IfcPropertySet") and properties.Name == "Semio_Authoring"
        assert properties.GlobalId == set_guid and properties.HasProperties == (value,)
        assert relation.is_a("IfcRelDefinesByProperties") and relation.GlobalId == relation_guid
        assert relation.RelatedObjects == (storey,) and relation.RelatingPropertyDefinition == properties
    assert model.by_id(5134).Name == "DerivedRows"
    print(f"{artifact.relative_to(ticket)}: storey authoring rows 5122–5133 match")
