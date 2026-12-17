"""🛶 Stage absolute read-only Canvas panning and exact adjacent move coalescing."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
name = "wgpu-canvas-read-only-pan-coalescing-checked-dec13"
parent = "wgpu-mounted-canvas-scene-pan-admission-candidate-dec13"
parent_sha = "bf96473b098c049c5cca6bce147d8209be9133890c6ed84f9d0629ac62e4b49c"
packed = generated / (parent + ".zip")

def digest(data):
    return sha256(data).hexdigest()

def once(text, before, after):
    assert text.count(before) == 1, (before, text.count(before))
    return text.replace(before, after, 1)

assert digest(packed.read_bytes()) == parent_sha
bases, dependencies, edits = {}, {}, {}
with ZipFile(packed) as archive, ZipFile(generated / (parent + "-scene-pan-admission-final-peer.zip")) as guard:
    manifest = json.loads(archive.read("stage.json"))
    captured = json.loads(guard.read("manifest.json"))
    assert not captured["guardFailures"]
    def source(suffix):
        path, = (path for path in manifest["bases"] if path.endswith(suffix))
        bases[path] = captured["effective"][path]["sha256"]
        assert bases[path] == manifest["bases"][path]
        content = archive.read("tree/" + path)
        dependencies[path] = digest(content)
        assert dependencies[path] == manifest["outputs"][path]
        return path, content.decode()

    path, text = source("🖱️canvas-gestures-input-kit-and-chrome/🦀️.rs")
    text = once(text, "    pub viewport: Viewport,\n    pub last_x: f32,",
        "    pub viewport: Viewport,\n    pub read_only_pan_origin: Option<([f32; 2], Viewport)>,\n    pub last_x: f32,")
    edits[path] = text

    path, text = source("⌨️scene-input/🦀️.rs")
    text = once(text, "pub fn canvas_pointer_move_into(",
        """fn same_canvas_viewport(left: Viewport, right: Viewport) -> bool {
    [left.x, left.y, left.zoom].map(f32::to_bits) == [right.x, right.y, right.zoom].map(f32::to_bits)
}

fn read_only_canvas_pan_step(
    origin: ([f32; 2], Viewport), previous: [f32; 2], last_applied: Viewport,
    current: Viewport, same_bounds: bool, point: [f32; 2],
) -> Option<(([f32; 2], Viewport), Viewport)> {
    let origin = if same_bounds && same_canvas_viewport(last_applied, current) { origin } else { (previous, current) };
    let (screen, viewport) = origin;
    let zoom = viewport.zoom.max(0.01);
    let next = Viewport { x: viewport.x - (point[0] - screen[0]) / zoom, y: viewport.y - (point[1] - screen[1]) / zoom, zoom: current.zoom };
    [next.x, next.y, next.zoom].into_iter().all(f32::is_finite).then_some((origin, next))
}

/// 🛶 Updates a captured read-only pan from its stable screen and camera origin.
fn move_read_only_canvas_pan(scene: &UiComponentSceneNode, inner: Rect, pointer_id: ui_render::PointerId, window_id: &str, document_generation: u64, point: [f32; 2]) -> bool {
    let moved = CANVAS_GESTURE.with(|cell| {
        let mut gestures = cell.borrow_mut();
        let active = gestures.get_mut(pointer_id).filter(|active| canvas_gesture_matches(active, pointer_id, window_id, &scene.host_id, document_generation))?;
        let origin = active.read_only_pan_origin?;
        let (current, _) = canvas_state_snapshot(&scene.host_id);
        let same_bounds = [inner.x, inner.y, inner.w, inner.h].map(f32::to_bits)
            == [active.rect.x, active.rect.y, active.rect.w, active.rect.h].map(f32::to_bits);
        let Some((origin, next)) = read_only_canvas_pan_step(origin, [active.last_x, active.last_y], active.viewport, current, same_bounds, point) else {
            return Some((current, current));
        };
        active.read_only_pan_origin = Some(origin);
        active.viewport = next;
        active.rect = inner;
        [active.last_x, active.last_y] = point;
        Some((current, next))
    });
    let Some((current, viewport)) = moved else { return false; };
    if !same_canvas_viewport(current, viewport) {
        mutate_scene_state(&scene.host_id, |state| {
            state.viewport = viewport;
            if state.camera_dispatch_controller_id.as_deref() != Some(scene.controller_id.as_str()) {
                state.camera_dispatch_controller_id = Some(scene.controller_id.clone());
            }
        });
        schedule_scene_camera_dispatch(&scene.host_id, &scene.surface_id);
    }
    true
}

