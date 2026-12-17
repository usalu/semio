"""📨 Reconcile the worker codec while retaining its transferable return contract."""

import hashlib
import json
from pathlib import Path
import sys
import zipfile


def digest(body):
    return hashlib.sha256(body).hexdigest()


options, output = map(Path, sys.argv[1:])
with zipfile.ZipFile(options) as archive:
    manifest = json.loads(archive.read("manifest.json"))
    matches = [(index, row) for index, row in enumerate(manifest["paths"]) if row["path"].endswith("🧱️worker-wire/🟦️.ts")]
    [(index, row)] = matches
    path = row["path"]
    local = Path(path).read_bytes()
    source = archive.read(f"coordinator/{index}")
    assert digest(local) == row["live"]
    assert digest(source) == row["coordinatorMerge"]
    prefixes = (
        b"function withWireMagic(packed: Uint8Array)",
        b"export function encodeBackboneWorkerRequest(request: BackboneWorkerRequest)",
        b"export function encodeBackboneWorkerResponse(response: BackboneWorkerResponse)",
    )
    for prefix in prefixes:
        original = prefix + b": Uint8Array {"
        precise = prefix + b": Uint8Array<ArrayBuffer> {"
        assert source.count(original) == 1 and local.count(precise) == 1
        source = source.replace(original, precise, 1)
    assert source.count(b"const wire = new Uint8Array(packed.length + 1);") == 1
with zipfile.ZipFile(output, "x", zipfile.ZIP_DEFLATED) as result:
    result.writestr("tree/" + path, source)
    result.writestr("manifest.json", json.dumps({
        "path": path, "bases": row, "sha256": digest(source),
    }, ensure_ascii=False))
with zipfile.ZipFile(output) as result:
    assert result.testzip() is None
print(digest(output.read_bytes()), digest(source))
