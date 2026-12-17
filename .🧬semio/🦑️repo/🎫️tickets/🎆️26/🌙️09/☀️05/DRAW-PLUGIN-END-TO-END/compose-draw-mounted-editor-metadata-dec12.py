"""🧩 Compose the editor source overlay and preserve both activation and range ownership."""

import hashlib
import json
import sys
import zipfile
from pathlib import Path


def digest(body):
    return hashlib.sha256(body).hexdigest()


def read_stage(archive):
    manifest = json.loads(archive.read("stage.json"))
    assert not manifest["deletes"]
    return {path: archive.read("tree/" + path) for path in manifest["bases"]}


def merge_binding(generated, path, retained, activation):
    assert digest(retained) == "e3f020a237dc9b6ae626568bb6ffd374f95d3d8f18f1ee94f9586fb1bda8d878"
    assert digest(activation) == "c696f9a0b65df40e08ad7dd0decffcc6cc146ac3f54a07b8bd5f7a484b2c46e2"
    source_hash = "4eb75be445f22f595dbe09297ccad8f03346463916c346ba1d91c547f109a6ff"
    with zipfile.ZipFile(generated / "draw-activation-binding-current-dec12.zip") as capture:
        manifest = json.loads(capture.read("manifest.json"))
        row = manifest["entries"].get(path)
        matches = [item for item in manifest["matches"] if item["path"] == path]
        if matches:
            row = max(matches, key=lambda item:item["hlc"])
        assert row["sha256"] == source_hash and row["operation"] == "put"
        base = capture.read("peer/" + source_hash)
    assert digest(base) == source_hash
    start = activation.index(b"    fn bind_activation_lease(")
    end = activation.index(b"\n    }\n", start) + len(b"\n    }\n")
    binding = activation[start:end]
    assert activation[:start] + activation[end:] == base
    before = next(line for line in reversed(activation[:start].splitlines(keepends=True)) if line.strip())
    assert retained.count(before) == 1 and binding not in retained
    result = retained.replace(before, before + b"\n" + binding)
    assert result.replace(b"\n" + binding, b"") == retained
    return result


root = Path(sys.argv[1]) / "🗑️generated"
inputs = {
    "draw-release-verification-dec12.zip": "02cb195d7363948b206cb7d1132b9babf60d559f232a7bc3df7e23ce0f02bf40",
    "draw-release-independent-peer-dec12.zip": "0ae0644b4aafaa89d64d91d94d13993f1dc82e765045fa79e927fee472ee8b7f",
    "draw-png-source-and-output-coordinator-dec12.zip": "358463018535983548d13b1b24a5ca61cfc5427dbea99d8e27e42b84f4a69b57",
    "draw-mounted-integration-dec12.zip": "18a20c2baa60bf0254c243524364738d3b3d2d777a51aac4e93f21fa8f940306",
}
files = {}
history = {}
for name, fingerprint in inputs.items():
    archive = root / name
    assert digest(archive.read_bytes()) == fingerprint
    with zipfile.ZipFile(archive) as source:
        for path, body in read_stage(source).items():
            history.setdefault(path, []).append(name)
            if path in files and path.endswith("🔌️plugin-app-impl/🦀️.rs"):
                body = merge_binding(root, path, files[path], body)
            files[path] = body
assert len(files) == 198
assert sum(len(row) - 1 for row in history.values()) == 9
inventory = {
    "inputs": inputs,
    "purpose": "Coherent editor metadata overlay. Some release base guards are unresolved.",
    "files": {name: {"sha256":digest(body),"sources":history[name]} for name,body in files.items()},
}
out = root / "draw-mounted-editor-metadata-overlay-dec12.zip"
with zipfile.ZipFile(out, "x", zipfile.ZIP_DEFLATED) as a:
    for name, body in {"manifest.json": json.dumps(inventory, ensure_ascii=False).encode(),
                       **{"tree/" + name: body for name, body in files.items()}}.items():
        a.writestr(zipfile.ZipInfo(name), body, compress_type=zipfile.ZIP_DEFLATED)
print(json.dumps({"paths":len(files), "sha256":digest(out.read_bytes())}))
