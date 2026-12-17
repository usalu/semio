"""📦 Qualify exact-download types in the exported PluginApp dispatch macro."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
if len(sys.argv) == 1:
    source_name = "wgpu-typed-download-transport-guarded-dec13.zip"
    source_hash = "e6470f2bdda2f55b56ec57bb6d15067fa07d9316d7b8dd3b54fbf5878c474c77"
    name = "wgpu-typed-download-dispatch-dec13"
else:
    source_name, source_hash, name = sys.argv[1:]
    assert Path(source_name).name == source_name and Path(name).name == name
app = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs"
source_path = generated / source_name
assert sha256(source_path.read_bytes()).hexdigest() == source_hash
result = generated / (name + ".zip")

with ZipFile(source_path) as source:
    manifest = json.loads(source.read("stage.json"))
    before = source.read("tree/" + app).decode()
    after = before
    for method, outcome in (("take_typed_download_chunk", "TypedDownloadRead"), ("retire_typed_download", "TypedDownloadRetirement")):
        signature = f"    fn {method}(&mut self, _origin: TypedDownloadToken, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<{outcome}, semio_framework_job::OriginalTurnFailure> {{"
        replacement = signature.replace(": TypedDownloadToken", ": semio_plugin_decl_media::TypedDownloadToken").replace(f"Result<{outcome}", f"Result<semio_plugin_decl_media::{outcome}")
        assert after.count(signature) == 1, method
        after = after.replace(signature, replacement)
    output = after.encode()
    assert sha256(before.encode()).hexdigest() == manifest["outputs"][app]
    manifest.update(id=name, parent={"name": source_name, "sha256": source_hash})
    manifest["outputs"][app] = sha256(output).hexdigest()
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for path, digest in sorted(manifest["outputs"].items()):
            payload = output if path == app else source.read("tree/" + path)
            assert sha256(payload).hexdigest() == digest, path
            archive.writestr(ZipInfo("tree/" + path), payload, compress_type=ZIP_DEFLATED)

delta = "".join(difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), "a/" + app, "b/" + app))
patch_path = ticket / "typed-download-dispatch-dec13.guarded.patch"
if patch_path.exists():
    assert patch_path.read_text() == delta
else:
    with patch_path.open("x", encoding="utf-8") as patch:
        patch.write(delta)
print(sha256(result.read_bytes()).hexdigest(), len(manifest["outputs"]))
