"""📦 Export exact signed download types through the existing package entrances."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-typed-download-signed-package-dec13"
parent = "wgpu-typed-download-signed-renderer-dec13"
source_path = generated / (parent + ".zip")
parent_hash = "6ef8876d61e296a39dad67030a8932de3a94c0026c738368c045841bad18d371"
assert sha256(source_path.read_bytes()).hexdigest() == parent_hash
action, publication = json.loads((ticket / "typed-download-signed-package-paths-dec13.json").read_text())
edits = {
    action: ("BrowserActorActionResultV1 }", "BrowserActorActionResultV1, TypedDownloadOriginWire, TypedDownloadReplyWire }"),
    publication: ("encodeBrowserActorHostEffectV1, publishBrowserActorHostEffectsV1", "encodeBrowserActorHostEffectV1, encodeSignedTypedDownloadV1, publishBrowserActorHostEffectsV1"),
}
with ZipFile(source_path) as source, ZipFile(generated / (parent + "-packages-dependencies-peer.zip")) as captured:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(captured.read("manifest.json"))
    assert not guard["guardFailures"]
    staged = {}
    for path, (old, new) in edits.items():
        assert path in guard["supplemental"] and path not in manifest["outputs"]
        peer = guard["effective"][path]["sha256"]
        before = captured.read("peer/" + peer)
        assert sha256(before).hexdigest() == peer and before.count(old.encode()) == 1
        updated = before.replace(old.encode(), new.encode())
        staged[path] = updated
        manifest["outputs"][path] = sha256(updated).hexdigest()
        manifest["bases"][path] = peer
    manifest.update(id=name, parent={"name": source_path.name, "sha256": parent_hash})
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(manifest["outputs"].items()):
            payload = staged[part] if part in staged else source.read("tree/" + part)
            assert sha256(payload).hexdigest() == checksum
            archive.writestr(ZipInfo("tree/" + part), payload, compress_type=ZIP_DEFLATED)
print(sha256(result.read_bytes()).hexdigest(), len(manifest["outputs"]))
