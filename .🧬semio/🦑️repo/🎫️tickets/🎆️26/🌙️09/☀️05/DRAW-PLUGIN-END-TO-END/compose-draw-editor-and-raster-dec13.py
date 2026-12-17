"""📦 Converge guarded retained Editor and mounted raster stages."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-draw-editor-and-raster-dec13"
raster_path = generated / "wgpu-mounted-canvas-raster-centered-dec13.zip"
editor_path = generated / "draw-editor-transform-gesture-owner-dec13.zip"
raster_guard = "8eedb7ceef6feacb50a9f2ea852defeb14803fd37f41f0454471cdb9841503a9"
editor_guard = "578e874ddb80247cea5743fcf90279af9d0a28bd31eedd211a52ae0005dbec6b"

def digest(data):
    return sha256(data).hexdigest()

assert digest(raster_path.read_bytes()) == raster_guard
assert digest(editor_path.read_bytes()) == editor_guard

with ZipFile(raster_path) as raster, ZipFile(editor_path) as editor:
    raster_manifest = json.loads(raster.read("stage.json"))
    editor_manifest = json.loads(editor.read("stage.json"))
    raster_bases, editor_bases = raster_manifest["bases"], editor_manifest["bases"]
    overlap, = raster_bases.keys() & editor_bases.keys()
    assert overlap.endswith("🔷️shape-fills-and-render/🦀️.rs") and raster_bases[overlap] == editor_bases[overlap]
    assert not raster_manifest.get("deletes") and not editor_manifest.get("deletes")
    bases = {**editor_bases, **raster_bases}
    outputs = {}
    files = {}
    for part in sorted(bases):
        owner = raster if part in raster_bases else editor
        data = owner.read("tree/" + part)
        expected = raster_manifest["outputs"][part] if owner is raster else editor_manifest["outputs"][part]
        assert digest(data) == expected
        outputs[part] = expected
        files[part] = data
    final = {
        **raster_manifest,
        "id": name,
        "parents": [{"name": raster_path.name, "sha256": raster_guard}, {"name": editor_path.name, "sha256": editor_guard}],
        "bases": bases,
        "outputs": outputs,
        "overlap": {overlap: "Raster stage retains the centralized frame validator and grouped painter"},
    }
    final.pop("parent", None)
    destination = generated / f"{name}.zip"
    with ZipFile(destination, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, data in files.items():
            archive.writestr(ZipInfo("tree/" + part), data, compress_type=ZIP_DEFLATED)
print(name, digest(destination.read_bytes()), len(bases))
