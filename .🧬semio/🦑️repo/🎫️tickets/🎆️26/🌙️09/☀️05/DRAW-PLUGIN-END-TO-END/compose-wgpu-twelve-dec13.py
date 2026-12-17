import hashlib
import json
from pathlib import Path
import subprocess
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
components = {
    "wgpu-nine-stage-composed-dec13": "3be7eec918fe9200fe178286430196cfbcbfa9ab31c45a5c7d995bd486c90fb3",
    "wgpu-frame-raster-admission-dec13": "874c2caab203174044700e590c8af6c7f2ac77bfc961b0e0ae7c5376ff6c8bdb",
    "wgpu-mounted-canvas-raster-transaction-dec13": "86c0672093b8daefc2c8d5800a88a30d139c750094baec1a02f1378c9cbe376c",
    "wgpu-canvas-layer-record-cursor-dec13": "d5332e8c087e6210177628b83575f2aa7213631d247a2d1e825c370d10919a33",
}

def digest(data):
    return hashlib.sha256(data).hexdigest()

bases = {}
owners = {}
outputs = {}
overlap = 0
for name, expected in components.items():
    source = generated / (name + ".zip")
    assert digest(source.read_bytes()) == expected, name
    with ZipFile(source) as stage:
        assert stage.testzip() is None
        index = json.loads(stage.read("stage.json"))
        for path, base in index["bases"].items():
            data = stage.read("tree/" + path)
            expected_output = index.get("outputs", {}).get(path, digest(data))
            assert digest(data) == expected_output, path
            if path in outputs:
                overlap += 1
                parent = index["dependencies"][path]
                assert base == bases[path]
                assert path.endswith("🧮️frame-transaction/🦀️.rs")
                assert parent == {"stage": owners[path], "sha256": digest(outputs[path])}
            bases[path], owners[path], outputs[path] = base, name, data

assert len(outputs) == 91 and overlap == 1
lock = outputs["Cargo.lock"]
with ZipFile(generated / "wgpu-canvas-layer-record-cursor-lock-dec13-peer.zip") as peer:
    ancestor = peer.read("peer/" + bases["Cargo.lock"])
assert digest(ancestor) == bases["Cargo.lock"]
prefix = b'[[package]]\nname = "semio-renderer-wgpu-ui-engine"\n'
head, tail = lock.split(prefix)
record, rest = tail.split(b"[[package]]", 1)
line = b' "semio-framework-value",\n'
assert record.count(line) == 1
assert head + prefix + record.replace(line, b"") + b"[[package]]" + rest == ancestor

def body(suffix):
    match = [data.decode() for path, data in outputs.items() if path.endswith(suffix)]
    assert len(match) == 1, (suffix, len(match))
    return match[0]

interaction = body("scene-interaction/🦀️.rs")
assert "take_mounted_canvas_raster_requests" in interaction
assert "acknowledge_mounted_canvas_rasters" in interaction
transaction = body("🧮️frame-transaction/🦀️.rs")
assert "MountedCanvasRasters" in transaction
assert transaction.index("mounted_canvas_rasters.step(partial, context)") < transaction.index("self.raster_uploads.get_or_insert_with(Default::default)")
child = body("🧺️mounted-canvas-rasters/🦀️.rs")
assert "with_original_work_loan(work, deadline" in child
assert "acknowledge_mounted_canvas_rasters" in child
assert "struct CanvasRecordCursor" in body("🧮️canvas-layer-records/🦀️.rs")

rust = [source.decode() for path, source in outputs.items() if path.endswith(".rs")]
code = "\n".join(f"mod stage_{i} {{\n{text}\n}}" for i, text in enumerate(rust))
subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "-Zparse-crate-root-only", "-"], input=code, text=True, stdout=subprocess.DEVNULL, check=True)

name = "wgpu-twelve-stage-composed-dec13"
manifest = {
    "version": 1, "id": name, "lane": "agent", "title": "Compose Twelve Guarded WGPU Stages",
    "bases": bases, "components": components, "outputs": {p: digest(data) for p, data in outputs.items()},
    "required": ["FrameCanvasRasterConversion and its paid prepared-input metadata", "mounted borrowed record-to-typed input producer", "production linked validation"],
}
entries = {"stage.json": json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode()}
entries.update({"tree/" + path: source for path, source in outputs.items()})
output = generated / (name + ".zip")
with ZipFile(output, "w", ZIP_DEFLATED) as stage:
    for path, source in sorted(entries.items()):
        stage.writestr(ZipInfo(path), source, compress_type=ZIP_DEFLATED)
with ZipFile(output) as stage:
    assert stage.testzip() is None
    assert all(stage.read(path) == source for path, source in entries.items())
print(json.dumps({"sha256": digest(output.read_bytes()), "paths": len(outputs), "parsed_rust": len(rust), "overlap": overlap}))
