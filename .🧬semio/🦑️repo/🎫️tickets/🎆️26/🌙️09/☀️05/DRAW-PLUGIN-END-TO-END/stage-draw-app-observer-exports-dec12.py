"""👁️ Preserve the existing operation-bound archive observer exports."""

import hashlib
import json
import zipfile
from pathlib import Path

generated = Path(__file__).parent / "🗑️generated"
path = (
    "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
    "📜️declaration/🧩️app/🦀️.rs"
)
with zipfile.ZipFile(generated / "draw-mounted-integration-dec12.zip") as source:
    base = json.loads(source.read("stage.json"))["bases"][path]
    original = source.read("tree/" + path)
assert hashlib.sha256(original).hexdigest() == "98e8cd4471b65beaed1fbae44591ba9b8a3d8ef962c610c3dea304a26d6e7abe"

updated = Path(path).read_bytes()
exports = (
    b"pub use semio_plugin_actor_host::document_blob;\n",
    b"pub use tool_contract::{reserved_blob_pages, ArtifactReservedHostObserver, ArtifactReservedHostPort, ReservedHostPort};\n",
    b"pub use semio_plugin_decl_emission::{RequestCancellationIdentity,Host,OwnedRequestRefusal,SharedRequestReceiver};\n",
)
checked = updated
for export in exports:
    assert checked.count(export) == 1
    checked = checked.replace(export, b"")
assert checked == original

identity = "draw-app-observer-exports-dec12"
manifest = dict(version=1, id=identity, lane="agent",
                title="Preserve the Draw Archive Observer Exports", bases={path: base}, deletes=[])
destination = generated / f"{identity}.zip"
with zipfile.ZipFile(destination, "x") as stage:
    for member, data in (("stage.json", json.dumps(manifest, ensure_ascii=False).encode()), ("tree/" + path, updated)):
        stage.writestr(zipfile.ZipInfo(member), data, compress_type=zipfile.ZIP_DEFLATED)
print(hashlib.sha256(destination.read_bytes()).hexdigest())
