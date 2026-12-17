"""📦 Integrate typed malformed binary source and PNG chunk errors."""
from hashlib import sha256
import json
from pathlib import Path
import runpy
import re
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-binary-content-dec13"
packed = generated / "wgpu-mounted-canvas-raster-jpeg-admitted-dec13.zip"
expected_parent = "2cea99c1ee868c2a93cd5790f76611f1c8265228e093b5c66e07bb282f6d7b56"
patches = (
 ("008661fbab3c2bcf54190283658d58bb22a611085c95e35c8f35ea0a6bf8fb57", "25d06ae3a65a3713be7e7aebe7e1704e2d2db5411725737ed7764b7831cdb783"),
 ("ca198028c8347d7821c305e2b06006fbbf0153ce5b95701db13798d212bf8bfa", "0f18a86622bfb2b17586143e261d19374cb0acf43d2793295e427e6b2be88d1e"),
 ("5bb0a8d8df02bbf2c4a4c0a5ee15ae5227345037f2b6708077b15705ae328ea8", "a2046ed7d1eddc0fa4ecee197570cf87138a1c3025f14649ca16c09b2ddadc5a"),
)
apply = runpy.run_path(str(ticket / "compose-canvas-raster-jpeg-credit-dec13.py"))["apply_exact"]

def digest(data):
    return sha256(data).hexdigest()

assert digest(packed.read_bytes()) == expected_parent
with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    changes = {}
    patch = (ticket / "canvas-binary-content-dec13.guarded.patch").read_bytes()
    assert digest(patch) == "1426432ba1e44d62d6c01baa02157cd5579fdaeedf41fd5a0d34bf9a49e0f4af"
    preamble, *parts = re.split(r"(?m)(?=^--- )", patch.decode())
    assert not preamble and len(parts) == len(patches)
    for data, (old_guard, new_guard) in zip(parts, patches, strict=True):
        old_path, new_path, hunks = data.split("\n", 2)
        path = old_path.removeprefix("--- ").removeprefix("a/")
        assert path == new_path.removeprefix("+++ ").removeprefix("b/")
        previous = source.read("tree/" + path)
        assert digest(previous) == manifest["outputs"][path] == old_guard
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
