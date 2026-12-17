"""📦 Prepare a scoped current-pointer Canvas session for the composed browser probe."""
from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
import json

root=Path(__file__).parent/"🗑️generated"
source=root/"editor-current-pointer-frame-host-dec13.zip"
with ZipFile(source) as archive:
    stage=json.loads(archive.read("stage.json"))
    candidates={key:archive.read(key+suffix) for key,suffix in (("session",".ts"),("scene",".tsx"))}
assert sha256(candidates["session"]).hexdigest()==stage["session"]["candidate"]
assert sha256(candidates["scene"]).hexdigest()==stage["scene"]
source=root/"editor-peer-frame-deps-dec13.zip"
manifest={}
def add(path,body,expected):
    assert sha256(body).hexdigest()==expected,(path,expected)
    manifest[path]={"sha":expected,"body":body.decode()}
with ZipFile(source) as archive:
    meta=json.loads(archive.read("manifest.json"))
    heads=dict(meta["entries"])
    heads.update((row["path"],row) for row in sorted(meta["matches"],key=lambda row:row["hlc"]))
    for label in ("🎯️local-select","🖍️layer-paint","👆️pointer-lane"):
        path,=(path for path in heads if f"/{label}/" in path)
        digest=heads[path]["sha256"]
        if label=="👆️pointer-lane": assert digest==stage["pointer"]
        add(path,archive.read("peer/"+digest),digest)
        host=path.rsplit("/",2)[0]
add(host+"/🗂️layers-session/🟦️.ts",candidates["session"],stage["session"]["candidate"])
add(host+"/🔶️scene/🟦️.tsx",candidates["scene"],stage["scene"])
base=stage["session"]["candidate"]
with ZipFile(root/"editor-local-preview-guard-dec13.zip") as archive:
    preview=json.loads(archive.read("stage.json"))
    assert preview["session"]["base"]==base
    assert sha256(archive.read("session.ts")).hexdigest()==preview["session"]["candidate"]
with ZipFile(root/"editor-frame-meta-dec13.zip") as archive:
    final=json.loads(archive.read("stage.json"))
    assert final["session"]["base"]==preview["session"]["candidate"]
    add(host+"/🗂️layers-session/🟦️.ts",archive.read("session.ts"),final["session"]["candidate"])
    add(host+"/🔶️scene/🟦️.tsx",archive.read("scene.tsx"),final["scene"])
    add(host+"/🟦️.tsx",archive.read("entry.tsx"),final["entry"])
import sys
sparse="--sparse" in sys.argv
if sparse:
    with ZipFile(root/"editor-sparse-segments-dec13.zip") as archive:
        meta=json.loads(archive.read("stage.json"))
        path=meta["entry"].removeprefix("tree/")
        assert manifest[path]["sha"]==meta["base"]
        add(path,archive.read("session.ts"),meta["candidate"])
(root/("editor-composed-sparse-canvas-session-dec13.json" if sparse else "editor-composed-canvas-session-dec13.json")).write_text(json.dumps(manifest,ensure_ascii=False))
print(json.dumps({path:value["sha"] for path,value in manifest.items()},ensure_ascii=False))
