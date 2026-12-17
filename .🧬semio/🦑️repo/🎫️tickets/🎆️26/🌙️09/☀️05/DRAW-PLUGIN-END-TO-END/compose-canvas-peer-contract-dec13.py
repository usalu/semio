"""🫧 Preserve the coordinator overlay contract dependencies beside the Canvas draft."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = "wgpu-mounted-canvas-candidate-source-dec13"
destination = "wgpu-mounted-canvas-candidate-contract-dec13"
base_path = generated / (source + ".zip")
capture_path = generated / (source + "-dependencies-peer.zip")
assert sha256(base_path.read_bytes()).hexdigest() == "10a4581fc59a51f7db0ba679bba2a61cfe5d9f6c21d0ec0ed18e75b5f4516e56"
assert sha256(capture_path.read_bytes()).hexdigest() == "e1801155693debce5b6bed5db70ac6de4b949f5c53c1dc749b2b0fb85300420d"
with ZipFile(base_path) as base, ZipFile(capture_path) as capture:
    manifest = json.loads(base.read("stage.json"))
    report = json.loads(capture.read("manifest.json"))
    assert not report["guardFailures"]
    entries = {path: base.read("tree/" + path) for path in manifest["bases"]}
    preserved = manifest["preserved_coordinator_overlay"]["paths"]
    missing = []
    for path in report["supplemental"]:
        assert path not in entries and len(path.encode("utf-16-le")) // 2 <= 256, path
        row = report["effective"].get(path)
        if row is None:
            missing.append(path)
            continue
        assert row["operation"] == "put", path
        body = capture.read("peer/" + row["sha256"])
        assert sha256(body).hexdigest() == row["sha256"] and len(body) == row["bytes"], path
        entries[path] = body
        for mapping in (manifest["bases"], manifest["outputs"], preserved):
            mapping[path] = row["sha256"]
    assert len(missing) == 1 and missing[0].endswith("📜️doc/📦️packages/🦀️rust/🦀️.rs")
manifest.update(id=destination, parent=dict(id=source, sha256=sha256(base_path.read_bytes()).hexdigest()))
assert all(manifest["outputs"][path] == sha256(body).hexdigest() for path, body in entries.items())
path = generated / (destination + ".zip")
with ZipFile(path, "w") as archive:
    for key, body in sorted({"stage.json": json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(),
                              **{"tree/" + path: body for path, body in entries.items()}}.items()):
        archive.writestr(ZipInfo(key), body, compress_type=ZIP_DEFLATED)
with ZipFile(path) as archive:
    assert archive.testzip() is None
print(destination, sha256(path.read_bytes()).hexdigest(), len(entries), len(preserved))
