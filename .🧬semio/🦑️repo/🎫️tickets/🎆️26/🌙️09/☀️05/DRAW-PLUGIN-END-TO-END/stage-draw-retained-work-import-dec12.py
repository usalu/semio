"""🧵 Resolve the retained work publication type from its existing declaration."""

import hashlib
import json
import zipfile
from pathlib import Path

generated = Path(__file__).parent / "🗑️generated"
plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
path = plugin + "🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs"
with zipfile.ZipFile(generated / "draw-release-verification-dec12.zip") as release:
    base = json.loads(release.read("stage.json"))["bases"][path]
    original = release.read("tree/" + path)
with zipfile.ZipFile(generated / "draw-mounted-editor-metadata-overlay-dec12.zip") as overlay:
    assert overlay.read("tree/" + path) == original
with zipfile.ZipFile(generated / "draw-release-vector-coordinator-dec12.zip") as capture:
    assert hashlib.sha256(capture.read("peer/" + base)).hexdigest() == base

anchor = b"use super::*;\n"
import_line = b"use semio_plugin_decl_app::tool_contract::ArtifactToolCompletion;\n"
assert original.count(anchor) == 1 and import_line not in original
assert original.count(b"&ArtifactToolCompletion<A>") == 2
updated = original.replace(anchor, anchor + import_line)
identity = "draw-retained-work-import-dec12"
manifest = dict(version=1, id=identity, lane="agent",
                title="Import Retained Draw Work Completion Type", bases={path: base}, deletes=[])
destination = generated / f"{identity}.zip"
with zipfile.ZipFile(destination, "x") as stage:
    for member, data in (("stage.json", json.dumps(manifest, ensure_ascii=False).encode()), ("tree/" + path, updated)):
        stage.writestr(zipfile.ZipInfo(member), data, compress_type=zipfile.ZIP_DEFLATED)
print(hashlib.sha256(destination.read_bytes()).hexdigest())
