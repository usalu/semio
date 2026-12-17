"""📦 Stage a paid, revision-checked transfer of all three Canvas source lanes."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import subprocess

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-canvas-source-lane-bundle-dec13"
parent = "wgpu-mounted-canvas-presentation-peer-dec13"
checksum = "26b45ffb03be1edfce9229603f34493d01b6fc1d4dfb32b111fb9d7196cd84cf"
archive = generated / (parent + ".zip")
assert sha256(archive.read_bytes()).hexdigest() == checksum
with ZipFile(archive) as base:
    manifest = json.loads(base.read("stage.json"))
    path, = (p for p in manifest["bases"] if p.endswith("📥️source-acquire/🦀️.rs"))
    before = base.read("tree/" + path)
    assert sha256(before).hexdigest() == manifest["outputs"][path]
source = before.decode()
anchor = "/// 🪪 Pins the mounted slot and its scene-content revision"
bundle = """/// 📦 Carries one candidate claim with its separate immutable source owners.
pub struct CanvasMountedSourceBundle {
    pub claim: CanvasMountedSourceClaim,
    pub base: Option<String>,
    pub overlay: Option<String>,
    pub raster: Option<String>,
}

"""
assert source.count(anchor) == 1
source = source.replace(anchor, bundle + anchor)
anchor = "    pub fn begin_close_original("
assert source.count(anchor) == 1
source = source.replace(anchor, (ticket / "canvas-mounted-source-lane-bundle-dec13.rs").read_text() + anchor)
data = source.encode()
manifest = dict(version=1, id=name, lane="agent",
                parent=dict(name=parent + ".zip", sha256=checksum),
                bases={path: manifest["bases"][path]},
                dependencies={path: sha256(before).hexdigest()},
                requires=["candidate scene mutation invariant and paid typed-sequence admission"])
subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "-Zparse-crate-root-only", "-"],
               input=source, text=True, check=True)
result = generated / (name + ".zip")
with ZipFile(result, "w") as stage:
    stage.writestr(ZipInfo("stage.json"), json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
    stage.writestr(ZipInfo("tree/" + path), data, compress_type=ZIP_DEFLATED)
with ZipFile(result) as stage:
    assert stage.testzip() is None
print(name, sha256(result.read_bytes()).hexdigest())
