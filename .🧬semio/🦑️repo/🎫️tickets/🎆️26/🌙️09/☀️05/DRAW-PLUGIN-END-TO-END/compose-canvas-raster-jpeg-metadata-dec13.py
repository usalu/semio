"""📦 Integrate the bounded JPEG metadata quote overlay while retaining the legacy batch."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import runpy
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

parser = argparse.ArgumentParser()
parser.add_argument("patch", type=Path)
parser.add_argument("patch_hash")
parser.add_argument("updated_peer_hash")
arguments = parser.parse_args()
name = "wgpu-mounted-canvas-raster-jpeg-metadata-dec13"
ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
packed = generated / "wgpu-mounted-canvas-raster-jpeg-receipts-dec13.zip"
capture_path = generated / "wgpu-mounted-canvas-raster-jpeg-receipts-dec13-final-dependencies-peer.zip"
parent_hash = "d5beca436e5c683eadaf3e6ed6943786becf9e319aea57d8acdb97a5c4d924a3"
peer_hash = "7688a9e9459de6e71cf3c921a8ff13c811e4e56de736e9fcd0002708ed2981b5"
overlays = (
    ("jpeg-peer-work-dec13.guarded.patch", "eac32ed667e8341c165a2c287ff168e68b54ffc3e186f806c6d544435463749c", "bbaf4006f4cfd450f30d8f3ac77fe0c92457a03ae4ca96f55ea9e33f584793e7"),
    ("jpeg-peer-receipts-on-work-dec13.guarded.patch", "77371c683893b08da23f288994d3053e7089585e10c23940957858da64218b7d", "09cdb401f4cd4105e1147d2bc3b7c2ee4b6b488a5aff29be992f9a5b776f38e1"),
)
apply = runpy.run_path(str(ticket / "compose-canvas-raster-jpeg-credit-dec13.py"))["apply_exact"]

def digest(value):
    return sha256(value).hexdigest()

def batch(code):
    signature = " pub fn advance(&mut self,effect:"
    start = code.rfind("\n ///", 0, code.index(signature)) + 1
    end = code.index("\n pub fn cancel(&mut self)", start)
    return code[start:end]

def update(code, patch, expected_patch_hash, expected_updated_hash):
    value = patch.read_bytes()
    assert digest(value) == expected_patch_hash
    updated = apply(code, value.decode())
    assert digest(updated.encode()) == expected_updated_hash
    return updated

assert digest(packed.read_bytes()) == parent_hash
with ZipFile(packed) as source, ZipFile(capture_path) as capture:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]
    decoder, = (part for part in manifest["outputs"] if part.endswith("🔲️pixels/📸️jpeg/📥️decode/🦀️.rs"))
    assert manifest["bases"][decoder] == guard["effective"][decoder]["sha256"] == peer_hash
    raw = capture.read("peer/" + peer_hash)
    parent_decoder = source.read("tree/" + decoder)
    assert digest(raw) == peer_hash and digest(parent_decoder) == manifest["outputs"][decoder]
    draft = raw.decode()
    for patch, patch_hash, expected in overlays:
        draft = update(draft, ticket / patch, patch_hash, expected)
    parent_batch = batch(parent_decoder.decode())
    assert draft.replace(batch(draft), parent_batch, 1).encode() == parent_decoder
    updated = update(draft, arguments.patch, arguments.patch_hash, arguments.updated_peer_hash)
    result_decoder = updated.replace(batch(updated), parent_batch, 1).encode()
    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": parent_hash}}
    final["outputs"] = {**manifest["outputs"], decoder: digest(result_decoder)}
    final["jpeg_metadata_patch"] = {"name": arguments.patch.name, "sha256": arguments.patch_hash}
    result = generated / f"{name}.zip"
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, expected in sorted(final["outputs"].items()):
            value = result_decoder if part == decoder else source.read("tree/" + part)
            assert digest(value) == expected
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
print(name, digest(result.read_bytes()))
