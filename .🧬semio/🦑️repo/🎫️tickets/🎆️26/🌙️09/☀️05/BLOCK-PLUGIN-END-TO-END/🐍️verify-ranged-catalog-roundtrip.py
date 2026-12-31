"""🎒 Verify the current ranged ZIP writer and picker with a retained exact BRep GLB."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess
from struct import pack, unpack_from
from sys import argv
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
mesh = generated / "large-brep-forest.glb"
carrier = generated / "large-brep-forest.sbrep"
law = json.loads((ticket / "🔣️large-brep-source.json").read_text())
assert sha256(carrier.read_bytes()).hexdigest() == law["carrierSha256"]
tool = ["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "🧪️browser-retained-catalog.ts")]

with TemporaryDirectory(dir=generated) as name:
    directory = Path(name)
    if "--compose-preview" in argv:
        original_glb = mesh.read_bytes()
        json_size, = unpack_from("<I", original_glb, 12)
        document = json.loads(original_glb[20:20 + json_size])
        binary_start = 28 + json_size
        attachment = document.pop("extensions")["SEMIO_brep"]["bufferView"]
        assert document.pop("extensionsUsed") == ["SEMIO_brep"]
        assert attachment == len(document["bufferViews"]) - 1
        view = document["bufferViews"].pop()
        source_start = view["byteOffset"]
        assert original_glb[binary_start + source_start:binary_start + source_start + view["byteLength"]] == carrier.read_bytes()
        geometry = original_glb[binary_start:binary_start + source_start]
        assert len(geometry) % 4 == 0
        document["buffers"][0]["byteLength"] = len(geometry)
        metadata = json.dumps(document, separators=(",", ":"), ensure_ascii=False).encode()
        metadata += b" " * (-len(metadata) % 4)
        preview = directory / "preview.glb"
        preview.write_bytes(pack("<5I", 0x46546C67, 2, 28 + len(metadata) + len(geometry), len(metadata), 0x4E4F534A)
                            + metadata + pack("<2I", len(geometry), 0x004E4942) + geometry)
        mesh = directory / "composed.glb"
        subprocess.run([*tool, "--compose-preview", str(preview), str(carrier), str(mesh)], check=True)
        composed = mesh.read_bytes()
        json_size, = unpack_from("<I", composed, 12)
        doc = json.loads(composed[20:20 + json_size])
        binary_start = 28 + json_size
        view = doc["bufferViews"][doc["extensions"]["SEMIO_brep"]["bufferView"]]
        actual = composed[binary_start:binary_start + len(geometry)]
        if actual != geometry:
            first = next((index for index, (left, right) in enumerate(zip(geometry, actual)) if left != right), None)
            raise AssertionError(("preview-geometry-mismatch", first, len(actual), len(geometry), len(composed), binary_start,
                                  geometry[:48].hex(), actual[:48].hex(), view))
        assert view["byteOffset"] == len(geometry)
        assert composed[binary_start + view["byteOffset"]:binary_start + view["byteOffset"] + view["byteLength"]] == carrier.read_bytes()
    url = subprocess.run([*tool, "--reference", str(mesh)], stdout=subprocess.PIPE, check=True, text=True).stdout.strip()
    assert url.startswith("semio-blob:") and url.endswith(f":{mesh.stat().st_size}b")
    plan = directory / "plan.json"
    archive = directory / "catalog.zip"
    manifest = json.dumps({"schema": "block5d.catalog.geometry.v2", "origin": "forest", "representations": [{"url": "semio-catalog:meshes/0.glb"}]}, separators=(",", ":"))
    plan.write_text(json.dumps({"version": 1, "revision": "b" * 64, "entries": [
        {"path": "catalog.json", "text": manifest}, {"path": "meshes/0.glb", "reference": url},
    ]}))
    subprocess.run([*tool, str(plan), str(mesh), str(archive), "--roundtrip"], check=True)
    with ZipFile(archive) as zip_file:
        assert zip_file.testzip() is None
        assert zip_file.namelist() == ["catalog.json", "meshes/0.glb"]
        assert zip_file.read("catalog.json") == manifest.encode()
        exact = zip_file.read("meshes/0.glb")
        assert exact == mesh.read_bytes()
        assert all(entry.flag_bits & 8 for entry in zip_file.infolist())
        assert carrier.read_bytes() in exact
    print(json.dumps({"zipCrc": "verified", "carrierSha256": law["carrierSha256"], "meshSha256": sha256(exact).hexdigest()}))
