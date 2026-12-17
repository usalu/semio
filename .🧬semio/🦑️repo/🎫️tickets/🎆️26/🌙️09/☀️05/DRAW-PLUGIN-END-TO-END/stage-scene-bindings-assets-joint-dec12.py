#!/usr/bin/env python3
"""🧩 Compose disjoint peer-reconciled binding and raster owners."""
from hashlib import sha256
from json import dumps, loads
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root = Path(__file__).parent / "🗑️generated"
inputs = {"draw-artboard-paired-lane-dec12.zip":"3250bda6d26fee13570b08a433d0a843f0781c4d1cf58aacc01293ba8e36476d", "draw-scene-binding-turn-peer-test-dec12.zip":"b8159b254ee1b33d1035c2aa0149c8353cf7b2641558fdc9d87a4c52bbc939a7", "draw-candidate-assets-peer-funded-dec12.zip":"c36d06f0acced6566c97f6d3b0c42963dc290497d7794fcbb7a74b99b8e31011"}
archives = []
for name,digest in inputs.items():
    file = root/name
    assert sha256(file.read_bytes()).hexdigest() == digest
    with ZipFile(file) as z: archives.append({path:z.read(path) for path in z.namelist()})
base, binding, assets = archives
assert set(base)==set(binding)==set(assets)
changed = {key for key in base if key.startswith("tree/") and base[key] != assets[key]}
assert len(changed)==2 and all(any(token in key for token in ("candidate-assets/", "candidate-raster/")) for key in changed)
assert all(binding[key]==base[key] for key in changed)
manifest = loads(binding["stage.json"]); asset_manifest = loads(assets["stage.json"])
for key in changed:
    binding[key] = assets[key]
    path = key.removeprefix("tree/")
    assert asset_manifest["bases"][path] is not None
    manifest["bases"][path] = asset_manifest["bases"][path]
manifest["id"] = "draw-scene-bindings-assets-joint-test-dec12"
manifest["title"] = "Bind and Fund Viewer Raster Sources"
binding["stage.json"] = dumps(manifest,ensure_ascii=False).encode()
target = root / "draw-scene-bindings-assets-joint-test-dec12.zip"
with ZipFile(target,"x") as z:
    for path,body in binding.items(): z.writestr(ZipInfo(path),body,compress_type=ZIP_DEFLATED)
print(sha256(target.read_bytes()).hexdigest())
