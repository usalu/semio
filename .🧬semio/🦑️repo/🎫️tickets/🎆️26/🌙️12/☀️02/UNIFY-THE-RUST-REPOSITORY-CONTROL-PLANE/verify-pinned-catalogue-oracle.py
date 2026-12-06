"""📋️ Reconstructs every portable pinned record through independent gzip and SHA-256."""
from hashlib import sha256
from pathlib import Path
import gzip
import json
import sys

root = Path(sys.argv[1])
fixture = json.loads((root / "pinned-records.json").read_bytes())
expected = json.loads((root / "catalogue.json").read_bytes())
manifest_bytes = fixture["closed"]["json"].encode()
assert sha256(manifest_bytes).hexdigest() == fixture["closed"]["digest"]
manifest = json.loads(manifest_bytes)
assert manifest["graph"]["admission"]["selection"] == {"kind": "all"}
records = {}
for row in fixture["records"]:
    packed = bytes.fromhex(row["hex"])
    assert sha256(packed).hexdigest() == row["digest"]
    records[row["digest"]] = json.loads(gzip.decompress(packed))
    assert records[row["digest"]] == row["content"]
projects = dict((name, records[digest]) for name, digest in manifest["projects"])
assert all(isinstance(records[key], list) for key in manifest["dependencies"])
assert all(isinstance(records[key], dict) for key in manifest["externalNodes"])
units = lambda value: value.encode("utf-16-be")
actual = {"projects": sorted(projects, key=units),
          "targets": sorted({target for value in projects.values() for target in value["targets"]}, key=units)}
assert {key:expected[key] for key in actual} == actual
project = expected["project"]
selected_bytes = project["manifest"].encode()
assert sha256(selected_bytes).hexdigest() == project["digest"]
selected = json.loads(selected_bytes)
assert selected["graph"]["admission"]["selection"] == {"kind": "owners", "projects": [project["owner"]], "exclude": []}
assert {key:selected[key] for key in ("projects","dependencies","externalNodes")} == {key:manifest[key] for key in ("projects","dependencies","externalNodes")}
owner_digest = dict(selected["projects"])[project["owner"]]
owner_gzip = next(bytes.fromhex(row["hex"]) for row in fixture["records"] if row["digest"] == owner_digest)
assert gzip.decompress(owner_gzip) == project["document"].encode()
assert records[owner_digest]["name"] == project["owner"]
print(json.dumps({"records": len(records), "selectedOwner": project["owner"], **actual}, ensure_ascii=False))
