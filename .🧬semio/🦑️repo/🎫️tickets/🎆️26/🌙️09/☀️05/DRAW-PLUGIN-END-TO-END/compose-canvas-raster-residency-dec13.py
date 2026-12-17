"""📦 Reuse retained texture keep-set backing across frame transactions."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-residency-dec13"
packed = generated / "wgpu-mounted-canvas-raster-binary-content-dec13.zip"
capture = generated / "wgpu-mounted-canvas-raster-jpeg-admitted-dec13-texture-owners-dependencies-peer.zip"
expected_parent = "437290a7d7c4bf94c3b555b74b4f868df7aef66f8cb0539c09ba73f5c3cce458"

def digest(data):
    return sha256(data).hexdigest()

def replace(text, old, updated):
    assert text.count(old) == 1, old
    return text.replace(old, updated, 1)

assert digest(packed.read_bytes()) == expected_parent
with ZipFile(packed) as source, ZipFile(capture) as peer:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"]
    path, = (part for part in guard["supplemental"] if part.endswith("🔑️texture-keys-ledger-and-registry/🦀️.rs"))
    previous_hash = guard["effective"][path]["sha256"]
    previous = peer.read("peer/" + previous_hash)
    assert digest(previous) == previous_hash and path not in manifest["bases"]
    original = previous.decode()
    updated = replace(original, """    pub fn len(&self) -> usize {
        self.len
    }
""", """    fn clear(&mut self) {
        self.slots.fill(None);
        self.len = 0;
    }

    pub fn len(&self) -> usize {
        self.len
    }
""")
    updated = replace(updated, """        self.previous = std::mem::take(&mut self.committed);
        self.committed = std::mem::take(&mut self.candidate);""", """        std::mem::swap(&mut self.previous, &mut self.committed);
        std::mem::swap(&mut self.committed, &mut self.candidate);""")
    updated = replace(updated, "self.candidate = RasterKeepSetV1::default();", "self.candidate.clear();")
    updated = replace(updated, "self.previous = RasterKeepSetV1::default();", "self.previous.clear();")
    updated = replace(updated, """    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }""", """    pub(super) fn clear(&mut self) {
        self.committed.clear();
        self.candidate.clear();
        self.previous.clear();
        self.candidate_witness = None;
        self.candidate_sealed = false;
    }""")
    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": expected_parent}}
    final["bases"] = {**manifest["bases"], path: previous_hash}
    final["outputs"] = {**manifest["outputs"], path: digest(updated.encode())}
    result = generated / f"{name}.zip"
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, expected in sorted(final["outputs"].items()):
            value = updated.encode() if part == path else source.read("tree/" + part)
            assert digest(value) == expected
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
    with (ticket / "canvas-raster-residency-reuse-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
        patch.writelines(difflib.unified_diff(
            original.splitlines(keepends=True), updated.splitlines(keepends=True), "a/" + path, "b/" + path
        ))
print(name, digest(result.read_bytes()), previous_hash, digest(updated.encode()))
