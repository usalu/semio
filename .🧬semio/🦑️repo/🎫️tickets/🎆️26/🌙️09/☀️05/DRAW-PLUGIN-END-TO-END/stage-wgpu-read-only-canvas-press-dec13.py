"""🖱️ Carry an admitted read-only Canvas pan through the presented pointer queue."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
name = "wgpu-canvas-read-only-press-checked-dec13"
parent = "wgpu-mounted-canvas-effective-frame-candidate-dec13"
parent_digest = "047ee87d2efc928b21cd9a9d015bee1affebb22f047d79d2307aa4eaa264e6e2"
candidate = generated / (parent + ".zip")

def digest(data):
    return sha256(data).hexdigest()

def once(text, before, after):
    assert text.count(before) == 1, (before, text.count(before))
    return text.replace(before, after, 1)

assert digest(candidate.read_bytes()) == parent_digest
with ZipFile(candidate) as archive, ZipFile(generated / (parent + "-read-only-press-dependencies-peer.zip")) as guard:
    manifest = json.loads(archive.read("stage.json"))
    captured = json.loads(guard.read("manifest.json"))
    assert not captured["guardFailures"]
    paths = json.loads((generated / "canvas-read-only-press-scope.json").read_text())
    bases, dependencies, inputs, outputs = {}, {}, {}, {}
    for path in paths:
        base = captured["effective"][path]["sha256"]
        if path in manifest["bases"]:
            assert manifest["bases"][path] == base
            data = archive.read("tree/" + path)
            assert digest(data) == manifest["outputs"][path]
            dependencies[path] = digest(data)
        else:
            data = guard.read("peer/" + base)
            assert digest(data) == base
        bases[path] = base
        inputs[path] = data.decode()

def take(suffix):
    path, = (path for path in inputs if path.endswith(suffix))
    return path, inputs[path]

path, source = take("♿️access-and-routing/🦀️.rs")
source = once(source, """        let denied_canvas_edit = down && input.hit_at(x, y).is_some_and(|hit| self.input.retained_canvas2d_hit_window(hit, x, y).is_some_and(|(owner, _)| owner == window_id))
            && !self.canvas_edit_allowed(window_id)
            && button != 1
            && !(button == 0 && semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_canvas_pan_utility_at(window_id, x - body.x, y - body.y));""",
    """        let read_only_canvas_press = down && button != 1
            && input.hit_at(x, y).is_some_and(|hit| self.input.retained_canvas2d_hit_window(hit, x, y).is_some_and(|(owner, _)| owner == window_id))
            && !self.canvas_edit_allowed(window_id);""")
source = once(source, "        if retained_router_owns_pointer(kind) && !denied_canvas_edit {",
    "        if retained_router_owns_pointer(kind) && (!read_only_canvas_press || button == 0) {")
source = once(source, "            let commands = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_presented_ui_pointer_event(window_id, pointer_id, event, input);",
    """            use semio_renderer_wgpu_ui_engine::retained_ui_engine::{dispatch_presented_read_only_canvas_press, dispatch_presented_ui_pointer_event};
            let commands = if read_only_canvas_press {
                dispatch_presented_read_only_canvas_press(window_id, pointer_id, event, input)
            } else {
                dispatch_presented_ui_pointer_event(window_id, pointer_id, event, input)
            };""")
source = once(source, """        let read_only_canvas_press = down && button != 1
            && input.hit_at(x, y).is_some_and(|hit| self.input.retained_canvas2d_hit_window(hit, x, y).is_some_and(|(owner, _)| owner == window_id))
            && !self.canvas_edit_allowed(window_id);""",
    """        use semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_scene_target_at;
        let has_canvas_hit = |ctx: &Self| input.hit_at(x, y).is_some_and(|hit| ctx.input.retained_canvas2d_hit_window(hit, x, y).is_some_and(|(owner, _)| owner == window_id));
        let guarded_primary = down && button != 1;
        let canvas_before = guarded_primary && has_canvas_hit(self);
        let mut original_canvas_target = None;""")
source = once(source, """        if let Some((local_x, local_y)) = self.input.pending_row_menu.take() {
            self.open_context_menu(body.x + local_x, body.y + local_y, None).await;
        }""",
    """        if let Some((local_x, local_y)) = self.input.pending_row_menu.take() {
            if canvas_before {
                original_canvas_target = Some(retained_scene_target_at(window_id, x - body.x, y - body.y));
            }
            self.open_context_menu(body.x + local_x, body.y + local_y, None).await;
        }
        let canvas_after = guarded_primary && has_canvas_hit(self);
        let canvas_target_changed = original_canvas_target.is_some_and(|old| {
            old.is_none() || old != retained_scene_target_at(window_id, x - body.x, y - body.y)
        });
        let read_only_canvas_press = (canvas_before || canvas_after) && !self.canvas_edit_allowed(window_id);""")
source = once(source, "        if retained_router_owns_pointer(kind) && (!read_only_canvas_press || button == 0) {",
    "        if retained_router_owns_pointer(kind) && !canvas_target_changed && (!read_only_canvas_press || button == 0) {")
outputs[path] = source

path, source = take("🧩️retained-ui-engine/🦀️.rs")
source = once(source, "    dispatch_presented_ui_pointer_event, dispatch_ui_event, dispatch_ui_pointer_event,",
    "    dispatch_presented_read_only_canvas_press, dispatch_presented_ui_pointer_event, dispatch_ui_event, dispatch_ui_pointer_event,")
source = once(source, "retained_scene_target_at, retained_canvas_pan_utility_at, retained_selection_cancellation,",
    "retained_scene_target_at, retained_selection_cancellation,")
outputs[path] = source

path, source = take("📕️close-scene-pointer-and-dispatch/🦀️.rs")
begin = source.index("pub fn retained_canvas_pan_utility_at(")
end = source.index("fn retained_scene_target_in(", begin)
source = source[:begin] + source[end:]
source = once(source, "    if matches!(event, semio_ui_wgpu_events::UiEvent::PointerDown { .. }) {\n        FOCUSED_TABLE_STEPPER",
    """    dispatch_presented_pointer_with_access(window_id, pointer_id, event, false, input)
}

