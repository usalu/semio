"""📦 Integrate the reconciled peer decoder error receipt overlay."""
from hashlib import sha256
import json
from pathlib import Path
import runpy
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-jpeg-receipts-dec13"
parent = "wgpu-mounted-canvas-raster-jpeg-work-dec13"
packed = generated / f"{parent}.zip"
parent_hash = "830cf1c0708a085e90df01c02552998925bec6a2e856491c49b7b5645ab0caa7"
peer_hash = "7688a9e9459de6e71cf3c921a8ff13c811e4e56de736e9fcd0002708ed2981b5"
work_hash = "bbaf4006f4cfd450f30d8f3ac77fe0c92457a03ae4ca96f55ea9e33f584793e7"
receipt_hash = "09cdb401f4cd4105e1147d2bc3b7c2ee4b6b488a5aff29be992f9a5b776f38e1"
work_patch_hash = "eac32ed667e8341c165a2c287ff168e68b54ffc3e186f806c6d544435463749c"
receipt_patch_hash = "77371c683893b08da23f288994d3053e7089585e10c23940957858da64218b7d"

def sha(value):
    return sha256(value).hexdigest()

def batch_advance_block(code):
    signature = " pub fn advance(&mut self,effect:"
    start = code.rfind("\n ///",0,code.index(signature))+1
    end = code.index("\n pub fn cancel(&mut self)",start)
    return code[start:end]

def preserve_batch(typed, legacy):
    old = batch_advance_block(typed)
    assert typed.count(old)==1
    return typed.replace(old,batch_advance_block(legacy),1)

scope = runpy.run_path(str(ticket / "compose-canvas-raster-jpeg-credit-dec13.py"))
apply = scope["apply_exact"]
assert sha(packed.read_bytes()) == parent_hash
work_patch = (ticket/"jpeg-peer-work-dec13.guarded.patch").read_bytes()
receipt_patch = (ticket/"jpeg-peer-receipts-on-work-dec13.guarded.patch").read_bytes()
assert sha(work_patch) == work_patch_hash and sha(receipt_patch) == receipt_patch_hash

with ZipFile(packed) as source, ZipFile(generated/"wgpu-mounted-canvas-raster-workspace-credit-r2-dec13-jpeg-dependency-dependencies-peer.zip") as capture:
    manifest=json.loads(source.read("stage.json"))
    guard=json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]
    decoder, = (path for path in manifest["outputs"] if path.endswith("🔲️pixels/📸️jpeg/📥️decode/🦀️.rs"))
    assert manifest["bases"][decoder] == guard["effective"][decoder]["sha256"] == peer_hash
    original = capture.read("peer/"+peer_hash)
    parent_decoder = source.read("tree/"+decoder)
    assert sha(original) == peer_hash and sha(parent_decoder) == manifest["outputs"][decoder]
    draft = apply(original.decode(),work_patch.decode())
    assert sha(draft.encode()) == work_hash
    assert preserve_batch(draft,parent_decoder.decode()).encode() == parent_decoder
    updated = apply(draft,receipt_patch.decode())
    assert sha(updated.encode()) == receipt_hash
    result_decoder = preserve_batch(updated,parent_decoder.decode()).encode()
    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": parent_hash}}
    final["outputs"] = {**manifest["outputs"],decoder:sha(result_decoder)}
    final["jpeg_receipt_patch"] = {"name":"jpeg-peer-receipts-on-work-dec13.guarded.patch","sha256":receipt_patch_hash}
    result = generated / f"{name}.zip"
    with ZipFile(result,"x") as archive:
        archive.writestr(ZipInfo("stage.json"),json.dumps(final,ensure_ascii=False,sort_keys=True).encode(),compress_type=ZIP_DEFLATED)
        for part,digest in sorted(final["outputs"].items()):
            value = result_decoder if part == decoder else source.read("tree/"+part)
            assert sha(value) == digest
            archive.writestr(ZipInfo("tree/"+part),value,compress_type=ZIP_DEFLATED)
print(name,sha(result.read_bytes()))
