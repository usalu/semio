"""📦 Add the tested queue regression to the guarded Draw export stage."""
from hashlib import sha256
import json
from pathlib import Path
from runpy import run_path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-draw-export-output-regression-dec13"
packed = generated / "wgpu-mounted-draw-export-output-funded-dec13.zip"
capture = generated / "wgpu-mounted-draw-export-output-funded-dec13-queue-tests-dependencies-peer.zip"
patch_file = ticket / "draw-output-cold-page-native-tests-dec13.patch"
baseline = "d37c9852876617b7d16ad2503a409a0ca39d070fbf1fa3ca200d367cd437ccba"
apply_exact = run_path(str(ticket / "compose-canvas-raster-jpeg-credit-dec13.py"))["apply_exact"]

def digest(value):
    return sha256(value).hexdigest()

parent_hash = digest(packed.read_bytes())
assert parent_hash == "20058253e8db4a4281bd3c518ab18c19a27236362f7b23b064e4564eae0fa26f"
patch = patch_file.read_bytes()
assert digest(patch) == "b28452e8811337859ce718139caf00a5854bdf3e79e915a325358b628cb5b38e"
headers, after, edits = patch.decode().split("\n", 2)
path = headers.removeprefix("--- a/")
assert after == "+++ b/" + path
normalized = "--- peer/jpeg-decoder.rs\n+++ peer/jpeg-decoder.rs\n" + edits
with ZipFile(packed) as source, ZipFile(capture) as peer:
    final = json.loads(source.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"] and guard["effective"][path]["sha256"] == baseline
    old = peer.read("peer/" + baseline)
    assert digest(old) == baseline and path not in final["outputs"]
    candidate = apply_exact(old.decode(), normalized).encode()
    final["id"] = name
    final["parent"] = {"name": packed.name, "sha256": parent_hash}
    final["bases"][path] = baseline
    final["outputs"][path] = digest(candidate)
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(final["outputs"].items()):
            value = candidate if part == path else source.read("tree/" + part)
            assert digest(value) == checksum
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
print(digest(result.read_bytes()), len(final["outputs"]), digest(candidate))
