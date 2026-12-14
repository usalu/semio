"""🔗 Checks authored wall attachment order against both IFC4 captures."""
from pathlib import Path
from hashlib import sha256
import json
import ifcopenshell

MASK = (1 << 64) - 1

def mix(value):
    value = ((value ^ (value >> 30)) * 0xBF58476D1CE4E5B9) & MASK
    value = ((value ^ (value >> 27)) * 0x94D049BB133111EB) & MASK
    return value ^ (value >> 31)

def global_id(wall, target, role):
    high, low = 0xCBF29CE484222325, 0x84222325CBF29CE4
    for part in ("IFCRELCONNECTSELEMENTS:", wall, ":", target, ":", role):
        for byte in part.encode("utf-8"):
            high = ((high ^ byte) * 0x100000001B3) & MASK
            low = ((low ^ byte) * 0x100000001B3) & MASK
    high = mix(high)
    low = mix(low ^ (((high << 17) & MASK) | (high >> 47)))
    return ifcopenshell.guid.compress(f"{high:016x}{low:016x}")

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
    relations = sorted(model.by_type("IfcRelConnectsElements"), key=lambda row: row.id())
    assert all(r.OwnerHistory is None and r.Name is None and r.ConnectionGeometry is None
               for r in relations)
    actual = [
        (r.id(), r.RelatingElement.Tag, r.RelatedElement.Tag, r.Description, r.GlobalId)
        for r in relations
    ]
    assert [r[1:4] for r in actual] == [r[1:] for r in expected]
    assert [r[4] for r in actual] == [global_id(*r[1:]) for r in expected]
    assert [r[0] for r in actual] == [6049, 6050, 6051, 6052]
print([(wall, target, role, global_id(wall, target, role))
       for _, wall, target, role in expected])
