from pathlib import Path
import argparse
import hashlib
import json

import ifcopenshell
import ifcopenshell.guid

parser = argparse.ArgumentParser()
parser.add_argument("snapshot", type=Path)
parser.add_argument("ifc", type=Path)
parser.add_argument("--historical", action="store_true")
args = parser.parse_args()
spec = json.loads(Path(__file__).with_name("ifc-house-identity-vectors.json").read_text())
raw = args.snapshot.read_bytes()
assert hashlib.sha256(raw).hexdigest() == spec["snapshotSha256"]
authored = json.loads(raw)
sha = hashlib.sha256(args.ifc.read_bytes()).hexdigest()
if args.historical:
    assert sha == spec["ifcSha256"]
model = ifcopenshell.open(str(args.ifc))
assert model.schema == "IFC4"
selected = set()
for entry in spec["rows"]:
    item = model.by_guid(entry["guid"])
    assert item.is_a() == entry["type"]
    assert ifcopenshell.guid.expand(item.GlobalId) == entry["uuid"]
    assert ifcopenshell.guid.compress(entry["uuid"]) == entry["guid"]
    if "tag" in entry:
        assert item.Tag == entry["tag"]
        assert item.attribute_name(0) == "GlobalId" and item[0] == entry["guid"]
        assert item.attribute_name(7) == "Tag" and item[7] == entry["tag"]
        matches = [root for root in model.by_type("IfcElement") if root.Tag == entry["tag"]]
        assert [root.id() for root in matches] == [item.id()]
        print(item.is_a(), f"row={item.id()}", f"tag={item[7]}", f"guid={item[0]}")
        selected.add(item.Tag)
    else:
        assert item.id() == entry["id"]
        assert item.OwnerHistory is None
        assert item.Name == authored["project"]["name"] + " Library"
        assert [context.id() for context in item.RepresentationContexts] == entry["contexts"]
        assert item.UnitsInContext.id() == entry["units"]
assert selected == set(authored["issues"][spec["issue"]]["elements"])
print(ifcopenshell.version, sha, "verified library and two selected IFC identities")
