"""📨 Route Draw dispatch through its observed interaction and initial observer custody."""

import hashlib
import json
import zipfile
from pathlib import Path

generated = Path(__file__).parent / "🗑️generated"
path = (
    "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
    "🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs"
)
with zipfile.ZipFile(generated / "draw-release-verification-dec12.zip") as release:
    base = json.loads(release.read("stage.json"))["bases"][path]
with zipfile.ZipFile(generated / "draw-mounted-editor-metadata-overlay-dec12.zip") as overlay:
    body = overlay.read("tree/" + path)
assert hashlib.sha256(body).hexdigest() == "07eeeb29b992e8ec5552391cabdfae9ea63bad56bb002a9b57366a9dfdab69c0"
assert b"reserved_producer: None,reserved_host_observer:None," in Path(path).read_bytes()

for old, new in (
    (b"self.capture_local_interaction_identity()",
     b"self.interaction.capture_local_interaction_identity(self.stores, meta.instance_id)"),
    (b"                reserved_producer: None,\n",
     b"                reserved_producer: None,\n                reserved_host_observer: None,\n"),
):
    assert body.count(old) == 1
    body = body.replace(old, new)

identity = "draw-dispatch-observer-r2-dec12"
manifest = dict(version=1, id=identity, lane="agent",
                title="Preserve Observer Custody in Typed Draw Dispatch", bases={path: base}, deletes=[])
destination = generated / f"{identity}.zip"
with zipfile.ZipFile(destination, "x") as stage:
    for member, data in (("stage.json", json.dumps(manifest, ensure_ascii=False).encode()), ("tree/" + path, body)):
        stage.writestr(zipfile.ZipInfo(member), data, compress_type=zipfile.ZIP_DEFLATED)
print(hashlib.sha256(destination.read_bytes()).hexdigest())
