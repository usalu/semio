"""🔧 Combine the reviewed peer parent, bindings and funded raster seams."""
from difflib import SequenceMatcher
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json

root = Path(__file__).parent / "🗑️generated"
def archive(name, digest):
    file = root / (name + ".zip")
    assert sha256(file.read_bytes()).hexdigest() == digest
    with ZipFile(file) as source:
        return {name:source.read(name) for name in source.namelist()}

base = archive("draw-artboard-paired-lane-dec12", "3250bda6d26fee13570b08a433d0a843f0781c4d1cf58aacc01293ba8e36476d")
owners = archive("draw-scene-bindings-assets-joint-dec12", "df57be98c785125898d02c1578a29927eb792e2cb5d50b552d1e73efe280bfc7")
parent = archive("draw-mounted-peer-parent-dec13", "5918280effe487faad3b4550ea54d65f8f5824cf43da4bbc58327c53723924b0")
assert base.keys() == owners.keys() == parent.keys()
root_body, = (name for name in base if name.endswith("/🧵️mounted/🦀️.rs"))
assert {name for name in parent if parent[name] != base[name]} == {root_body,"stage.json"}

def edits(source, result):
    matcher = SequenceMatcher(None, source, result, autojunk=False)
    return [(i,j,result[k:l]) for tag,i,j,k,l in matcher.get_opcodes() if tag != "equal"]

original = base[root_body].decode().splitlines(keepends=True)
left = edits(original, owners[root_body].decode().splitlines(keepends=True))
right = edits(original, parent[root_body].decode().splitlines(keepends=True))
for i,j,_ in left:
    for k,l,_ in right:
        assert j <= k or l <= i, (i,j,k,l)
        assert not i == j == k == l, (i,j,k,l)
for i,j,replacement in sorted(left+right, key=lambda row:row[:2], reverse=True):
    original[i:j] = replacement
combined = owners.copy()
combined[root_body] = "".join(original).encode()
meta = json.loads(owners["stage.json"])
parent_meta = json.loads(parent["stage.json"])
path = root_body.removeprefix("tree/")
assert meta["bases"][path] == parent_meta["bases"][path]
from sys import argv

assert argv[1:] in ([], ["--test"])
if argv[1:]:
    tests = archive("draw-scene-bindings-assets-joint-test-dec12", "b194616334b131d72231fb563560a804ce37cda0f8eeb7de2e30b4da1eda47e4")
    site, = [name for name in combined if name.endswith("/🗺scene-bindings/🦀️.rs")]
    assert tests[site].startswith(combined[site])
    assert {name for name in tests if owners[name] != tests[name]} == {site,"stage.json"}
    combined[site] = tests[site]
meta["id"] = "draw-mounted-fully-reconciled-test-dec13" if argv[1:] else "draw-mounted-fully-reconciled-dec13"
meta["title"] = "Reconcile Draw Mounted Geometry and Paired Viewer"
combined["stage.json"] = json.dumps(meta,ensure_ascii=False).encode()
output = root / (meta["id"]+".zip")
with ZipFile(output,"w",ZIP_DEFLATED) as result:
    for name in sorted(combined):
        result.writestr(ZipInfo(name),combined[name],compress_type=ZIP_DEFLATED)
print(json.dumps({"archive":sha256(output.read_bytes()).hexdigest(),"parent":sha256(combined[root_body]).hexdigest(),"paths":len(meta["bases"]),"simultaneous_hunks":[len(left),len(right)]}))
