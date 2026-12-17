"""📦 Refuse premature download acknowledgement before advancing the original result."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-typed-download-ack-preflight-dec13"
parent = "wgpu-typed-download-transport-native-dispatch-dec13.zip"
parent_hash = "5720c3ba71da40df12ab829d77c37d5442c7fc2c148065261839eee27d06aa3d"
packed = generated / parent
assert sha256(packed.read_bytes()).hexdigest() == parent_hash

def once(source, previous, replacement):
    assert source.count(previous) == 1
    return source.replace(previous, replacement, 1)

with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    path, = [name for name in manifest["outputs"] if name.endswith("/🧾️typed-operation-results/🦀️.rs")]
    before = source.read("tree/" + path).decode()
    assert sha256(before.encode()).hexdigest() == manifest["outputs"][path]
    after = once(before,
        """            let Some(ArtifactToolCompletionValue::Download(Ok(output), _)) = self.tools.tool_operations.get(token.operation).and_then(|operation| operation.publication.as_ref()) else { return Ok(false) };
            if output.media_export_handle.is_some() || output.typed_download_origin.is_some() { return Ok(false) }
""",
        """            let Some(ArtifactToolCompletionValue::Download(Ok(output), ephemeral)) = self.tools.tool_operations.get(token.operation).and_then(|operation| operation.publication.as_ref()) else { return Ok(false) };
            if output.media_export_handle.is_some() || output.typed_download_origin.is_some() { return Ok(false) }
            if !ephemeral.presence.is_empty() || !ephemeral.transient.is_empty() {
                return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.segmented-download-ephemeral"), "download ACK preceded retained ephemeral publication"));
            }
""")
    after = once(after, "let ArtifactToolCompletionValue::Download(Ok(mut download), ephemeral) = publication", "let ArtifactToolCompletionValue::Download(Ok(mut download), _) = publication")
    after = once(after, """        if !ephemeral.presence.is_empty() || !ephemeral.transient.is_empty() {
            operation.publication = Some(ArtifactToolCompletionValue::Download(Ok(download), ephemeral));
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.segmented-download-ephemeral"), "download ACK preceded retained ephemeral publication"));
        }
""", "")
    manifest["outputs"][path] = sha256(after.encode()).hexdigest()
    manifest.update(id=name, parent={"name": parent, "sha256": parent_hash})
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(manifest["outputs"].items()):
            payload = after.encode() if part == path else source.read("tree/" + part)
            assert sha256(payload).hexdigest() == checksum, part
            archive.writestr(ZipInfo("tree/" + part), payload, compress_type=ZIP_DEFLATED)

with (ticket / "typed-download-ack-preflight-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
    patch.writelines(difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), "a/" + path, "b/" + path))
print(sha256(result.read_bytes()).hexdigest(), len(manifest["outputs"]))
