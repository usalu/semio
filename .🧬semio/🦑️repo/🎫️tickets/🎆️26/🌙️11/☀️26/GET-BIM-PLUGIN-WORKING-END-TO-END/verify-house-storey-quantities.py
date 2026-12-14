"""📏 Verifies the authored IFC4 storey quantities using IfcOpenShell."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).resolve().parent
vectors = json.loads((root / "ground-bay-history.vectors.json").read_text())
models = []
for artifact in vectors["captures"]:
    p = root / artifact["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest() == artifact["sha256"]
    model = ifcopenshell.open(str(p))
    result = []
    for first in range(4227, 4240, 4):
        lower, upper, quantities, rel = [model.by_id(i) for i in range(first, first + 4)]
        assert lower.is_a("IfcQuantityLength") and upper.is_a("IfcQuantityLength")
        assert quantities.is_a("IfcElementQuantity") and rel.is_a("IfcRelDefinesByProperties")
        assert rel.RelatingPropertyDefinition == quantities
        assert list(quantities.Quantities) == [lower, upper]
        assert len(rel.RelatedObjects) == 1 and rel.RelatedObjects[0].is_a("IfcBuildingStorey")
        storey = rel.RelatedObjects[0]
        result.append([first, storey.id(), storey.Name, quantities.Name, [[lower.Name, lower.LengthValue], [upper.Name, upper.LengthValue]]])
    models.append(result)
expected = json.loads((root / "house-storey-quantities.vectors.json").read_text())
assert all(result == expected for result in models)
print(json.dumps({"captures": len(models), "storeys": len(expected), "rows": 4 * len(expected)}))
