"""🎬 Compose the guarded scene ownership and publication proof candidates."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-presentation-draft-dec13"
parent = "wgpu-mounted-canvas-paired-sources-dec13"
ancestor = "wgpu-mounted-canvas-stable-preparation-dec13"
hashes = {
    parent: "d259906c2d7c416a481a0ff2586f251a9ac1a4183279679c57bd2d83982b0a01",
    ancestor: "897e09b45e9dfec104a5a2913e3b99e14eb06f092f364dd32e9a279c3743065b",
    "wgpu-canvas-overlay-schema-dec13": "3540bdd63cacd4f58e2b10a6483b8ecf73659e5bc3240f1beb79ba02b097492f",
    "wgpu-canvas-scene-content-revision-dec13": "c4a566eeef6bb611f24bddbb0f1987e8bb9bf21956ca6c6aca31840f2146b9cf",
    "wgpu-canvas-mounted-source-acquire-dec13": "f5023e8b73f3c1cc0800dc51f5a54950079ae321b2ff3698757684389e8fa0a1",
    "wgpu-canvas-candidate-present-guard-dec13": "6b0a276d2df2e6455223c0996013c9a30ca5677f5ba5e3b4480aecbc4113056d",
}
def digest(data):
    return sha256(data).hexdigest()

def verified_zip(stage):
    path = generated / (stage + ".zip")
    assert digest(path.read_bytes()) == hashes[stage], stage
    return ZipFile(path)

with verified_zip(parent) as archive:
    manifest = json.loads(archive.read("stage.json"))
    assert manifest["parent"] == {"id": ancestor, "sha256": hashes[ancestor]}
    outputs = {path: archive.read("tree/" + path) for path in manifest["bases"]}
    assert all(digest(body) == manifest["outputs"][path] for path, body in outputs.items())

coordinator_overlay = "--coordinator-overlay" in sys.argv
for stage in list(hashes)[2:]:
    with verified_zip(stage) as archive:
        if stage == "wgpu-canvas-overlay-schema-dec13":
            index = {"bases": json.loads(archive.read("guards.json")), "requires": {}}
        else:
            index = json.loads(archive.read("stage.json"))
            assert index["id"] == stage
            requirements = index["requires"]
            assert requirements.get("mounted_preparation", requirements.get("parent")) == hashes[ancestor]
            if "scene_content_revision" in requirements:
                assert requirements["scene_content_revision"] == hashes["wgpu-canvas-scene-content-revision-dec13"]
            if "source_claim" in requirements:
                assert requirements["source_claim"] == hashes["wgpu-canvas-mounted-source-acquire-dec13"]
                assert requirements["content_revision"] == hashes["wgpu-canvas-scene-content-revision-dec13"]
        deps = index.get("dependencies", {})
        for path, base in index["bases"].items():
            assert len(path.encode("utf-16-le")) // 2 <= 256, path
            body = archive.read("tree/" + path)
            if path in outputs:
                assert manifest["bases"][path] == base, path
                guard = deps[path]
                assert guard["stage"] == ancestor, path
                with verified_zip(ancestor) as exact:
                    original = exact.read("tree/" + path)
                assert digest(original) == guard["sha256"], path
                if outputs[path] != original:
                    assert path.endswith("🖱️ui-engine/🦀️.rs") and stage == "wgpu-canvas-mounted-source-acquire-dec13"
                    assert outputs[path].startswith(original)
                    suffix = outputs[path][len(original):]
                    assert suffix.count(b"#[path = ") == 1 and suffix.count(b"pub mod canvas_raster_paired_native;") == 1
                    assert body.count(b"pub mod canvas_mounted_source_acquire;") == 1 and suffix not in body
                    body += suffix
            else:
                assert path not in deps, path
            manifest["bases"][path] = base
            outputs[path] = body
        manifest["components"][stage] = hashes[stage]
        if stage == "wgpu-canvas-overlay-schema-dec13" and coordinator_overlay:
            with ZipFile(generated / (name + "-peer.zip")) as capture:
                report = json.loads(capture.read("manifest.json"))
                assert set(report["guardFailures"]) <= index["bases"].keys()
                assert len(report["guardFailures"]) == 9
                overlay = {}
                for path, base in index["bases"].items():
                    row = report["effective"][path]
                    assert row["operation"] == "put", path
                    peer = row["sha256"]
                    assert [base, peer] == report["guardFailures"].get(path, [base, base]), path
                    source = capture.read("peer/" + peer)
                    assert digest(source) == peer, path
                    manifest["bases"][path] = peer
                    outputs[path] = source
                    overlay[path] = peer
                manifest["preserved_coordinator_overlay"] = dict(snapshot=report["snapshot"], paths=overlay)
            manifest["components"].pop(stage)

if coordinator_overlay:
    name = "wgpu-mounted-canvas-presentation-peer-dec13"
manifest.update(id=name, parent=dict(id=parent, sha256=hashes[parent]),
                outputs={path: digest(body) for path, body in outputs.items()},
                required=["audited scene mutation coverage and immutable source binding",
                          "actual mounted producer admission and private frame-fill caller migration",
                          "paid native worker maintenance and complete raster-frame installation",
                          "linked renderer and mounted browser GPU verification"])
rust = [data.decode() for path, data in outputs.items() if path.endswith(".rs")]
parsed = "\n".join(f"mod source_{k} {{\n{text}\n}}" for k, text in enumerate(rust))
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Zparse-crate-root-only","-"],
               input=parsed,text=True,check=True)
entries = {"stage.json": json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(),
           **{"tree/" + path: body for path, body in outputs.items()}}
destination = generated / (name + ".zip")
with ZipFile(destination, "w") as archive:
    for key, body in sorted(entries.items()):
        archive.writestr(ZipInfo(key), body, compress_type=ZIP_DEFLATED)
with ZipFile(destination) as archive:
    assert archive.testzip() is None
    assert all(archive.read(key) == body for key, body in entries.items())
print(json.dumps(dict(sha256=digest(destination.read_bytes()), parsed_rust=len(rust), paths=len(outputs))))
