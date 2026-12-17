"""🧷 Add the WGPU browser cancellation adapter to the verified frame stage."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root=Path(__file__).parent/"🗑️generated"
source=root/"draw-editor-verified-frame-host-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="2f5fd409dcab46e2546bb051cdb7796232c67624347fd22c6802b8c5d44ef9b5"
with ZipFile(source) as archive:
    entries={name:archive.read(name) for name in archive.namelist()}
stage=json.loads(entries["stage.json"])
with ZipFile(root/"wgpu-pointer-loss-stage-dec13.zip") as archive:
    meta=json.loads(archive.read("stage.json"))
    body=archive.read("browser-host.ts")
assert meta["base"]=="97bc5c871b0893585f6886deb93709d7b01387cb2e53f3ef0abdb272ca4b024b"
assert sha256(body).hexdigest()==meta["candidate"]=="5b1123624128a259a9dd20424ff4872679cf057cb4afaef4c6a09cfb345f919b"
path="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host/🟦️.ts"
assert path not in stage["bases"]
stage["bases"][path]=meta["base"]
entries["tree/"+path]=body
stage["id"]="draw-editor-verified-frame-canvas-backends-dec13"
stage["title"]="Compose Retained Draw Frames and Browser Pointer Cancellation"
entries["stage.json"]=json.dumps(stage,ensure_ascii=False).encode()
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)
guards=json.loads((root/"draw-editor-verified-frame-host-guards-dec13.json").read_text())
assert len(guards)==57 and path not in guards
guards[path]=meta["base"]
(root/"draw-editor-verified-frame-backends-guards-dec13.json").write_text(json.dumps(guards,ensure_ascii=False))
(root/"draw-editor-verified-frame-backends-scope-dec13.json").write_text(json.dumps({"snapshot":"1797043018788-000000-g1-server","paths":sorted(guards)},ensure_ascii=False))
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"selected":len(stage["bases"]),"scoped":len(guards)}))
