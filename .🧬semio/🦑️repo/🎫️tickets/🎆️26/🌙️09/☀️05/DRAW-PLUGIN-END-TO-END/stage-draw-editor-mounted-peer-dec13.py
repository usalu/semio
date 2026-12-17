"""📐 Bind Editor callers to the paid mounted artboard projection."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import sys

ticket = Path(__file__).parent
root = ticket / "🗑️generated"
assert sys.argv[1:] in ([], ["--test"])
test = sys.argv[1:] == ["--test"]
base = root / ("draw-mounted-fully-reconciled-test-dec13.zip" if test else "draw-mounted-fully-reconciled-dec13.zip")
expected = "86d0901db7658ad7de0e415fb3d45261f51bb6e409b43a4b26f0749d53adfa10" if test else "bdaafb07b9260b46e18e7eb161432929a4fcfb9973b5e51424ff5e5f3cd13ce3"
assert sha256(base.read_bytes()).hexdigest() == expected
with ZipFile(base) as archive:
    entries = {name:archive.read(name) for name in archive.namelist()}
metadata = json.loads(entries["stage.json"])
parent, = [name for name in entries if name.endswith("/🧵️mounted/🦀️.rs")]

def once(body, old, updated):
    assert body.count(old) == 1, old[:150]
    return body.replace(old, updated)

anchor = "/// 👁️ Reserves a viewer lane with the genuine source read."
root_body = entries[parent].decode()
root_body = once(root_body, anchor, """/// 🖼️ Reserves the funded Editor projection even with no raster assets.
pub fn prepare_editor(render:AppRenderOperationContext,document:&DrawingSnapshot)->bool{prepare_source(identity(render),document,SceneProjection::EditorSources)}
""" + anchor)
entries[parent] = root_body.encode()

capture = root / "draw-editor-parent-peer-dec13.zip"
assert sha256(capture.read_bytes()).hexdigest() == "86ef1dc7c4b597cbdc5bcca723a8727773e90af299f4b95a99a9ad8362f1ec64"
with ZipFile(capture) as archive:
    evidence = json.loads(archive.read("manifest.json"))
    heads = dict(evidence["entries"])
    heads.update((row["path"],row) for row in sorted(evidence["matches"],key=lambda row:row["hlc"]))
    for path, newest in heads.items():
        current = Path(path).read_bytes()
        peer = archive.read("peer/" + newest["sha256"])
        assert sha256(peer).hexdigest() == newest["sha256"]
        if path.endswith("/🖥️play-app/🦀️.rs"):
            assert newest["sha256"] == "cd3acc4db420f2278be0fc7624784426a66b3de3401ca4e9a56f454f76f38197"
            assert sha256(current).hexdigest() == "b7ec9f338a7ce14c2ea3e1054c03ccf0c11a2bc285291f8ae7f414497e8a75a8"
            body = peer.decode()
            for marker in ('DRAWING_PLAY_BODY_COMPOSITE => semio_s_artifact_draw_drawing_scene_mounted::with_visual', '"vector:out" => semio_s_artifact_draw_drawing_scene_mounted::with_visual','semio_s_artifact_draw_drawing_scene_mounted::reconcile(Some(doc.render_operation())'):
                original, = [line for line in body.splitlines() if marker in line]
                live, = [line for line in current.decode().splitlines() if marker in line]
                body = once(body, original, live)
            body = once(body, "drawing_scene_mounted::prepare(operation, snapshot)", "drawing_scene_mounted::prepare_editor(operation, snapshot)")
        else:
            assert newest["sha256"] == "08cd7d79d6e9c88e54119cf7abe1a349adaa2f8fd76f1cb7456a9b27ec677dc8"
            assert sha256(current).hexdigest() == "bae1c8f6ffe5e2692d1d588b80ca995b1226d3c162ad3c3509ec830c91727342"
            assert newest["base"] == sha256(current).hexdigest()
            body = once(current.decode(), "use semio_s_artifact_draw_drawing_geometry::resolve_drawing_artboard;\n", "")
            fallback = "}).or_else(|| resolve_drawing_artboard(document)).unwrap_or"
            body = once(body, fallback, "}).or_else(|| document.artboard.as_ref().filter(|artboard| artboard.width > 0.0 && artboard.height > 0.0).cloned()).unwrap_or")
        assert path not in metadata["bases"]
        metadata["bases"][path] = newest["sha256"]
        entries["tree/"+path] = body.encode()

metadata["id"] = "draw-editor-mounted-peer-test-dec13" if test else "draw-editor-mounted-peer-dec13"
metadata["title"] = "Fund the Asset-Free Editor Artboard Through Mounted Preparation"
entries["stage.json"] = json.dumps(metadata,ensure_ascii=False).encode()
output = root / (metadata["id"]+".zip")
with ZipFile(output,"w",ZIP_DEFLATED) as result:
    for name in sorted(entries):
        result.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)
print(json.dumps({"archive":sha256(output.read_bytes()).hexdigest(),"parent":sha256(root_body.encode()).hexdigest(),"paths":len(metadata["bases"])}))
