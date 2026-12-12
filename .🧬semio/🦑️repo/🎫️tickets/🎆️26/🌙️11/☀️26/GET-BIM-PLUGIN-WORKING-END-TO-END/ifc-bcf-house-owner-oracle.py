from pathlib import Path
import hashlib, json, sys
sys.path.insert(0, ".cache/b/d/m/python/environments/workspace-1f94ceb9b14f4bba/lib/python3.14/site-packages")
import ifcopenshell, ifcopenshell.guid
base = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures")
snapshot = json.loads((base / "🏗️ifc/🏠️house/📸️snapshot/🔣️.json").read_text())
assert "w-south" in snapshot["walls"]
path = base / "🏢️ifc4/🏠️house/🏠️house.ifc"
model = ifcopenshell.open(str(path))
products = [x for x in model.by_type("IfcWall") if x.Tag == "w-south"]
assert len(products) == 1
mask = (1 << 64) - 1
def h(s, seed):
    for b in s.encode(): seed = ((seed ^ b) * 0x100000001b3) & mask
    return seed
def mix(v):
    v ^= v >> 30; v = v * 0xbf58476d1ce4e5b9 & mask; v ^= v >> 27; v = v * 0x94d049bb133111eb & mask
    return v ^ (v >> 31)
def guid(s):
    a = mix(h(s, 0xcbf29ce484222325)); b = mix(h(s, 0x84222325cbf29ce4) ^ (((a << 17) | (a >> 47)) & mask))
    return ifcopenshell.guid.compress(f"{a:016x}{b:016x}")
live_bcf = guid("w-south")
expected = guid("semantic-product:w-south")
assert products[0].GlobalId != live_bcf
assert len({products[0].GlobalId, live_bcf, expected}) == 3
print(json.dumps({"fixtureSha256": hashlib.sha256(path.read_bytes()).hexdigest(), "tag": products[0].Tag, "ifcClass": products[0].is_a(), "committedIfcGuid": products[0].GlobalId, "liveBcfGuid": live_bcf, "candidateGuid": expected}, sort_keys=True))
