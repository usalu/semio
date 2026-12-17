"""🧪 Keep the Rust producer cap checked against the shared batch fixture."""

from hashlib import sha256
import json
from os import link
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
parent = "wgpu-typed-download-batch-dec13"
name = "wgpu-typed-download-batch-contract-dec13"
source = generated / (parent + ".zip")
source_hash = "e43bc99212b0c8866d3c4665e52ddb19f1c1ca7cde333be87e9a3b595f59c28b"
assert sha256(source.read_bytes()).hexdigest() == source_hash

[test] = json.loads((ticket / "typed-download-batch-rust-fixture-path-dec13.json").read_text())
with ZipFile(generated / (parent + "-rust-fixture-dependencies-peer.zip")) as peer:
    capture = json.loads(peer.read("manifest.json"))
    assert not capture["guardFailures"] and capture["supplemental"] == [test]
    base = capture["effective"][test]["sha256"]
    original = peer.read("peer/" + base)
    assert sha256(original).hexdigest() == base

target = b'    let outstanding = contract["maximumOutstandingChunks"].as_u64().expect("maximumOutstandingChunks");'
assert original.count(target) == 1
content = original.replace(
    target,
    b'    assert_eq!(contract["maximumBatchChunks"].as_u64(), '
    b'Some(semio_plugin_decl_media::ARTIFACT_TYPED_DOWNLOAD_BATCH_PAGES as u64), '
    b'"the producer batch cap must match the shared download contract");\n' + target,
)

result = generated / (name + ".zip")
with ZipFile(source) as archive, TemporaryDirectory(dir=generated) as temporary:
    stage = json.loads(archive.read("stage.json"))
    assert test not in stage["bases"] and test not in stage["outputs"]
    stage.update(id=name, parent={"name": source.name, "sha256": source_hash})
    stage["bases"][test] = base
    stage["outputs"][test] = sha256(content).hexdigest()
    scratch = Path(temporary) / "stage.zip"
    with ZipFile(scratch, "w") as staged:
        staged.writestr(ZipInfo("stage.json"), json.dumps(stage, ensure_ascii=False, sort_keys=True).encode(), ZIP_DEFLATED)
        for path, digest in sorted(stage["outputs"].items()):
            data = content if path == test else archive.read("tree/" + path)
            assert sha256(data).hexdigest() == digest, path
            staged.writestr(ZipInfo("tree/" + path), data, ZIP_DEFLATED)
    link(scratch, result)
print(sha256(result.read_bytes()).hexdigest(), len(stage["outputs"]), base)
