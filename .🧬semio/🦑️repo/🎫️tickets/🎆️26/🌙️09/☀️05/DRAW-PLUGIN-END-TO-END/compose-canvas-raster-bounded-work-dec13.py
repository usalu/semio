"""📦 Combine verified marker and initialization bounds with measured entropy Work."""
from hashlib import sha256
import json
from pathlib import Path
import runpy
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-bounded-work-dec13"
packed = generated / "wgpu-mounted-canvas-raster-entropy-work-dec13.zip"
reference = generated / "wgpu-mounted-canvas-raster-jpeg-admitted-dec13.zip"
expected_parent = "26b0a3ffa9b0b691670d876d6e2068990471453b65bf246dc044122c6e05247a"
expected_reference = "2cea99c1ee868c2a93cd5790f76611f1c8265228e093b5c66e07bb282f6d7b56"
overlay = (ticket / "jpeg-bounded-headers-dec13.guarded.patch").read_bytes()
apply = runpy.run_path(str(ticket / "compose-canvas-raster-jpeg-credit-dec13.py"))["apply_exact"]

def digest(data):
    return sha256(data).hexdigest()

assert digest(packed.read_bytes()) == expected_parent and digest(reference.read_bytes()) == expected_reference
assert digest(overlay) == "5ac11a11be7aa2108eed1af6765cac2458da8fc9f7172cfa4fe95b57c49773ad"
with ZipFile(packed) as source, ZipFile(reference) as before:
    manifest = json.loads(source.read("stage.json"))
    path, = (part for part in manifest["outputs"] if part.endswith("📸️jpeg/📥️decode/🦀️.rs"))
    previous = source.read("tree/" + path)
    original = before.read("tree/" + path)
    assert digest(previous) == manifest["outputs"][path] == "49bb6162650c81b0e9ab981f8bd125dd0bf9aa8da0f1c5a8326cb3e028a96dcc"
    assert digest(original) == "4c1e8211d3e63f9f3441292eb58eb1995e3c0cba93002a00f3a618d605ff8245"
    old_path, new_path, hunks = overlay.decode().split("\n", 2)
    assert old_path == "--- " + path and new_path == "+++ " + path
    normalized = "--- peer/jpeg-decoder.rs\n+++ peer/jpeg-decoder.rs\n" + hunks
    assert digest(apply(original.decode(), normalized).encode()) == "4d655e68dc3a700acb0ec007fcc1bcdb659c589fe266560439ffa618e4d58aed"
    updated = apply(previous.decode(), normalized).encode()
    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": expected_parent}}
    final["outputs"] = {**manifest["outputs"], path: digest(updated)}
    result = generated / f"{name}.zip"
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, expected in sorted(final["outputs"].items()):
            value = updated if part == path else source.read("tree/" + part)
            assert digest(value) == expected
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
print(name, digest(result.read_bytes()), digest(updated))
