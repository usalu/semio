"""🔐 Verifies the final IFC4 classification association rows against both pinned exports."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
repo = next(path for path in ticket.parents if (path / ".git").exists())
oracle = json.loads((ticket / "🗑️generated/ifc4-classification-association-authored-oracle.json").read_text())
source_path = json.loads((ticket / "remaining-ceiling-vectors.json").read_text())["source"]
source = (repo / source_path).read_bytes()
assert hashlib.sha256(source).hexdigest() == oracle["snapshot_sha256"]
assignments = sorted((holder, system, code)
                     for holder, rows in json.loads(source)["classifications"].items()
                     for system, code in rows.items())
mask = (1 << 64) - 1
seeds = (0xCBF29CE484222325, 0x84222325CBF29CE4)

def mix(n):
    n = ((n ^ (n >> 30)) * 0xBF58476D1CE4E5B9) & mask
    n = ((n ^ (n >> 27)) * 0x94D049BB133111EB) & mask
    return n ^ (n >> 31)

def guid(system, code):
    data = b":".join(s.encode("utf-8") for s in ("IFCRELASSOCIATESCLASSIFICATION", system, code))
    hashes = []
    for value in seeds:
        for byte in data:
            value = ((value ^ byte) * 0x100000001B3) & mask
        hashes.append(value)
    hi = mix(hashes[0])
    lo = mix(hashes[1] ^ (((hi << 17) & mask) | (hi >> 47)))
    return ifcopenshell.guid.compress(f"{hi:016x}{lo:016x}")

for capture in oracle["captures"]:
    path = repo / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    graph = ifcopenshell.open(str(path))
    identifiers = []
    seen = []
    for value in capture["rows"]:
        row = graph.by_id(value["row"])
        keys = {(item["system"], item["code"]) for item in value["keys"]}
        assert len(keys) == 1
        system, code = keys.pop()
        assert row.GlobalId == guid(system, code)
        assert row.OwnerHistory is None and row.Name is None and row.Description is None
        assert [x.id() for x in row.RelatedObjects] == value["holders"]
        assert row.RelatingClassification.id() == value["reference"]
        identifiers.append((row.id(), row.GlobalId))
        seen.extend((item["holder"], item["system"], item["code"]) for item in value["keys"])
    assert sorted(seen) == assignments
    assert graph.by_id(1231).is_a("IfcDoor") and graph.by_id(1354).is_a("IfcWindow")
    assert graph.by_id(6049).is_a("IfcRelConnectsElements")
    assert max(row.id() for row in graph) == 6052
    print(identifiers)