/// 🔎 Routes a primary press from a read-only Canvas only when its presented tool admits pan.
pub fn dispatch_presented_read_only_canvas_press(window_id: &str, pointer_id: ui_render::PointerId, event: semio_ui_wgpu_events::UiEvent, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Vec<semio_ui_wgpu_events::UiCommand> {
    dispatch_presented_pointer_with_access(window_id, pointer_id, event, true, input)
}

fn dispatch_presented_pointer_with_access(window_id: &str, pointer_id: ui_render::PointerId, event: semio_ui_wgpu_events::UiEvent, read_only_canvas: bool, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Vec<semio_ui_wgpu_events::UiCommand> {
    use super::receipts_drop_and_clipboard::{apply_ui_commands_with_canvas_pan, ReadOnlyCanvasPanPress};
    use semio_ui_wgpu_events::{UiEvent, PointerButton};
    let Some((mut commands, clock, pan)) = UI_ENGINE.with(|cell| {
        let mut engine = cell.borrow_mut();
        let pan = if read_only_canvas {
            let UiEvent::PointerDown { x, y, button: PointerButton::Primary, .. } = &event else { return None };
            let hit = engine.scene_at(window_id, *x, *y)?;
            let retained = engine.tree(window_id)?.node(hit.node)?;
            let UiNode::ComponentScene(scene) = &retained.spec.0 else { return None };
            if scene.component_kind != semio_ui_declaration::ui::SurfaceKind::Canvas2d
                || semio_renderer_wgpu_scene_state::canvas_active_utility(scene).as_deref() != Some("transformMove") {
                return None;
            }
            Some(ReadOnlyCanvasPanPress {
                window_id, node: hit.node, x: *x, y: *y,
                tree_revision: engine.tree_revision(window_id)?,
                surface_generation: engine.surface_generation(window_id)?,
            })
        } else { None };
        if matches!(event, UiEvent::PointerDown { .. }) {
            FOCUSED_TABLE_STEPPER""")
source = once(source, """        FOCUSED_VFS_CONTROL.with(|cell| *cell.borrow_mut() = None);
    }
    let (mut commands, clock) = UI_ENGINE.with(|cell| {
        let mut engine = cell.borrow_mut();
        let clock = stamp_window_clock(&mut engine, window_id);
        let mut commands = engine.drain_commands();
        commands.extend(engine.dispatch_pointer_event(window_id, pointer_id.0, event));
        (commands, clock)
    });
    apply_window_clock_caret(window_id, clock.as_ref());
    apply_ui_commands(&mut commands, Some(pointer_id), input);""",
    """            FOCUSED_VFS_CONTROL.with(|cell| *cell.borrow_mut() = None);
        }
        let clock = stamp_window_clock(&mut engine, window_id);
        let mut commands = engine.drain_commands();
        let first = commands.len();
        let mut pointer_commands = engine.dispatch_pointer_event(window_id, pointer_id.0, event);
        if let Some(pan) = pan {
            let mut matched = false;
            pointer_commands.retain(|command| {
                let semio_ui_wgpu_events::UiCommand::Scene { window_id, node, kind, event, .. } = command else { return false };
                if matched || !pan.matches_command(window_id, *node, *kind, event) { return false }
                matched = true;
                true
            });
        }
        commands.extend(pointer_commands);
        Some((commands, clock, pan.map(|pan| (first, pan))))
    }) else { return Vec::new() };
    apply_window_clock_caret(window_id, clock.as_ref());
    apply_ui_commands_with_canvas_pan(&mut commands, Some(pointer_id), pan, input);""")
outputs[path] = source

path, source = take("🎬️scene-intents-and-clipboard/🦀️.rs")
source = once(source, "    PointerDown { x: f32, y: f32, button: i16, modifiers: semio_ui_wgpu_events::EventModifiers },",
    "    PointerDown { x: f32, y: f32, button: i16, modifiers: semio_ui_wgpu_events::EventModifiers, read_only_canvas_pan: bool },")
outputs[path] = source

path, source = take("📋️receipts-drop-and-clipboard/🦀️.rs")
source = once(source, "    for command in commands.iter() {", """    apply_ui_commands_with_canvas_pan(commands, pointer_id, None, input);
}

#[derive(Clone, Copy)]
pub(super) struct ReadOnlyCanvasPanPress<'a> {
    pub window_id: &'a str,
    pub node: NodeId,
    pub x: f32,
    pub y: f32,
    pub tree_revision: u64,
    pub surface_generation: u64,
}

