"""🪟 Stage the shared scene clipping path for UI-owned and host-owned native frames."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-retained-scene-clip-candidate-dec13"
parent = "wgpu-mounted-canvas-source-geometry-candidate-dec13"
expected = "9a7c360e6e0f97f2807fb46cf2d976f96c7365a7de245023c3c4598643e37d9f"
packed = generated / (parent + ".zip")

def sha(data):
    return sha256(data).hexdigest()

def once(code, old, new):
    assert code.count(old) == 1, (old, code.count(old))
    return code.replace(old, new, 1)

assert sha(packed.read_bytes()) == expected
edits = {}
with ZipFile(packed) as source, ZipFile(generated / (parent + "-final-peer.zip")) as capture:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]

    def read(suffix):
        path, = (p for p in manifest["bases"] if p.endswith(suffix))
        assert guard["effective"].get(path, {}).get("sha256") == manifest["bases"][path]
        data = source.read("tree/" + path)
        assert sha(data) == manifest["outputs"][path]
        return path, data.decode()

    path, code = read("🏁️ui-state-and-presented-input/🦀️.rs")
    code = once(code, """/// 🪟️ Resolves the scene clip in the same viewport coordinates as retained hit registration.
pub(super) fn retained_scene_visible_rect(tree: &UiTree, node: NodeId, bounds: semio_ui_theme::geometry::Rect, viewport: semio_ui_theme::geometry::Rect) -> Option<semio_ui_theme::geometry::Rect> {
    let clip = retained_node_clip(tree, node).map(|clip| offset_rect(clip, viewport.x, viewport.y));
    semio_ui_wgpu_hosting::scene_slots::visible_scene_rect(bounds, viewport, clip)
}""", """/// 🪟️ Resolves a visible scene in the same viewport coordinates as retained hit registration.
pub(super) fn retained_scene_slot_for_paint(
    tree: &UiTree, node: NodeId, origin: (f32, f32), viewport: semio_ui_theme::geometry::Rect,
) -> Option<semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>> {
    use semio_ui_wgpu_hosting::scene_slots::{scene_slot_for_node, visible_scene_rect};

    let mut slot = scene_slot_for_node(tree, node, origin.0 + viewport.x, origin.1 + viewport.y)?;
    let clip = retained_node_clip(tree, node).map(|clip| offset_rect(clip, viewport.x, viewport.y));
    slot.visible_rect = visible_scene_rect(slot.rect, viewport, clip)?;
    Some(slot)
}""")
    code = once(code, """    let slot = semio_ui_wgpu_hosting::scene_slots::scene_slot_for_node(tree, id, origin.0 + viewport.x, origin.1 + viewport.y)?;
    let visible = retained_scene_visible_rect(tree, id, slot.rect, viewport)?;
    Some((slot.rect, visible))""", """    let slot = retained_scene_slot_for_paint(tree, id, origin, viewport)?;
    Some((slot.rect, slot.visible_rect))""")
    edits[path] = code

    path, code = read("🎞️frame-step/🦀️.rs")
    code = once(code, """                        frame.scene_node = scene_slot_for_node(&window.tree, node, origin_x, origin_y)
                            .map(|slot| (node, origin_x, origin_y, slot.rect));""", """                        frame.scene_node = super::ui_state_and_presented_input::retained_scene_slot_for_paint(
                            &window.tree, node, (origin_x, origin_y), viewport_rect,
                        ).map(|slot| (node, origin_x + viewport_rect.x, origin_y + viewport_rect.y, slot.visible_rect));""")
    edits[path] = code

    path, code = read("🖥️frame-into-step-and-frame/🦀️.rs")
    code = once(code, """                    let origin_x = origin_x + offset_x;
                    let origin_y = origin_y + offset_y;
                    if scene_host.is_some() {
                        let visible = scene_slot_for_node(&window.tree, node, origin_x, origin_y).and_then(|slot|
                            super::ui_state_and_presented_input::retained_scene_visible_rect(&window.tree, node, slot.rect, viewport_rect));
                        frame.scene_node = visible.map(|clip| (node, origin_x, origin_y, clip));
                    }""", """                    if scene_host.is_some() {
                        frame.scene_node = super::ui_state_and_presented_input::retained_scene_slot_for_paint(
                            &window.tree, node, (origin_x, origin_y), viewport_rect,
                        ).map(|slot| (node, origin_x + offset_x, origin_y + offset_y, slot.visible_rect));
                    }""")
    edits[path] = code

    updated = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": expected}}
    updated["outputs"] = {**manifest["outputs"], **{path: sha(code.encode()) for path, code in edits.items()}}
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        for record in source.namelist():
            if record == "stage.json":
                value = json.dumps(updated, ensure_ascii=False, sort_keys=True).encode()
            elif record.removeprefix("tree/") in edits:
                value = edits[record.removeprefix("tree/")].encode()
            else:
                value = source.read(record)
            archive.writestr(ZipInfo(record), value, compress_type=ZIP_DEFLATED)
print(name, sha(result.read_bytes()), len(edits))
