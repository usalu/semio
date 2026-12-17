"""📦 Integrate mounted suppression and conversion-local discard."""
from hashlib import sha256
import json
from pathlib import Path
import runpy
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-content-discard-dec13"
packed = generated / "wgpu-mounted-canvas-raster-suppression-r3-dec13.zip"
expected_parent = "efd128ab1c7f6a87d85d33c8ee637827bf65a5b75434eafa83c2beb23d0ed269"
patches = (
    ("canvas-content-discard-dec13.guarded.patch", "f3eadbd295d2bbb218d61ada22584648132aa4763ec0dbeab145025172942b3c", "ed8e6b084784f34806fa93fb9fa20c86d4cc75ff503c882cf92101873aa801a3", "9ad3570ffbf93218c7e432f22830e49afaa444511d5739155ebc3d317ac77653"),
    ("canvas-mounted-raster-suppression-dec13.guarded.patch", "84e150ff5771ac8caa53eaf76b06afc2ea5c30ddfc098549ad14d50de6f6ac63", "f82e9ea18f80fab11c1fa1735cd756af0395dabd87bd5c81e8c7fb7244b802eb", "89774dc6c25d03c09db4f6f28a4beefe818b514f6ed3e86a98b5a2f9cc252a8a"),
)
apply = runpy.run_path(str(ticket / "compose-canvas-raster-jpeg-credit-dec13.py"))["apply_exact"]

def digest(data):
    return sha256(data).hexdigest()

assert digest(packed.read_bytes()) == expected_parent
with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    changes = {}
    for patch, patch_guard, old_guard, new_guard in patches:
        data = (ticket / patch).read_bytes()
        assert digest(data) == patch_guard
        old_path, new_path, hunks = data.decode().split("\n", 2)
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
