"""📦 Combine the verified export batch and cold queue corrections."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from runpy import run_path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-draw-export-output-funded-dec13"
packed = generated / "wgpu-mounted-draw-export-output-batch-dec13.zip"
peer_path = generated / "wgpu-mounted-draw-editor-and-raster-dec13-export-queue-dependencies-peer.zip"
patch_file = ticket / "draw-output-cold-page-composed-dec13.patch"
apply_exact = run_path(str(ticket / "compose-canvas-raster-jpeg-credit-dec13.py"))["apply_exact"]

def digest(value):
    return sha256(value).hexdigest()

assert digest(packed.read_bytes()) == "de140bd5b5b41a9a9279e259cbbd39806b7138e0957a64b397d3e4c8bef53645"
patch_bytes = patch_file.read_bytes()
assert digest(patch_bytes) == "fcd11f3332d4c010f55f8a58ac9dfbb7538a3d3cb5d08630ad12d31c0f6f1b29"
expected = {
    "09c0d3a673b810142d4ed13dad75499aa45517bd450b12084879a60fb2dd775c": "c1a33d702eb79066a46e628f038ca958bb43ab9c471d613c3b8ee80d71e17f86",
    "650aed2f40d880231d6640a80a0c2194e3ee7d09efccbd2afc793954612efff5": "843d258a8046501881ce00eb76f3bd2a214c6bac44bf20669c14e0279ee27dcd",
    "de7c49a6555d3f4fc7c59e81ef7f460fb7852b32a4e8b00273d489bdd965a5b1": "4992a217732a89f555bf6caacf939b5d22b91bbf961806b88d9baa826991ec71",
}
records = patch_bytes.decode().splitlines(keepends=True)
offsets = [index for index, line in enumerate(records) if line.startswith("--- a/")] + [len(records)]
with ZipFile(packed) as source, ZipFile(peer_path) as peer:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"]
    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": digest(packed.read_bytes())}}
    staged = {}
    unified = []
    for start, stop in zip(offsets[:-1], offsets[1:], strict=True):
        path = records[start].removeprefix("--- a/").rstrip("\n")
        assert records[start + 1] == "+++ b/" + path + "\n"
        previous_hash = guard["effective"][path]["sha256"]
        previous = peer.read("peer/" + previous_hash)
        assert digest(previous) == previous_hash
        normalized = "--- peer/jpeg-decoder.rs\n+++ peer/jpeg-decoder.rs\n" + "".join(records[start + 2:stop])
        cold = apply_exact(previous.decode(), normalized)
        assert digest(cold.encode()) == expected.pop(previous_hash)
        if path in manifest["outputs"]:
            assert manifest["bases"][path] == previous_hash
            before_batch = previous.decode()
            after_batch = source.read("tree/" + path).decode()
            original = before_batch[before_batch.index(" fn output_demands("):before_batch.index(" fn advance_output(")]
            funded = cold[cold.index(" fn output_demands("):cold.index(" fn advance_output(")]
            assert after_batch.count(original) == 1
            cold = after_batch.replace(original, funded, 1)
        final["bases"][path] = previous_hash
        staged[path] = cold.encode()
        final["outputs"][path] = digest(staged[path])
        unified += difflib.unified_diff(previous.decode().splitlines(keepends=True), cold.splitlines(keepends=True), "a/" + path, "b/" + path)
        print(previous_hash, final["outputs"][path], path)
    assert not expected
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(final["outputs"].items()):
            value = staged[part] if part in staged else source.read("tree/" + part)
            assert digest(value) == checksum
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
    with (ticket / "draw-export-output-funded-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
        patch.writelines(unified)
print(digest(result.read_bytes()), len(final["outputs"]))
