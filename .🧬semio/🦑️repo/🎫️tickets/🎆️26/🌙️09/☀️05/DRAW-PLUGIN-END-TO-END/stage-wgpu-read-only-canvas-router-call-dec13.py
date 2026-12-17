"""🔏 Connect the read-only Canvas press to the router's expected scene dispatch."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
name = "wgpu-canvas-read-only-scene-only-call-dec13"
parent = "wgpu-mounted-canvas-read-only-press-checked-candidate-dec13"
parent_sha = "6c386d5244a6cd10fe541c26bb9066b6d96059efbb71814a519ee1fb30bed093"
source = generated / (parent + ".zip")
assert sha256(source.read_bytes()).hexdigest() == parent_sha
with ZipFile(source) as archive:
    manifest = json.loads(archive.read("stage.json"))
    entry, = (entry for entry in archive.namelist() if entry.endswith("📕️close-scene-pointer-and-dispatch/🦀️.rs"))
    path = entry[5:]
    before = archive.read(entry)
    before_sha = sha256(before).hexdigest()
    assert before_sha == manifest["outputs"][path]
    shell_entry, = (entry for entry in archive.namelist() if entry.endswith("♿️access-and-routing/🦀️.rs"))
    shell_path = shell_entry[5:]
    shell = archive.read(shell_entry)
    shell_sha = sha256(shell).hexdigest()
    assert shell_sha == manifest["outputs"][shell_path]
    focus = b"        if down && !self.as_session().retained_surface_is_panel(window_id) {"
    assert shell.count(focus) == 1
    shell = shell.replace(focus, b"        if down && !read_only_canvas_press && !canvas_target_changed && !self.as_session().retained_surface_is_panel(window_id) {")
old = b"        let mut pointer_commands = engine.dispatch_pointer_event(window_id, pointer_id.0, event);"
new = b"""        let mut pointer_commands = match pan {
            Some(pan) => engine.dispatch_pointer_event_to_scene(window_id, pointer_id.0, event, pan.node),
            None => engine.dispatch_pointer_event(window_id, pointer_id.0, event),
        };"""
assert before.count(old) == 1
lookup = b"""            let hit = engine.scene_at(window_id, *x, *y)?;
            let retained = engine.tree(window_id)?.node(hit.node)?;"""
exact = b"""            let node = engine.primary_press_scene_at(window_id, pointer_id.0, *x, *y)?;
            let retained = engine.tree(window_id)?.node(node)?;"""
assert before.count(lookup) == 1 and before.count(b"window_id, node: hit.node, x: *x, y: *y,") == 1
patched = before.replace(old, new).replace(lookup, exact).replace(b"window_id, node: hit.node, x: *x, y: *y,", b"window_id, node, x: *x, y: *y,")
clear_focus = b"        if matches!(event, UiEvent::PointerDown { .. }) {"
assert patched.count(clear_focus) == 1
patched = patched.replace(clear_focus, b"        if pan.is_none() && matches!(event, UiEvent::PointerDown { .. }) {")
index = dict(version=1, id=name, lane="agent",
    parent=dict(name=source.name, sha256=parent_sha),
    bases={key: manifest["bases"][key] for key in (path, shell_path)},
    dependencies={path: before_sha, shell_path: shell_sha},
    requires=["compose only with the presented Ui expected scene API and router owner checks"])
output = generated / (name + ".zip")
with ZipFile(output, "x") as archive:
    archive.writestr(ZipInfo("stage.json"), json.dumps(index, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
    archive.writestr(ZipInfo(entry), patched, compress_type=ZIP_DEFLATED)
    archive.writestr(ZipInfo(shell_entry), shell, compress_type=ZIP_DEFLATED)
print(output.name, sha256(output.read_bytes()).hexdigest())
