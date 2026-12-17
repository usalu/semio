"""🧾 Stage bounded native batches and conservative typed close receipts."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
parent = generated / "wgpu-mounted-canvas-native-frame-current-dec13.zip"
digest = lambda data: sha256(data).hexdigest()
assert digest(parent.read_bytes()) == "ad9b370cc42868345b72caa223bd65d9df059a28b5fe27f8dec90591df1fbaf9"
with ZipFile(parent) as archive:
    manifest = json.loads(archive.read("stage.json"))
    sequence, = [name for name in manifest["bases"] if name.endswith("🧺️typed-layers/🦀️.rs")]
    native, = [name for name in manifest["bases"] if name.endswith("🧺️typed-layers/🧷️native/🦀️.rs")]
    prior = {path: archive.read("tree/" + path) for path in (sequence, native)}
assert digest(prior[sequence]) == "217d1c6cce9ba7a08106398a826df2f8b3bf8b2f277e3a7e235b0dfc276922b6"
assert digest(prior[native]) == "ef5da91b9c372a4407657fca4a627f8d893de0d124e3152704c6be7ffa448999"
assert prior[sequence] == (ticket / "canvas-typed-layer-read-receipt-dec13.rs").read_bytes() + (ticket / "canvas-typed-layer-status-dec13.rs").read_bytes()
assert prior[native] == (ticket / "canvas-paired-native-producer-dec13.rs").read_bytes() + (ticket / "canvas-stable-sequence-owner-dec13.rs").read_bytes()
after = {sequence: (ticket / "canvas-typed-layer-close-field-receipt-dec13.rs").read_bytes() + (ticket / "canvas-typed-layer-status-dec13.rs").read_bytes(), native: prior[native] + (ticket / "canvas-typed-batch-operator-dec13.rs").read_bytes()}
metadata = dict(version=1, id="wgpu-canvas-batch-close-fields-native-frame-dec13", lane="agent", bases={path: manifest["bases"][path] for path in after}, dependencies={path:digest(data) for path,data in prior.items()}, parent=dict(name=parent.name, sha256=digest(parent.read_bytes())), requires=["mounted producer must settle each receipt and preserve pending recovery", "Source retirement stock and original retirement scheduling remain required"])
entries = {"stage.json": json.dumps(metadata, ensure_ascii=False, sort_keys=True).encode(), **{"tree/"+path:data for path,data in after.items()}}
out = generated / "wgpu-canvas-batch-close-fields-native-frame-dec13.zip"
with ZipFile(out,"w") as archive:
    for key,data in sorted(entries.items()): archive.writestr(ZipInfo(key),data,compress_type=ZIP_DEFLATED)
with ZipFile(out) as archive:
    assert archive.testzip() is None
    assert all(archive.read(key)==data for key,data in entries.items())
print("stage",digest(out.read_bytes()),"outputs",{path:digest(data) for path,data in after.items()})
