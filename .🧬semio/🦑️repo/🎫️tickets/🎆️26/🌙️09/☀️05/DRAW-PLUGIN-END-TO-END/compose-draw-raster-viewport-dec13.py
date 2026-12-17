"""📦 Compose independently guarded viewport encoding and frame authority changes."""
from hashlib import sha256
import json
from pathlib import Path
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = sys.argv[3] if len(sys.argv) > 3 else "wgpu-mounted-canvas-raster-viewport-authority-dec13"
common_name = "wgpu-mounted-canvas-empty-raster-scissor-dec13"
render_name = "wgpu-mounted-canvas-raster-viewport-dec13"
metadata_name = sys.argv[1]
digests = {
    common_name: "5a107254c5240a855ad6ea29a1064707cdef5cf88da47804618a1467f3b45780",
    render_name: "05a18a1109c6457518b901e8903605576b97e068251078e7ab1b5a5b46a2f8c8",
    metadata_name: sys.argv[2],
}

def sha(data):
    return sha256(data).hexdigest()

def verified_zip(label):
    path = generated / f"{label}.zip"
    assert sha(path.read_bytes()) == digests[label], label
    return ZipFile(path)

def manifest(source):
    data = json.loads(source.read("stage.json"))
    for path, digest in data["outputs"].items():
        assert sha(source.read("tree/" + path)) == digest,path
    return data

with verified_zip(common_name) as common, verified_zip(render_name) as render, verified_zip(metadata_name) as metadata:
    base, gpu, viewport = map(manifest, (common, render, metadata))
    assert base["bases"] == viewport["bases"]
    assert set(base["bases"]) <= set(gpu["bases"])
    assert all(gpu["bases"][p] == h for p, h in base["bases"].items())
    assert set(viewport["outputs"]) == set(base["outputs"])
    delta = {p:h for p,h in viewport["outputs"].items() if base["outputs"][p] != h}
    assert len(delta) == 11, len(delta)
    assert all(gpu["outputs"][p] == base["outputs"][p] for p in delta)
    final = {**gpu, "id": name, "outputs": {**gpu["outputs"], **delta}}
    final["parents"] = [
        {"name": label + ".zip", "sha256": digests[label]} for label in (render_name, metadata_name)
    ]
    final["parent"] = final["parents"][0]
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for path, digest in sorted(final["outputs"].items()):
            record = "tree/" + path
            payload = (metadata if path in delta else render).read(record)
            assert sha(payload) == digest
            archive.writestr(ZipInfo(record), payload, compress_type=ZIP_DEFLATED)
print(name, sha(result.read_bytes()))
