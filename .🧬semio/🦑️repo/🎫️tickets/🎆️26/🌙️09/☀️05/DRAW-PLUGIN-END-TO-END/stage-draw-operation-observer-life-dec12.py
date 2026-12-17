"""👁️ Preserve the operation-bound observer through retained command retirement."""

import hashlib
import json
import zipfile
from pathlib import Path

generated = Path(__file__).parent / "🗑️generated"
root = (
    "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
    "🧵️retained-command/🔄️full-operation/"
)
owner = root + "🦀️.rs"
mounted = root + "📃️mounted/🦀️.rs"
with zipfile.ZipFile(generated / "draw-release-verification-dec12.zip") as release:
    guards = json.loads(release.read("stage.json"))["bases"]
with zipfile.ZipFile(generated / "draw-mounted-editor-metadata-overlay-dec12.zip") as stage:
    metadata = json.loads(stage.read("manifest.json"))["files"]
    sources = {}
    for path in (owner, mounted):
        body = stage.read("tree/" + path)
        assert hashlib.sha256(body).hexdigest() == metadata[path]["sha256"]
        sources[path] = body.decode()

local = Path(owner).read_text()


def insert_body(anchor, next_line, match):
    """🧩 Copy one adjacent lifecycle block from the current observer owner."""
    begin = local.index(anchor) + len(anchor)
    end = local.index(next_line, begin)
    block = local[begin:end]
    assert match in block and sources[owner].count(anchor) == 1
    sources[owner] = sources[owner].replace(anchor, anchor + block)


for anchor, next_line in (
    ("    pub reserved_producer: Option<ArtifactReservedToolJob>,\n", "    pub reserved_construction:"),
    ('  if self.worker_retirement_pending(){return "its worker session, producer or refused admission"}\n', "  if self.diagnostics"),
    ("        if self.worker_retirement_pending() { return self.worker_retirement_demands(body); }\n", "        if let Some(owner)=self.diagnostics"),
    ("        if self.worker_retirement_pending() { return self.retire_worker_step(cx); }\n", "        if self.pending_window_config_receipt"),
    ("        self.stage == MountedTypedCommandFullOperationStage::Retiring\n            && self.session.is_none()\n", "            && self.original_emission_caller"),
):
    insert_body(anchor, next_line, "self.reserved_host_observer" if "pub reserved_producer" not in anchor else "pub reserved_host_observer")

lease = "pub fn lease_retirement_ready(&self)->bool{self.stage==MountedTypedCommandFullOperationStage::Retiring&&"
assert sources[owner].count(lease) == 1 and lease + "self.reserved_host_observer.is_none()&&" in local
sources[owner] = sources[owner].replace(lease, lease + "self.reserved_host_observer.is_none()&&")

refusal = 'return Err(ValueError::invariant("mounted query page lost its immutable result bytes"))'
assert sources[mounted].count(refusal) == 1
sources[mounted] = sources[mounted].replace(refusal, refusal[:-1] + ".into())")

identity = "draw-operation-observer-life-dec12"
manifest = dict(version=1, id=identity, lane="agent",
                title="Preserve the Retained Draw Operation Observer Lifetime",
                bases={name: guards[name] for name in sources}, deletes=[])
destination = generated / f"{identity}.zip"
with zipfile.ZipFile(destination, "x") as stage:
    for member, data in {"stage.json": json.dumps(manifest, ensure_ascii=False),
                         **{"tree/" + name: body for name, body in sources.items()}}.items():
        stage.writestr(zipfile.ZipInfo(member), data.encode(), compress_type=zipfile.ZIP_DEFLATED)
print(hashlib.sha256(destination.read_bytes()).hexdigest())
