"""📦 Integrate mounted suppression and conversion-local discard."""
from hashlib import sha256
import json
from pathlib import Path
import runpy
import re
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-malformed-dec13"
packed = generated / "wgpu-mounted-canvas-raster-content-discard-dec13.zip"
expected_parent = "2c4a86d5ff4eb52caa681f1f26c8b8a16f611858645a1bbb5ca57428021dcf85"
patches = (
 ("bd3bf183", "5bb0a8d8df02bbf2c4a4c0a5ee15ae5227345037f2b6708077b15705ae328ea8"),
 ("ff7f8df8", "4c1e8211d3e63f9f3441292eb58eb1995e3c0cba93002a00f3a618d605ff8245"),
 ("519877db", "ca198028c8347d7821c305e2b06006fbbf0153ce5b95701db13798d212bf8bfa"),
 ("9ad3570f", "558cb15998866a40a8d52d9cf69b97dc9ffe6a5eb06cb31919e4e7f8d3ef3498"),
 ("d1f398ef", "790ae768943c8e2d741e592a9b6d24508441d7026b24d53a62bccf79c9af8b14"),
)
apply = runpy.run_path(str(ticket / "compose-canvas-raster-jpeg-credit-dec13.py"))["apply_exact"]

def digest(data):
    return sha256(data).hexdigest()

assert digest(packed.read_bytes()) == expected_parent
with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    changes = {}
    patch = (ticket / "canvas-malformed-on-discard-dec13.guarded.patch").read_bytes()
    assert digest(patch) == "1fe17d1b3da5f8a5fca6d1ca3c1b20cc39a3838b4d03eaf4c08d630be458af07"
    preamble, *parts = re.split(r"(?m)(?=^--- )", patch.decode())
    assert not preamble and len(parts) == len(patches)
    for data, (old_guard, new_guard) in zip(parts, patches, strict=True):
        old_path, new_path, hunks = data.split("\n", 2)
        path = old_path.removeprefix("--- ").removeprefix("a/")
        assert path == new_path.removeprefix("+++ ").removeprefix("b/")
        previous = source.read("tree/" + path)
        assert digest(previous) == manifest["outputs"][path] and digest(previous).startswith(old_guard)
        updated = apply(previous.decode(), "--- peer/jpeg-decoder.rs\n+++ peer/jpeg-decoder.rs\n" + hunks).encode()
        assert digest(updated) == new_guard
        changes[path] = updated

    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": expected_parent}}
    final["outputs"] = {**manifest["outputs"], **{path: digest(data) for path, data in changes.items()}}
    result = generated / f"{name}.zip"
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, expected in sorted(final["outputs"].items()):
            value = changes[part] if part in changes else source.read("tree/" + part)
            assert digest(value) == expected
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
print(name, digest(result.read_bytes()))
