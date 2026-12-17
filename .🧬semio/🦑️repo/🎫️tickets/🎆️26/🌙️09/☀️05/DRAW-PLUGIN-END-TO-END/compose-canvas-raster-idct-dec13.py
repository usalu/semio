"""📦 Integrate the verified JPEG inverse transform basis."""
from hashlib import sha256
import json
from pathlib import Path
import runpy
import re
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-idct-dec13"
packed = generated / "wgpu-mounted-canvas-raster-residency-dec13.zip"
expected_parent = "587e75dc687631689dc301e59203dca64a27f5013ed128fa29999345bf8c86f6"
patches = (
 ("4c1e8211d3e63f9f3441292eb58eb1995e3c0cba93002a00f3a618d605ff8245", "bdd64a463d77d14e7e8a82a0a427a45bc56a3efc793a7f496658f23ed85fe696"),
)
apply = runpy.run_path(str(ticket / "compose-canvas-raster-jpeg-credit-dec13.py"))["apply_exact"]

def digest(data):
    return sha256(data).hexdigest()

assert digest(packed.read_bytes()) == expected_parent
with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    changes = {}
    patch = (ticket / "jpeg-idct-basis-dec13.guarded.patch").read_bytes()
    assert digest(patch) == "da75ddb76d8ea614ed1dca167b9048f8670cac713582f3313ddae15217f4384c"
    preamble, *parts = re.split(r"(?m)(?=^--- )", patch.decode())
    assert not preamble and len(parts) == len(patches)
    for data, (old_guard, new_guard) in zip(parts, patches, strict=True):
        old_path, new_path, hunks = data.split("\n", 2)
        path = old_path.removeprefix("--- a/").removeprefix("a/")
        assert path == new_path.removeprefix("+++ b/").removeprefix("b/")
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
