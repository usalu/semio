"""🧩 Select the peer-derived React frame owners with the composed Rust stage."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root=Path(__file__).parent/"🗑️generated"
current=root/"draw-editor-paired-gesture-frame-dec13.zip"
assert sha256(current.read_bytes()).hexdigest()=="e119bed8d040ef7c0a55e0e783a857c6cd1b682b5cda93c588721a0361a3a182"
with ZipFile(current) as archive:
    entries={name:archive.read(name) for name in archive.namelist()}
stage=json.loads(entries["stage.json"])
with ZipFile(root/"editor-split-lanes-peer-dec13.zip") as archive:
    capture=json.loads(archive.read("manifest.json"))
    heads=dict(capture["entries"])
    heads.update((row["path"],row) for row in sorted(capture["matches"],key=lambda row:row["hlc"]))
    by_hash={row["sha256"]:path for path,row in heads.items() if row.get("operation")=="put"}
def include(data,base,path=None):
    if path is None:
        path=by_hash[base]
    assert path not in stage["bases"],path
    assert heads[path]["sha256"]==base
    entries["tree/"+path]=data
    stage["bases"][path]=base

with ZipFile(root/"editor-verified-lane-seam-dec13.zip") as archive:
    verified=json.loads(archive.read("stage.json"))
    data=archive.read("receive.ts")
    assert sha256(data).hexdigest()==verified["candidateSha256"]
    include(data,verified["sourceSha256"],verified["path"])
with ZipFile(root/"editor-frame-handoff-stage-dec13.zip") as archive:
    reader=json.loads(archive.read("stage.json"))
    assert reader["requiresReceiverSha256"]==verified["candidateSha256"]
    data=archive.read("surface-views.tsx")
    assert sha256(data).hexdigest()==reader["candidateSha256"]
    include(data,reader["baseSha256"])
with ZipFile(root/"editor-peer-frame-host-dec13.zip") as archive:
    browser=json.loads(archive.read("stage.json"))
    for name,suffix in (("scene",".tsx"),("session",".ts")):
        data=archive.read(name+suffix)
        assert sha256(data).hexdigest()==browser[name]["candidate"]
        include(data,browser[name]["base"])

assert len(stage["bases"])==37
stage["id"]="draw-editor-retained-frame-peer-dec13"
stage["title"]="Compose Guarded Retained Editor Layers and Gesture Rendering"
entries["stage.json"]=json.dumps(stage,ensure_ascii=False).encode()
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"paths":len(stage["bases"])}))
