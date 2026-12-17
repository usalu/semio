"""🖱️ Carry one captured-window lookup through the Shell motion route."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
name = "wgpu-canvas-captured-motion-routing-dec13"
parent = "wgpu-mounted-canvas-pan-coalescing-dock-plan-candidate-dec13"
parent_sha = "fc4ddffe9336a203e4780d9a80b400eef2fdda1e2d3b24de5ce7899185038516"
packed = generated / (parent + ".zip")

def digest(data):
    return sha256(data).hexdigest()

def once(text, before, after):
    assert text.count(before) == 1, (before, text.count(before))
    return text.replace(before, after, 1)

assert digest(packed.read_bytes()) == parent_sha
bases, dependencies, edits = {}, {}, {}
with ZipFile(packed) as archive, ZipFile(generated / (parent + "-pan-hover-base-dependencies-peer.zip")) as guard:
    manifest = json.loads(archive.read("stage.json"))
    captured = json.loads(guard.read("manifest.json"))
    assert not captured["guardFailures"]
    paths = manifest["bases"].keys() | set(captured["supplemental"])
    def source(suffix):
        path, = (path for path in paths if path.endswith(suffix))
        bases[path] = captured["effective"][path]["sha256"]
        if path in manifest["bases"]:
            assert bases[path] == manifest["bases"][path]
            content = archive.read("tree/" + path)
            dependencies[path] = digest(content)
            assert dependencies[path] == manifest["outputs"][path]
        else:
            content = guard.read("peer/" + bases[path])
            assert digest(content) == bases[path]
        return path, content.decode()

    path, text = source("🔑️key-and-move/🦀️.rs")
    text = once(text, """        let captured = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_pointer_capture_window(pointer_id).is_some();
        let canvas_hit = input.hit_at(x, y).is_some_and(|hit| self.input.retained_canvas2d_hit_window(hit, x, y).is_some());
        if captured || !canvas_hit || self.canvas_edit_allowed_at(x, y, input) {
            self.input.route_retained_pointer_move(pointer_id, x, y, input);""",
        """        let captured = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_pointer_capture_window(pointer_id);
        let editable = captured.is_some() || input.hit_at(x, y)
            .and_then(|hit| self.input.retained_canvas2d_hit_window(hit, x, y))
            .is_none_or(|(window_id, _)| self.canvas_edit_allowed(&window_id));
        if editable {
            self.input.route_retained_pointer_move(pointer_id, x, y, input, captured);""")
    edits[path] = text

    path, text = source("🕹️input/🖱️pointer-input/🦀️.rs")
    text = once(text, """    pub fn route_retained_pointer_move(&mut self, pointer_id: ui_render::PointerId, x: f32, y: f32, input: &mut InputState<ActionDescriptor>) {
        let captured = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_pointer_capture_window(pointer_id).and_then(|window_id| self.retained_window_body_rect(&window_id).map(|body| (window_id, body)));
        let current = captured.or_else(|| input.hit_at(x, y).cloned().and_then(|hit| self.retained_hit_window(&hit)));
        if let Some(previous) = self.retained_hover_window.clone() {
            if current.as_ref().map(|(window_id, _)| window_id.as_str()) != Some(previous.as_str()) {
                if let Some(body) = self.retained_window_body_rect(&previous) {
                    let _ = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_ui_pointer_event(&previous, pointer_id, semio_ui_wgpu_events::UiEvent::PointerMove { x: x - body.x, y: y - body.y, modifiers: retained_event_modifiers(input) }, input);
                }
            }
        }
        self.retained_hover_window = current.as_ref().map(|(window_id, _)| window_id.clone());""",
        """    pub fn route_retained_pointer_move(&mut self, pointer_id: ui_render::PointerId, x: f32, y: f32, input: &mut InputState<ActionDescriptor>, captured_window: Option<String>) {
        let captured = captured_window.and_then(|window_id| self.retained_window_body_rect(&window_id).map(|body| (window_id, body)));
        let current = captured.or_else(|| input.hit_at(x, y).and_then(|hit| self.retained_hit_window(hit)));
        let next_hover = current.as_ref().map(|(window_id, _)| window_id.as_str());
        if self.retained_hover_window.as_deref() != next_hover {
            if let Some(previous) = self.retained_hover_window.as_deref() {
                if let Some(body) = self.retained_window_body_rect(previous) {
                    let _ = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_ui_pointer_event(previous, pointer_id, semio_ui_wgpu_events::UiEvent::PointerMove { x: x - body.x, y: y - body.y, modifiers: retained_event_modifiers(input) }, input);
                }
            }
            self.retained_hover_window = next_hover.map(str::to_owned);
        }""")
    edits[path] = text

assert edits.keys() == bases.keys()
index = dict(version=1, id=name, lane="agent",
    parent=dict(name=packed.name, sha256=parent_sha), bases=bases, dependencies=dependencies,
    requires=["exercise captured motion and hover transitions in the assembled Shell"])
members = {"stage.json": json.dumps(index, ensure_ascii=False, sort_keys=True).encode(),
           **{"tree/" + path: after.encode() for path, after in edits.items()}}
destination = generated / (name + ".zip")
with ZipFile(destination, "x") as archive:
    for key, data in sorted(members.items()):
        archive.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
print(destination.name, digest(destination.read_bytes()))
