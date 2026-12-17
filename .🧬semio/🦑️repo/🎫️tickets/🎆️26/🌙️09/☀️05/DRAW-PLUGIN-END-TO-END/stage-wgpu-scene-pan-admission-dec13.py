"""🧷 Reconcile scene capture when the bounded input queue refuses a Canvas button."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
name = "wgpu-canvas-scene-pan-admission-dec13"
parent = "wgpu-mounted-canvas-scene-pan-dock-reuse-candidate-dec13"
parent_sha = "709d9b60efebfdc51308f049259d1e8a27c3ddcc8d55d4ef17720ec7bb245793"
packed = generated / (parent + ".zip")

def digest(data):
    return sha256(data).hexdigest()

def once(text, before, after):
    assert text.count(before) == 1, (before, text.count(before))
    return text.replace(before, after, 1)

assert digest(packed.read_bytes()) == parent_sha
bases, dependencies, edits = {}, {}, {}
with ZipFile(packed) as archive, ZipFile(generated / (parent + "-scene-pan-dock-final-peer.zip")) as guard:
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

    path, text = source("⚡️events/🖱️accessibility-and-pointer-dispatch/🦀️.rs")
    text = once(text, """    pub fn has_scene_pan_capture(&self) -> bool {
        matches!(self.capture.target, Some((_, _, CaptureKind::ScenePan)))
    }""", """    pub fn has_scene_pan_capture(&self) -> bool {
        self.scene_pan_capture().is_some()
    }

    /// 🪪 Reads both identities carried by a guarded pan.
    pub fn scene_pan_capture(&self) -> Option<(u64, NodeId)> {
        match self.capture.target {
            Some((pointer, node, CaptureKind::ScenePan)) => Some((pointer, node)),
            _ => None,
        }
    }""")
    edits[path] = text

    path, text = source("⚙️engine/🔬️introspection-queries/🦀️.rs")
    text = once(text, """        let window = self.windows.get(window_id).filter(|window| window.closing.is_none() && window.presented_ready)?;
        window.presented_router.has_scene_pan_capture().then(|| window.presented_router.capture_pointer_id()).flatten()
    }

    /// 🧭 Returns the requested pointer's pan window""", """        self.presented_scene_pan_capture(window_id).map(|(owner, _)| owner)
    }

    /// 🪟 Reads the presented pan's pointer and retained node.
    pub fn presented_scene_pan_capture(&self, window_id: &str) -> Option<(u64, NodeId)> {
        let window = self.windows.get(window_id).filter(|window| window.closing.is_none() && window.presented_ready)?;
        window.presented_router.scene_pan_capture()
    }

    /// 🧭 Returns the requested pointer's pan window""")
    edits[path] = text

    path, text = source("🎬️scene-intents-and-clipboard/🦀️.rs")
    text = once(text, """impl SceneIntentQueue {
    pub fn push(""", """impl SceneIntentQueue {
    /// 📥 Checks admission before changing the retained pointer owner.
    pub fn check_push(&self, window_id: &str, host_id: &str) -> Result<(), semio_ui_action::BoundedActionFault> {
        if window_id.len() > SCENE_INTENT_ID_BYTES || host_id.len() > SCENE_INTENT_ID_BYTES {
            return Err(semio_ui_action::BoundedActionFault::StringCredits);
        }
        if self.len == SCENE_INTENT_CAPACITY {
            return Err(semio_ui_action::BoundedActionFault::ItemCredits);
        }
        Ok(())
    }

    pub fn push(""")
    text = once(text, """        if window_id.len() > SCENE_INTENT_ID_BYTES || host_id.len() > SCENE_INTENT_ID_BYTES {
            return Err(semio_ui_action::BoundedActionFault::StringCredits);
        }
        if self.len == SCENE_INTENT_CAPACITY {
            return Err(semio_ui_action::BoundedActionFault::ItemCredits);
        }
        let generation = self.next_generation;""", """        self.check_push(window_id, host_id)?;
        let generation = self.next_generation;""")
    edits[path] = text

    path, text = source("🧩️retained-ui-engine/📋️receipts-drop-and-clipboard/🦀️.rs")
    start = text.index("pub(super) fn apply_ui_commands_with_canvas_pan(")
    end = text.index("pub struct RetainedInputSubmission", start)
    apply = text[start:end]
    apply = once(apply, ") {\n    for (index, command)", ") -> bool {\n    let mut admitted_pan = false;\n    for (index, command)")
    assert apply.count("                    return;")==2
    apply = apply.replace("                    return;", "                    return admitted_pan;")
    apply = once(apply,
        "                apply_scene_ui_command_with_canvas_pan(window_id, *node, *kind, *rect, event, *click_count, pointer_id, pan, input);",
        """                let queued = apply_scene_ui_command_with_canvas_pan(window_id, *node, *kind, *rect, event, *click_count, pointer_id, pan, input);
                admitted_pan |= pan.is_some() && queued;""")
    apply = once(apply, "    drive_scene_interaction_step(input);\n}", "    drive_scene_interaction_step(input);\n    admitted_pan\n}")
    text = text[:start] + apply + text[end:]
    start = text.index("fn apply_scene_ui_command_with_canvas_pan(")
    end = text.index("//#endregion RetainedEngineCutover", start)
    route = text[start:end]
    route = once(route, ") {\n    if ui_document_close_pending_for", ") -> bool {\n    if ui_document_close_pending_for")
    route = route.replace("return;", "return false;").replace("{ return }", "{ return false }").replace("_ => return,", "_ => return false,")
    route = once(route, """    if matches!(event, SceneIntentEvent::PointerDown { .. }) {
        if let Some(pointer_id) = pointer_id {""",
        """    if matches!(event, SceneIntentEvent::PointerDown { .. }) {
        if let Err(fault) = SCENE_INTENTS.with(|cell| cell.borrow().check_push(window_id, &host_id)) {
            input.record_action_fault(fault);
            return false;
        }
        if let Some(pointer_id) = pointer_id {""")
    route = once(route, """    if let Err(fault) = SCENE_INTENTS.with(|cell| cell.borrow_mut().push(tree_revision, surface_generation, pointer_id, window_id, &host_id, node, kind, rect, event, driver_drag)) {
        input.record_action_fault(fault);
    }""", """    if let Err(fault) = SCENE_INTENTS.with(|cell| cell.borrow_mut().push(tree_revision, surface_generation, pointer_id, window_id, &host_id, node, kind, rect, event, driver_drag)) {
        input.record_action_fault(fault);
        if matches!(event, SceneIntentEvent::PointerUp { .. }) {
            if let Some(pointer_id) = pointer_id {
                if kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d {
                    super::cancel_scene_pointer(pointer_id, input);
                    semio_renderer_wgpu_scene_render::cancel_canvas_pointer_gesture_for(pointer_id, input);
                } else {
                    release_scene_pointer(pointer_id);
                }
            }
        }
        return false;
    }""")
    route = once(route, "            release_scene_pointer(pointer_id);\n        }\n    }\n}\n",
        "            release_scene_pointer(pointer_id);\n        }\n    }\n    true\n}\n")
    edits[path] = text[:start] + route + text[end:]

    path, text = source("🧩️retained-ui-engine/📕️close-scene-pointer-and-dispatch/🦀️.rs")
    text = once(text, """    apply_ui_commands_with_canvas_pan(&mut commands, Some(pointer_id), pan, input);
    commands
}""",
        """    let admitted_pan = apply_ui_commands_with_canvas_pan(&mut commands, Some(pointer_id), pan, input);
    if let Some((_, pan)) = pan.filter(|_| !admitted_pan) {
        UI_ENGINE.with(|cell| {
            let mut engine = cell.borrow_mut();
            if engine.surface_generation(window_id) == Some(pan.surface_generation)
                && engine.presented_scene_pan_capture(window_id) == Some((pointer_id.0, pan.node)) {
                engine.dispatch_pointer_event(window_id, pointer_id.0, UiEvent::PointerCancel);
            }
        });
    }
    commands
}""")
    edits[path] = text

assert edits.keys() == bases.keys()
index = dict(version=1, id=name, lane="agent",
    parent=dict(name=packed.name, sha256=parent_sha), bases=bases, dependencies=dependencies,
    requires=["exercise rejection with the actual retained router and serialized scene intent queue"])
members = {"stage.json": json.dumps(index, ensure_ascii=False, sort_keys=True).encode(),
           **{"tree/" + path: after.encode() for path, after in edits.items()}}
destination = generated / (name + ".zip")
with ZipFile(destination, "x") as archive:
    for key, data in sorted(members.items()):
        archive.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
print(destination.name, digest(destination.read_bytes()))