impl ReadOnlyCanvasPanPress<'_> {
    pub(super) fn matches_command(self, window_id: &str, node: NodeId, kind: semio_ui_declaration::ui::SurfaceKind, event: &semio_ui_wgpu_events::UiEvent) -> bool {
        use semio_ui_wgpu_events::{UiEvent, PointerButton};
        kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d
            && window_id == self.window_id && node == self.node
            && matches!(event, UiEvent::PointerDown { x, y, button: PointerButton::Primary, .. } if *x == self.x && *y == self.y)
    }
}

pub(super) fn apply_ui_commands_with_canvas_pan(commands: &mut Vec<semio_ui_wgpu_events::UiCommand>, pointer_id: Option<ui_render::PointerId>, pan: Option<(usize, ReadOnlyCanvasPanPress<'_>)>, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) {
    for (index, command) in commands.iter().enumerate() {""")
source = once(source, "                apply_scene_ui_command(window_id, *node, *kind, *rect, event, *click_count, pointer_id, input);",
    """                let pan = pan.filter(|(first, _)| index >= *first).map(|(_, pan)| pan);
                apply_scene_ui_command_with_canvas_pan(window_id, *node, *kind, *rect, event, *click_count, pointer_id, pan, input);""")
entry = "    if ui_document_close_pending_for(window_id) {\n        return;\n    }\n    let event = match event {"
source = once(source, entry, """    apply_scene_ui_command_with_canvas_pan(window_id, node, kind, rect, event, click_count, pointer_id, None, input);
}

fn apply_scene_ui_command_with_canvas_pan(window_id: &str, node: NodeId, kind: semio_ui_declaration::ui::SurfaceKind, rect: Rect, event: &semio_ui_wgpu_events::UiEvent, click_count: u32, pointer_id: Option<ui_render::PointerId>, pan: Option<ReadOnlyCanvasPanPress<'_>>, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) {
    if ui_document_close_pending_for(window_id) {
        return;
    }
    if pan.is_some_and(|pan| !pan.matches_command(window_id, node, kind, event)) { return }
    let event = match event {""")
source = once(source, "button: pointer_button_code(*button), modifiers: *modifiers },",
    "button: pointer_button_code(*button), modifiers: *modifiers, read_only_canvas_pan: pan.is_some() },")
source = once(source, """    if matches!(event, SceneIntentEvent::PointerDown { .. }) {
        if let Some(pointer_id) = pointer_id {""",
    """    if let Some(pan) = pan {
        if tree_revision != pan.tree_revision || surface_generation != pan.surface_generation || pointer_id.is_none() {
            return;
        }
    }
    if matches!(event, SceneIntentEvent::PointerDown { .. }) {
        if let Some(pointer_id) = pointer_id {""")
outputs[path] = source

path, source = take("🖱️scene-interaction/🦀️.rs")
assert source.count("SceneIntentEvent::PointerDown { x, y, button, modifiers }") == 4
source = source.replace("SceneIntentEvent::PointerDown { x, y, button, modifiers }", "SceneIntentEvent::PointerDown { x, y, button, modifiers, .. }")
source = once(source, "                SceneIntentEvent::PointerDown { x, y, button, modifiers, .. } => semio_renderer_wgpu_scene_render::canvas_pointer_button_into(",
    """                SceneIntentEvent::PointerDown { x, y, read_only_canvas_pan: true, .. } => semio_renderer_wgpu_scene_render::canvas_read_only_pan_pointer_down_into(
                    scene, rect, intent.pointer_id.ok_or(semio_ui_action::BoundedActionFault::ItemCredits)?,
                    window_id, intent.surface_generation, x, y, input,
                ),
                SceneIntentEvent::PointerDown { x, y, button, modifiers, .. } => semio_renderer_wgpu_scene_render::canvas_pointer_button_into(""")
outputs[path] = source

path, source = take("⌨️scene-input/🦀️.rs")
entry = """    cancel_stale_canvas_authority(window_id, &scene.host_id, document_generation, input)?;
    if down && !inner.contains(x, y) {"""
source = once(source, entry, """    canvas_pointer_button_with_access(scene, inner, pointer_id, window_id, document_generation, x, y, down, button, modifiers, false, input)
}

/// ✋ Starts the Canvas pan already admitted by the exact read-only presented press.
pub fn canvas_read_only_pan_pointer_down_into(
    scene: &UiComponentSceneNode, inner: Rect, pointer_id: ui_render::PointerId, window_id: &str, document_generation: u64,
    x: f32, y: f32, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>,
) -> Result<bool, semio_ui_action::BoundedActionFault> {
    canvas_pointer_button_with_access(scene, inner, pointer_id, window_id, document_generation, x, y, true, 0, SceneModifiers::default(), true, input)
}

fn canvas_pointer_button_with_access(
    scene: &UiComponentSceneNode, inner: Rect, pointer_id: ui_render::PointerId, window_id: &str, document_generation: u64,
    x: f32, y: f32, down: bool, button: i16, modifiers: SceneModifiers, read_only_pan: bool, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>,
) -> Result<bool, semio_ui_action::BoundedActionFault> {
    cancel_stale_canvas_authority(window_id, &scene.host_id, document_generation, input)?;
    if down && !inner.contains(x, y) {""")
source = once(source, "    let layers = if down && button == 0 {", "    let layers = if down && button == 0 && !read_only_pan {")
source = once(source, "    let pan = if down { button == 1 ||", "    let pan = if down { read_only_pan || button == 1 ||")
outputs[path] = source

assert outputs.keys() <= inputs.keys() and len(outputs) == 7
index = dict(version=1, id=name, lane="agent",
    parent=dict(name=candidate.name, sha256=parent_digest),
    bases={path: bases[path] for path in outputs},
    dependencies={path: dependencies[path] for path in outputs if path in dependencies},
    requires=["exercise read-only pan through the full presented UI chrome and router"])
members = {"stage.json": json.dumps(index, ensure_ascii=False, sort_keys=True).encode(),
           **{"tree/" + path: after.encode() for path, after in outputs.items()}}
destination = generated / (name + ".zip")
with ZipFile(destination, "x") as archive:
    for key, data in sorted(members.items()):
        archive.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
print(destination.name, digest(destination.read_bytes()))
