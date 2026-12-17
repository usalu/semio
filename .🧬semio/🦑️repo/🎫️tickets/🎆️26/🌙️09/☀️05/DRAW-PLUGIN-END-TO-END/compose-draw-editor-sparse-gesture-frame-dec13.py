"""🧩 Compose the sparse Draw frame sources over the verified browser backend stage."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root=Path(__file__).parent/"🗑️generated"
source=root/"draw-editor-verified-frame-canvas-backends-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="bc6be1a9f5c5d8586f60a78d78395724e059ba5a05fcbc2e6e7c8b391a5f28c2"
with ZipFile(source) as archive:
    entries={name:archive.read(name) for name in archive.namelist()}
stage=json.loads(entries["stage.json"])
guards=json.loads((root/"draw-editor-verified-frame-backends-guards-dec13.json").read_text())

for name,digest,expected,replace in (
    ("draw-editor-sparse-frame-producer-dec13","e7a433550631918b6d7d34078ace680fcb2f2dc8878e5f1f3d0b487545a20c8e","3890c691e638371b3b35b6d04e6bb305c13ea4096d66e1644b222fff705799a1",True),
    ("wgpu-draw-sparse-frame-dec13","5c62de30c573d2e301e0edd62dc3e80dcb59ee16bdadcb8be200caa2b806b8be","b2beea7e29eff1d28b0bd68be6df8b7323d4d86a56eb20b0f03e5756a3bf9d17",True),
    ("draw-sparse-path-edits-dec13","da0168a98ccb92f7345a8d48a82d2996fbbd29d5972231a4b938099b2dfc345d","37ba13e791e3228bdb130ba013581aec3cdaa850fc796f7134e8cc29b0d248ef",False),
):
    component=root/(name+".zip")
    assert sha256(component.read_bytes()).hexdigest()==digest
    with ZipFile(component) as archive:
        bases=json.loads(archive.read("stage.json"))["bases"]
        (path,guard),=bases.items()
        entry="tree/"+path
        candidate=archive.read(entry)
    assert sha256(candidate).hexdigest()==expected
    if replace:
        assert stage["bases"][path]==guards[path]==guard and entry in entries
    else:
        assert path not in stage["bases"] and path not in guards and entry not in entries
        stage["bases"][path]=guards[path]=guard
    entries[entry]=candidate

with ZipFile(root/"editor-sparse-segments-dec13.zip") as archive:
    meta=json.loads(archive.read("stage.json"))
    entry=meta["entry"]
    candidate=archive.read("session.ts")
assert sha256(entries[entry]).hexdigest()==meta["base"]
assert sha256(candidate).hexdigest()==meta["candidate"]=="556ccb8b84ae56eb088a896467c5df89b2d95427a579591fc2327193007b4712"
entries[entry]=candidate

stage["id"]="draw-editor-sparse-gesture-frame-dec13"
stage["title"]="Compose Sparse Draw Node Previews Across Canvas Backends"
entries["stage.json"]=json.dumps(stage,ensure_ascii=False).encode()
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)
assert len(stage["bases"])==40 and len(guards)==59
(root/"draw-editor-verified-frame-sparse-guards-dec13.json").write_text(json.dumps(guards,ensure_ascii=False))
(root/"draw-editor-verified-frame-sparse-scope-dec13.json").write_text(json.dumps({"snapshot":"1797043018788-000000-g1-server","paths":sorted(guards)},ensure_ascii=False))
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"selected":len(stage["bases"]),"scoped":len(guards)}))