pub fn canvas_pointer_move_into(""")
    text = once(text, """    cancel_stale_canvas_authority(window_id, &scene.host_id, document_generation, input)?;
    if let Some(handled) = semio_renderer_wgpu_canvas2d_host::pointer_move_into""",
        """    cancel_stale_canvas_authority(window_id, &scene.host_id, document_generation, input)?;
    if move_read_only_canvas_pan(scene, inner, pointer_id, window_id, document_generation, [x, y]) {
        return Ok(true);
    }
    if let Some(handled) = semio_renderer_wgpu_canvas2d_host::pointer_move_into""")
    text = once(text, """    if pan {
        mutate_scene_state(&scene.host_id, |state| {
            state.pointer_was_down = down;""",
        """    if pan {
        if !down && button == 0 && active.as_ref().is_some_and(|active| active.read_only_pan_origin.is_some()) {
            move_read_only_canvas_pan(scene, inner, pointer_id, window_id, document_generation, [x, y]);
        }
        mutate_scene_state(&scene.host_id, |state| {
            state.pointer_was_down = down;""")
    marker = "                    viewport,\n                    last_x: x,"
    assert text.count(marker) == 2
    text = text.replace(marker, "                    viewport,\n                    read_only_pan_origin: read_only_pan.then_some(([x, y], viewport)),\n                    last_x: x,", 1)
    text = once(text, marker, "                    viewport,\n                    read_only_pan_origin: None,\n                    last_x: x,")
    edits[path] = text

    path, text = source("🎬️scene-intents-and-clipboard/🦀️.rs")
    text = once(text, "    PointerMove { x: f32, y: f32, modifiers: semio_ui_wgpu_events::EventModifiers },",
        "    PointerMove { x: f32, y: f32, modifiers: semio_ui_wgpu_events::EventModifiers, read_only_canvas_pan: bool },")
    text = once(text, """        self.check_push(window_id, host_id)?;
        let generation = self.next_generation;""",
        """        if matches!(event, SceneIntentEvent::PointerMove { read_only_canvas_pan: true, x, y, .. } if x.is_finite() && y.is_finite())
            && kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d && pointer_id.is_some() && self.len != 0
        {
            let tail = (self.head + self.len - 1) % SCENE_INTENT_CAPACITY;
            if let Some(previous) = self.slots[tail].as_mut().filter(|previous| {
                !previous.retiring && previous.kind == kind && previous.pointer_id == pointer_id
                    && previous.tree_revision == tree_revision && previous.surface_generation == surface_generation
                    && previous.node == node && previous.window_id == window_id && previous.host_id == host_id
                    && [previous.rect.x, previous.rect.y, previous.rect.w, previous.rect.h].map(f32::to_bits)
                        == [rect.x, rect.y, rect.w, rect.h].map(f32::to_bits)
                    && matches!(previous.event, SceneIntentEvent::PointerMove { read_only_canvas_pan: true, x, y, .. } if x.is_finite() && y.is_finite())
            }) {
                previous.event = event;
                return Ok(());
            }
        }
        self.check_push(window_id, host_id)?;
        let generation = self.next_generation;""")
    edits[path] = text

    path, text = source("🧩️retained-ui-engine/📋️receipts-drop-and-clipboard/🦀️.rs")
    text = once(text,
        "SceneIntentEvent::PointerMove { x: *x, y: *y, modifiers: *modifiers },",
        "SceneIntentEvent::PointerMove { x: *x, y: *y, modifiers: *modifiers, read_only_canvas_pan: false },")
    start = text.index("fn apply_scene_ui_command_with_canvas_pan(")
    enum = """enum SceneCommandAdmission {
    Queued(Result<(), semio_ui_action::BoundedActionFault>),
    Pending { tree_revision: u64, surface_generation: u64, host_id: String, driver_drag: semio_ui_wgpu_layout::chrome::UiDriverDrag },
}

"""
    text = text[:start] + enum + text[start:]
    text = once(text, """        Some((revision, engine.surface_generation(window_id)?, scene.host_id.clone(), engine.driver_drag()))
    });
    let Some((tree_revision, surface_generation, host_id, driver_drag)) = witness else {
        input.record_action_fault(semio_ui_action::BoundedActionFault::Structure);
        return false;
    };""",
        """        let surface_generation = engine.surface_generation(window_id)?;
        let driver_drag = engine.driver_drag();
        if let (SceneIntentEvent::PointerMove { x, y, modifiers, .. }, Some(pointer)) = (event, pointer_id) {
            if kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d
                && engine.presented_scene_pan_capture(window_id) == Some((pointer.0, node))
            {
                let motion = SceneIntentEvent::PointerMove { x, y, modifiers, read_only_canvas_pan: true };
                let result = SCENE_INTENTS.with(|cell| cell.borrow_mut().push(revision, surface_generation, pointer_id, window_id, &scene.host_id, node, kind, rect, motion, driver_drag));
                return Some(SceneCommandAdmission::Queued(result));
            }
        }
        Some(SceneCommandAdmission::Pending { tree_revision: revision, surface_generation, host_id: scene.host_id.clone(), driver_drag })
    });
    let (tree_revision, surface_generation, host_id, driver_drag) = match witness {
        Some(SceneCommandAdmission::Queued(Ok(()))) => return true,
        Some(SceneCommandAdmission::Queued(Err(fault))) => {
            input.record_action_fault(fault);
            return false;
        }
        Some(SceneCommandAdmission::Pending { tree_revision, surface_generation, host_id, driver_drag }) => (tree_revision, surface_generation, host_id, driver_drag),
        None => {
            input.record_action_fault(semio_ui_action::BoundedActionFault::Structure);
            return false;
        }
    };""")
    edits[path] = text

    path, text = source("🖱️scene-interaction/🦀️.rs")
    text = once(text, "SceneIntentEvent::PointerMove { x, y, modifiers } => {",
        "SceneIntentEvent::PointerMove { x, y, modifiers, read_only_canvas_pan } => {")
    text = once(text, """                    if result.is_ok() {
                        semio_renderer_wgpu_scene_state::set_scene_last_pointer_pos(&scene.host_id, x, y);""",
        """                    if result.is_ok() && (!read_only_canvas_pan || x.is_finite() && y.is_finite()) {
                        semio_renderer_wgpu_scene_state::set_scene_last_pointer_pos(&scene.host_id, x, y);""")
    edits[path] = text

assert edits.keys() == bases.keys()
index = dict(version=1, id=name, lane="agent",
    parent=dict(name=packed.name, sha256=parent_sha), bases=bases, dependencies=dependencies,
    requires=["exercise high-rate panning in the live renderer and verify presented camera continuity"])
members = {"stage.json": json.dumps(index, ensure_ascii=False, sort_keys=True).encode(),
           **{"tree/" + path: after.encode() for path, after in edits.items()}}
destination = generated / (name + ".zip")
with ZipFile(destination, "x") as archive:
    for key, data in sorted(members.items()):
        archive.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
print(destination.name, digest(destination.read_bytes()))
