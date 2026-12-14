"""🔗 Checks authored wall attachment order against both IFC4 captures."""
from pathlib import Path
from hashlib import sha256
import json
import ifcopenshell

ticket = Path(__file__).parent
source_path = json.loads((ticket / "remaining-ceiling-vectors.json").read_text())["source"]
source = json.loads(Path(source_path).read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
expected = []
for ordinal, (wall, record) in enumerate(sorted(source["walls"].items())):
    for family in ("Roof", "Slab", "Ceiling"):
        if family in record["top"]:
            expected.append((ordinal, wall, record["top"][family][family.lower()], "TopAttach"))
    if record.get("base_slab"):
        expected.append((ordinal, wall, record["base_slab"], "BaseAttach"))
for capture in captures:
    path = ticket / capture["path"]
    assert sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    actual = [
        (r.id(), r.RelatingElement.Tag, r.RelatedElement.Tag, r.Description)
        for r in sorted(model.by_type("IfcRelConnectsElements"), key=lambda row: row.id())
    ]
    assert [r[1:] for r in actual] == [r[1:] for r in expected]
    assert [r[0] for r in actual] == [6049, 6050, 6051, 6052]
print(expected)
