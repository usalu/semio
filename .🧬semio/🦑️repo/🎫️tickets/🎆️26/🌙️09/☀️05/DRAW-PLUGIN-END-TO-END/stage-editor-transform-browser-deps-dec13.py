"""🧾 Assemble the transformed Editor browser test's exact staged and peer modules."""
from hashlib import sha256
import json
import sys
from pathlib import Path
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
base = "draw-canvas-frame-validation-parity-r2-dec13"
gesture_owner = "--gesture-owner" in sys.argv
name = "draw-editor-transform-gesture-owner-dec13" if gesture_owner else base
expected_archive = "578e874ddb80247cea5743fcf90279af9d0a28bd31eedd211a52ae0005dbec6b" if gesture_owner else "f8e7f8ef603a0521853b696d0b80fbc3398617f5f85fe55e6c3b3ffc93051b27"
packed = generated / f"{name}.zip"
capture = generated / f"{base}-transform-dependencies-peer.zip"
assert sha256(packed.read_bytes()).hexdigest() == expected_archive
paths = json.loads((ticket / "draw-editor-transform-browser-ports-dec13.json").read_text())
modules = {}
with ZipFile(packed) as source, ZipFile(capture) as peer:
    stage = json.loads(source.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"]
    for path in paths:
        expected = guard["effective"][path]["sha256"]
        if path in stage["bases"]:
            assert stage["bases"][path] == expected
            data = source.read("tree/" + path)
            if gesture_owner:
                assert sha256(data).hexdigest() == stage["outputs"][path]
        else:
            data = peer.read("peer/" + expected)
            assert sha256(data).hexdigest() == expected
        modules[path] = {"sha": sha256(data).hexdigest(), "body": data.decode()}
suffix = "gesture-owner" if gesture_owner else "fresh"
with (generated / f"editor-transform-{suffix}-browser-modules-dec13.json").open("x", encoding="utf-8") as file:
    json.dump(modules, file, ensure_ascii=False, sort_keys=True)
print(len(modules), guard["snapshot"])
