"""🛰️ Reconcile the captured-motion candidate with newer coordinator fixture teardown."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
source = "wgpu-mounted-canvas-captured-motion-candidate-dec13"
destination = "wgpu-mounted-canvas-captured-motion-reconciled-dec13"
archive = generated / (source + ".zip")

def digest(data):
    return sha256(data).hexdigest()

parent = "d3ba9ddb56789f8b216ba2f4161eec877329ffa27cfd43addecc86050d263ca9"
assert digest(archive.read_bytes()) == parent
with ZipFile(archive) as staged, ZipFile(generated / (source + "-captured-motion-final-peer.zip")) as capture:
    manifest = json.loads(staged.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    path, = guard["guardFailures"]
    before, after = guard["guardFailures"][path]
    assert path.endswith("🧿️ui-engine-tests/🧰️surface-fixtures/🦀️.rs") and manifest["bases"][path] == before
    assert (before, after) == ("ca0baa5dbc3770e5464f99c40266f5f44d7f550c8f11495cab93650749c28581",
                               "12125dd0f9ee61d0fd861826f7586e407b4a67da78ea486d3e1eafcefd9ed718")
    peer = capture.read("peer/" + after)
    assert digest(peer) == after
    entries = {name: staged.read(name) for name in staged.namelist() if name.startswith("tree/")}
    assert all(digest(entries["tree/" + path]) == h for path,h in manifest["outputs"].items())

old = b"&mut hosts, cx));"
new = b"&mut hosts, None, cx));"
assert peer.count(old) == 1
fixture = entries["tree/" + path]
assert fixture.count(new) == 1
entries["tree/" + path] = peer.replace(old, new)
manifest["bases"][path] = after
manifest["outputs"][path] = digest(entries["tree/" + path])
manifest.update(id=destination, parent=dict(id=source, sha256=parent))
entries["stage.json"] = json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode()
with ZipFile(generated / (destination + ".zip"), "x") as output:
    for name, data in sorted(entries.items()):
        output.writestr(ZipInfo(name), data, compress_type=ZIP_DEFLATED)
print(destination, digest((generated / (destination + ".zip")).read_bytes()))
