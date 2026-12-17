"""🛰️ Verify and combine the disjoint Dock plan ownership and read-only Canvas source edits."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
name = "wgpu-canvas-dock-plan-with-pan-admission-dec13"

def digest(data):
    return sha256(data).hexdigest()

def verified_zip(name, checksum):
    file = generated / (name + ".zip")
    assert digest(file.read_bytes()) == checksum, name
    return ZipFile(file)

ancestor_name = "wgpu-mounted-canvas-scene-pan-dock-reuse-candidate-dec13"
ancestor_sha = "709d9b60efebfdc51308f049259d1e8a27c3ddcc8d55d4ef17720ec7bb245793"
dock_name = "wgpu-mounted-canvas-dock-plan-witness-v2-candidate-dec13"
dock_sha = "bbede0430f0e622c8886ec11d127d256af2b795531bb8b191cc52d6dd9d05774"
parent_name = "wgpu-mounted-canvas-scene-pan-admission-candidate-dec13"
parent_sha = "bf96473b098c049c5cca6bce147d8209be9133890c6ed84f9d0629ac62e4b49c"

with verified_zip(ancestor_name, ancestor_sha) as ancestor, verified_zip(dock_name, dock_sha) as dock, verified_zip(parent_name, parent_sha) as parent:
    a, d, p = [json.loads(z.read("stage.json")) for z in (ancestor, dock, parent)]
    changed = {path for path, output in d["outputs"].items() if a["outputs"].get(path) != output}
    assert len(changed) == 10, changed
    assert a["bases"].keys() <= d["bases"].keys()
    bases, dependencies, edits = {}, {}, {}
    for path in changed:
        assert len(path.encode("utf-16-le")) // 2 <= 256, path
        assert p["outputs"].get(path) == a["outputs"].get(path), path
        if path in p["outputs"]:
            assert a["bases"][path] == p["bases"][path] == d["bases"][path]
            dependencies[path] = p["outputs"][path]
        output = dock.read("tree/" + path)
        assert digest(output) == d["outputs"][path]
        bases[path] = d["bases"][path]
        edits["tree/" + path] = output

index = {"version":1,"id":name,"lane":"agent",
         "parent":{"name":parent_name+".zip","sha256":parent_sha},"bases":bases,"dependencies":dependencies,
         "requires":[requirement for requirement in d["required"] if requirement not in a["required"]]}
entries = {"stage.json":json.dumps(index,ensure_ascii=False,sort_keys=True).encode(), **edits}
destination = generated / (name + ".zip")
with ZipFile(destination, "x") as archive:
    for key, data in sorted(entries.items()):
        archive.writestr(ZipInfo(key),data,compress_type=ZIP_DEFLATED)
print(destination.name, digest(destination.read_bytes()), len(changed))
