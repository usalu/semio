"""🎨 Connect Draw editor and viewer surfaces to the mounted raster owner."""

import hashlib
import json
import sys
import zipfile
from pathlib import Path


DRAW = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/"
PATHS = {
    "editor": "✏️editor/🖥️play-app/🦀️.rs",
    "editor-canvas": "✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs",
    "viewer": "👁️viewer/🦀️.rs",
    "viewer-canvas": "👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🦀️.rs",
}
EXPECTED = {
    "editor": ("cd3acc4d", "b7ec9f33"),
    "editor-canvas": ("08cd7d79", "bae1c8f6"),
    "viewer": ("88c41a2b", "9fc21bf9"),
    "viewer-canvas": ("1645310e", "9bfafe6f"),
}


def sha(body):
    return hashlib.sha256(body).hexdigest()


def containing(body, marker):
    hits = [line for line in body.splitlines(keepends=True) if marker in line]
    if len(hits) != 1:
        raise ValueError(f"Expected one surface owner for {marker!r}, found {len(hits)}")
    return hits[0]


def replace(body, old, updated):
    if old == updated or body.count(old) != 1:
        raise ValueError(f"Invalid surface replacement of {old!r}")
    return body.replace(old, updated)


root = Path(sys.argv[1]) / "🗑️generated"
source = {}
bases = {}
with zipfile.ZipFile(root / "draw-mounted-chain-current-dec12.zip") as a:
    m = json.loads(a.read("manifest.json"))
    authoritative = m["entries"].copy()
    for change in sorted(m["matches"], key=lambda row: row["hlc"]):
        authoritative[change["path"]] = change
    indexes = {path: i for i, path in enumerate(m["live"])}
    for name, suffix in PATHS.items():
        path = DRAW + suffix
        old, new = EXPECTED[name]
        revision = authoritative[path]
        assert revision["operation"] == "put" and revision["sha256"].startswith(old)
        peer = a.read("peer/" + revision["sha256"])
        local = a.read(f"live/{indexes[path]}")
        assert sha(peer) == revision["sha256"] and sha(local) == m["live"][path] and sha(local).startswith(new)
        source[name] = peer.decode(), local.decode()
        bases[path] = revision["sha256"]

peer, local = source["editor"]
with zipfile.ZipFile(root / "draw-release-verification-dec12.zip") as release:
    name = DRAW + PATHS["editor"]
    assert json.loads(release.read("stage.json"))["bases"][name] == bases[name]
    release_body = release.read("tree/" + name)
    assert sha(release_body) == "e50e00fca3f27d70dd09385763693f3ff21af8f43854a4981517d73d28089e0e"
    editor = release_body.decode()
for marker in ("DRAWING_PLAY_BODY_COMPOSITE => semio_s_artifact_draw_drawing_scene_mounted::with_visual",
               '"vector:out" => semio_s_artifact_draw_drawing_scene_mounted::with_visual',
               "semio_s_artifact_draw_drawing_scene_mounted::reconcile(Some(doc.render_operation())"):
    editor = replace(editor, containing(peer, marker), containing(local, marker))

peer, local = source["viewer"]
viewer = peer
for marker in ("semio_plugin::MountedSnapshotReadPreparation { ready: semio_s_artifact_draw_drawing_scene_mounted::prepare",
               "semio_s_artifact_draw_drawing_scene_mounted::reconcile(Some(doc.render_operation())"):
    viewer = replace(viewer, containing(peer, marker), containing(local, marker))
first = local.index("            canvas::BODY_KEY => {")
last = local.index('            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body:', first)
viewer = replace(viewer, containing(peer, "canvas::BODY_KEY => semio_s_artifact_draw_drawing_scene_mounted::with_visual"), local[first:last])

peer, local = source["viewer-canvas"]
first = local.index("/// 🚚 Projects the exact mounted lane")
last = local.index("/// 👁️ Read-only scene with measured initial fitting", first)
anchor = "/// 👁️ Read-only scene with measured initial fitting"
viewer_canvas = replace(peer, anchor, local[first:last] + anchor)

editor_canvas = source["editor-canvas"][1]
assert "prepared_scene_node_value(" not in editor_canvas
assert "Canvas2dSceneLane::RasterSources" in editor_canvas and "Canvas2dSceneLane::Layers" in viewer_canvas
bodies = dict(editor=editor, viewer=viewer, **{"editor-canvas":editor_canvas, "viewer-canvas":viewer_canvas})
manifest = {
    "version": 1,
    "id": "draw-mounted-surface-callers-dec12",
    "lane": "agent",
    "title": "Connect Draw Surfaces to Mounted Raster Pages",
    "bases": bases,
    "deletes": [],
}
with zipfile.ZipFile(root / "draw-mounted-surface-callers-dec12.zip", "x", zipfile.ZIP_DEFLATED) as stage:
    for name, body in {"stage.json": json.dumps(manifest, ensure_ascii=False),
                       **{"tree/" + DRAW + PATHS[key]: text for key, text in bodies.items()}}.items():
        stage.writestr(zipfile.ZipInfo(name), body, compress_type=zipfile.ZIP_DEFLATED)
print(json.dumps({key: sha(text.encode()) for key,text in bodies.items()}))
