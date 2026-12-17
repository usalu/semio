"""🧩 Join the verified retained Editor browser path and declare its coordinator prerequisites."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root=Path(__file__).parent/"🗑️generated"
rust=root/"draw-editor-paired-gesture-frame-dec13.zip"
surface=root/"draw-editor-composed-surface-dec13.zip"
assert sha256(rust.read_bytes()).hexdigest()=="e119bed8d040ef7c0a55e0e783a857c6cd1b682b5cda93c588721a0361a3a182"
assert sha256(surface.read_bytes()).hexdigest()=="8369d7bc3e1184d3ae85ad7578fb46ac7d6723d551a0cd6ed19b58582eb787b6"
with ZipFile(rust) as archive:
    entries={name:archive.read(name) for name in archive.namelist()}
stage=json.loads(entries["stage.json"])
with ZipFile(surface) as archive:
    surfaces=json.loads(archive.read("stage.json"))
    for path,base in surfaces["bases"].items():
        assert path not in stage["bases"]
        stage["bases"][path]=base
        entries["tree/"+path]=archive.read("tree/"+path)

host="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/"
selected=json.loads((root/"editor-composed-canvas-session-dec13.json").read_text())
bases={
    host+"🗂️layers-session/🟦️.ts":"d92122f900c45c894c8944b74bea083da5b9aa1df8b13b7919d74f1f54d36b88",
    host+"🔶️scene/🟦️.tsx":"ed2a59fa593cf38cc2ddfded4f1c70489735c5be9c5a3cbe993edb321daf6364",
    host+"🟦️.tsx":"98b55f6b405203d9485fc43749f51d140e38d0db399fe8683ba1036adedc9adb",
}
expected=[
    "9da9373eb09f03fbd735868f81e3188ca56e4fba82b8c6a59ad7a38b7a5490d6",
    "70722c47c3afba451f491689fbf8684205a4e270068e8577c72d67d520203c87",
    "7774144a452b79dabe9edd9eda0edeff33120045e1df65b2f600f8a685303449",
]
for (path,base),candidate in zip(bases.items(),expected):
    body=selected[path]["body"].encode()
    assert sha256(body).hexdigest()==candidate
    assert path not in stage["bases"]
    stage["bases"][path]=base
    entries["tree/"+path]=body
assert len(stage["bases"])==38
stage["id"]="draw-editor-verified-frame-host-dec13"
stage["title"]="Compose Retained Draw Frames with Current Browser Pointer Ownership"
entries["stage.json"]=json.dumps(stage,ensure_ascii=False).encode()
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)

source=root/"draw-browser-point-editing-selection-dec13.json"
assert sha256(source.read_bytes()).hexdigest()=="98fba522e1741fff1471bb8ca99d7e7344b208737cae2e80131d0633061f147f"
prior=json.loads(source.read_text())
paths=dict(stage["bases"])
def guard(path,digest):
    assert path not in paths or paths[path]==digest,(path,paths.get(path),digest)
    paths[path]=digest
for row in prior["selected_stages"]:
    guard(row["path"],row["base"])
for row in prior["captured_peer_prerequisites"]:
    guard(row["path"],row["sha256"])
for path,row in selected.items():
    if path not in bases:guard(path,row["sha"])
for path,row in json.loads((root/"editor-composed-surface-dependencies-dec13.json").read_text()).items():
    guard(path,row["sha"])
scope=root/"draw-editor-verified-frame-host-scope-dec13.json"
scope.write_text(json.dumps({"snapshot":"1797043018788-000000-g1-server","paths":sorted(paths)},ensure_ascii=False))
(root/"draw-editor-verified-frame-host-guards-dec13.json").write_text(json.dumps(paths,ensure_ascii=False))
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"selected":len(stage["bases"]),"scoped":len(paths)}))
