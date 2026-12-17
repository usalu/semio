"""🛰️ Verify and combine the disjoint Dock view reuse and read-only Canvas source edits."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
name = "wgpu-canvas-dock-reuse-with-pan-buttons-dec13"

def digest(data):
    return sha256(data).hexdigest()

def verified_zip(name, checksum):
    file = generated / (name + ".zip")
    assert digest(file.read_bytes()) == checksum, name
    return ZipFile(file)

ancestor_name = "wgpu-mounted-canvas-dock-mutation-candidate-dec13"
ancestor_sha = "1aff5450b83bd0ce792a3d253f5abab14c25688d5e8627b51ff66d8e4ac00b04"
dock_name = "wgpu-mounted-canvas-dock-view-reuse-candidate-dec13"
dock_sha = "f789c20714bfc457ad815201dcfeb7450e036a7d07f194feea727fa8ac6a74fd"
parent_name = "wgpu-mounted-canvas-scene-pan-buttons-candidate-dec13"
parent_sha = "f9067521e5bc467e58b87017c81481d0ec73361c1940f58bf0ed9496ff15d8dd"

with verified_zip(ancestor_name, ancestor_sha) as ancestor, verified_zip(dock_name, dock_sha) as dock, verified_zip(parent_name, parent_sha) as parent:
    a, d, p = [json.loads(z.read("stage.json")) for z in (ancestor, dock, parent)]
    changed = {path for path, output in d["outputs"].items() if a["outputs"].get(path) != output}
    assert len(changed) == 5, changed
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
