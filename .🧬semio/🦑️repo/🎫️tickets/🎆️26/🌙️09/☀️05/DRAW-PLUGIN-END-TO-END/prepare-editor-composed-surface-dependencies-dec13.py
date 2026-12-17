"""📦 Prepare the exact coordinator dependencies used by the Editor SurfaceView witness."""
from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
import json

root=Path(__file__).parent/"🗑️generated"
selected={}
for name in ("editor-composed-surface-peer-dec13.zip", "editor-composed-scene-ts-peer-dec13.zip", "editor-composed-framework-peer-dec13.zip"):
    with ZipFile(root/name) as archive:
        manifest=json.loads(archive.read("manifest.json"))
        heads=dict(manifest["entries"])
        heads.update((row["path"],row) for row in sorted(manifest["matches"],key=lambda row:row["hlc"]))
        for path,row in heads.items():
            assert row["operation"]=="put"
            digest=row["sha256"]
            body=archive.read("peer/"+digest)
            assert sha256(body).hexdigest()==digest
            selected[path]={"sha":digest,"body":body.decode()}
(root/"editor-composed-surface-dependencies-dec13.json").write_text(json.dumps(selected,ensure_ascii=False))
print(json.dumps({path:value["sha"] for path,value in selected.items()},ensure_ascii=False))
