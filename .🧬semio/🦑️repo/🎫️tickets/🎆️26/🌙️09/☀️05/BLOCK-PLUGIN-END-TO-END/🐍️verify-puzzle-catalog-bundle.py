"""🎒️ Checks the portable Puzzle catalog contract with Python ZIP and binary GLB tools."""

from base64 import b64encode, b64decode
from io import BytesIO
import json
from pathlib import Path
import re
import struct
from zipfile import ZIP_STORED, ZipFile

ROOT = Path("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d")
contract = json.loads((ROOT / "🎒️bundle/🔣️.json").read_bytes())
fixture = json.loads((ROOT / "🧪️tests/🔣️catalog-geometry.json").read_bytes())
law = fixture["bundle"]
asset = law["representations"][0]
vertices = law["mesh"]["vertices"]
positions = struct.pack("<9f", *vertices)
gltf = {
    "asset": {"version": "2.0"},
    "scene": 0,
    "scenes": [{"nodes": [0]}],
    "nodes": [{"mesh": 0}],
    "meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
    "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3,
                   "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 0]}],
    "bufferViews": [{"buffer": 0, "byteLength": len(positions), "target": 34962}],
    "buffers": [{"byteLength": len(positions)}],
    "extras": {"padding": "x" * law["mesh"]["paddingBytes"]},
}
text = json.dumps(gltf, separators=(",", ":")).encode()
text += b" " * (-len(text) % 4)
mesh = struct.pack("<4sII", b"glTF", 2, 28 + len(text) + len(positions))
mesh += struct.pack("<I4s", len(text), b"JSON") + text
mesh += struct.pack("<I4s", len(positions), b"BIN\0") + positions
catalog = fixture["wire"]
catalog["representations"][asset["index"]]["url"] = asset["reference"]
manifest = json.dumps(catalog, ensure_ascii=False, separators=(",", ":")).encode()
assert len(mesh) > contract["manifest"]["maximumUtf8Bytes"] > len(manifest)
assert len(mesh) <= contract["asset"]["maximumBytes"]
assert law["filename"].endswith(contract["filenameSuffix"])
assert re.fullmatch(contract["asset"]["memberPattern"], asset["member"])
archive = BytesIO()
with ZipFile(archive, "w", compression=ZIP_STORED) as output:
    output.writestr(law["manifestMember"], manifest)
    output.writestr(asset["member"], mesh)
assert archive.getbuffer().nbytes <= contract["maximumArchiveBytes"]
with ZipFile(archive) as source:
    assert source.testzip() is None
    assert source.namelist() == [law["manifestMember"], asset["member"]]
    published = json.loads(source.read(law["manifestMember"]))
    binding = published["representations"][asset["index"]]["url"]
    restored_mesh = source.read(binding.removeprefix(contract["asset"]["referencePrefix"]))
    assert restored_mesh == mesh
    assert published["representations"][0]["url"] is None
    assert struct.unpack_from("<4sII", restored_mesh) == (b"glTF", 2, len(mesh))
    assert struct.unpack("<9f", restored_mesh[-len(positions):]) == tuple(vertices)
print(f"ZIP round-trip preserved a {len(mesh)}-byte GLB with a {len(manifest)}-byte catalog")

for case in law["attachmentBindings"]:
    slot = case["reference"]
    case_catalog = json.loads(manifest)
    case_catalog["representations"][1]["url"] = f"semio-catalog:meshes/{slot}.glb"
    case_zip = BytesIO()
    with ZipFile(case_zip, "w", compression=ZIP_STORED) as output:
        output.writestr(law["manifestMember"], json.dumps(case_catalog))
        for member in case["members"]:
            output.writestr(f"meshes/{member}.glb", mesh)
    with ZipFile(case_zip) as source:
        target = json.loads(source.read(law["manifestMember"]))["representations"][1]["url"]
        target = target.removeprefix(contract["asset"]["referencePrefix"])
        if target != "meshes/1.glb":
            result = "misplaced-catalog-asset-reference"
        elif target not in source.namelist():
            result = "missing-catalog-asset"
        elif set(source.namelist()) != {law["manifestMember"], target}:
            result = "unreferenced-catalog-asset"
        else:
            local_url = b"data:model/gltf-binary;base64," + b64encode(source.read(target))
            assert b64decode(local_url.partition(b",")[2], validate=True) == mesh
            result = None
        assert result == case["error"], (case, result)
print("ZIP attachment binding and Base64 round-trip matched all four shared cases")
