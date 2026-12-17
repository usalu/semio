"""📦 Preserve typed archive discovery hooks alongside the staged retained API."""

import hashlib
import json
import sys
import zipfile
from pathlib import Path


def sha(body):
    return hashlib.sha256(body).hexdigest()


root = Path(sys.argv[1]) / "🗑️generated"
sources = {}
bases = {}
with zipfile.ZipFile(root / "draw-archive-declaration-current-dec12.zip") as capture:
    observed = json.loads(capture.read("manifest.json"))
    heads = observed["entries"].copy()
    for item in sorted(observed["matches"], key=lambda row: row["hlc"]):
        heads[item["path"]] = item
    for i, (name, local) in enumerate(observed["live"].items()):
        entry = heads[name]
        assert entry["operation"] == "put" and sha(capture.read("peer/" + entry["sha256"])) == entry["sha256"]
        authored = capture.read(f"live/{i}")
        assert sha(authored) == local
        sources[name] = authored.decode()
        bases[name] = entry["sha256"]

destinations = {}
with zipfile.ZipFile(root / "draw-release-verification-dec12.zip") as release:
    guards = json.loads(release.read("stage.json"))["bases"]
    for path, local in sources.items():
        assert guards[path] == bases[path], path
        staged = release.read("tree/" + path).decode()
        if path.endswith("🎛️artifact-app-trait/🦀️.rs"):
            marker = "/// 🧩️ Typed, per-app author surface."
            begin = local.index("/// 🧭️ One bounded typed archive dependency visit.")
            end = local.index(marker, begin)
            definition = local[begin:end]
            assert staged.count(marker) == 1 and "pub enum ArchiveBlobVisit" not in staged
            staged = staged.replace(marker, definition + marker)
            anchor = "pub trait ArtifactApp: Default + Send + 'static {\n"
        elif path.endswith("✏️artifact-editor-trait/🦀️.rs"):
            anchor = "pub trait ArtifactEditor: Default + Send + 'static {\n"
        else:
            assert path.endswith("🖊️editor-app/🦀️.rs")
            anchor = "impl<E: ArtifactEditor> ArtifactApp for EditorApp<E> {\n"
        begin = local.index(anchor) + len(anchor)
        end = local.index("\n", local.index("fn archive_blob_visit(",begin)) + 1
        methods = local[begin:end]
        assert "fn archive_blob_required()" in methods and "fn archive_blob_visit(" in methods
        assert staged.count(anchor) == 1 and "fn archive_blob_required()" not in staged
        destinations[path] = staged.replace(anchor, anchor + methods)

manifest = {"version":1,"id":"draw-archive-declaration-abi-dec12","lane":"agent",
            "title":"Compose Draw Archive and Retained Editor Declarations","bases":bases,"deletes":[]}
dest = root / "draw-archive-declaration-abi-dec12.zip"
with zipfile.ZipFile(dest,"x",zipfile.ZIP_DEFLATED) as stage:
    for name, body in {"stage.json":json.dumps(manifest,ensure_ascii=False),
                       **{"tree/"+name:body for name,body in destinations.items()}}.items():
        stage.writestr(zipfile.ZipInfo(name),body.encode(),compress_type=zipfile.ZIP_DEFLATED)
print(json.dumps({"events":observed["eventCount"],"sha256":sha(dest.read_bytes())}))
