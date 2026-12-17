"""🪟️ Keep the exact primary ScenePan gesture isolated through the Shell button route."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
name = "wgpu-canvas-scene-pan-button-owner-dec13"
parent = "wgpu-mounted-canvas-scene-pan-dock-mutation-candidate-dec13"
parent_sha = "a1f27bd48cb2083c568afeeab9c6493479c31cedd6267783b1a7faf884a26a15"
packed = generated / (parent + ".zip")

def digest(data):
    return sha256(data).hexdigest()

def once(text, before, after):
    assert text.count(before) == 1, (before, text.count(before))
    return text.replace(before, after, 1)

assert digest(packed.read_bytes()) == parent_sha
bases, dependencies, edits = {}, {}, {}
with ZipFile(packed) as archive, ZipFile(generated / (parent + "-button-base-dependencies-peer.zip")) as guard:
    manifest = json.loads(archive.read("stage.json"))
    captured = json.loads(guard.read("manifest.json"))
    assert not captured["guardFailures"]
    paths = manifest["bases"].keys() | set(captured["supplemental"])
    def source(suffix):
        path, = (path for path in paths if path.endswith(suffix))
        base = captured["effective"][path]["sha256"]
        if path in manifest["bases"]:
            assert base == manifest["bases"][path]
            content = archive.read("tree/" + path)
            assert digest(content) == manifest["outputs"][path]
            dependencies[path] = digest(content)
        else:
            content = guard.read("peer/" + base)
            assert digest(content) == base
        bases[path] = base
        return path, content.decode()

    path, text = source("⚡️events/🖱️accessibility-and-pointer-dispatch/🦀️.rs")
    text = once(text, """        let UiEvent::PointerDown { x, y, button, .. } = event else { return Vec::new() };
        let Some(command) = self.scene_command(tree, expected, event) else { return Vec::new() };
        self.press_origin = Some((*x, *y));
        self.note_press(*x, *y, *button);""",
        "        let Some(command) = self.scene_command(tree, expected, event) else { return Vec::new() };")
    text = once(text, """                UiEvent::PointerUp { .. } => {
                    let command = self.scene_command(tree, id, event);""",
        """                UiEvent::PointerUp { button: PointerButton::Primary, .. } => {
                    let command = self.scene_command(tree, id, event);""")
    edits[path] = text

    path, text = source("⚙️engine/📣️dispatch-and-overlay-api/🦀️.rs")
    text = once(text, """            if expected.is_some_and(|expected| !router.pointer_down_matches_scene(tree, root, expected, &event)) {
                return Vec::new();
            }
            let inline = router.flow().inline;
            let scene_only = expected.is_some() || router.has_scene_pan_capture();
            let mut commands = if !scene_only {
                router.set_control_border(self.theme.stroke_hairline);
                router.set_control_gap(self.theme.gap_standard);
                router.set_tree_drag_policy(tree, driver_drag, metrics.with_inline(inline))
            } else { Vec::new() };
            if let Some(expected) = expected {
                commands.extend(router.dispatch_scene_only_press(tree, root, pointer_id, &event, expected));
            } else {
                commands.extend(router.dispatch_pointer(tree, root, pointer_id, &event));
            }
            if !scene_only {
                router.synchronize_retained_caret(tree, reset_caret);
                semio_ui_wgpu_paint::sync_input_refusal_rows(tree, root);
            }
            (commands, tree.take_disclosure_changed())""",
        """            if let Some(expected) = expected {
                let commands = router.dispatch_scene_only_press(tree, root, pointer_id, &event, expected);
                if commands.is_empty() { return commands; }
                (commands, false)
            } else if router.has_scene_pan_capture() {
                use semio_ui_wgpu_events::PointerButton;
                if router.capture_pointer_id() != Some(pointer_id) || !matches!(&event, UiEvent::PointerMove { .. }
                    | UiEvent::PointerUp { button: PointerButton::Primary, .. } | UiEvent::PointerCancel) { return Vec::new(); }
                let commands = router.dispatch_pointer(tree, root, pointer_id, &event);
                (commands, false)
            } else {
                let inline = router.flow().inline;
                router.set_control_border(self.theme.stroke_hairline);
                router.set_control_gap(self.theme.gap_standard);
                let mut commands = router.set_tree_drag_policy(tree, driver_drag, metrics.with_inline(inline));
                commands.extend(router.dispatch_pointer(tree, root, pointer_id, &event));
                router.synchronize_retained_caret(tree, reset_caret);
                semio_ui_wgpu_paint::sync_input_refusal_rows(tree, root);
                (commands, tree.take_disclosure_changed())
            }""")
    edits[path] = text

    path, text = source("⚙️engine/🔬️introspection-queries/🦀️.rs")
    text = once(text, "    pub fn any_pointer_capture(&self) -> Option<(&str, u64)> {",
        """    /// 🛶 Reads the exact owner of a guarded pan in one presented window.
    pub fn presented_scene_pan_capture_owner(&self, window_id: &str) -> Option<u64> {
        let window = self.windows.get(window_id).filter(|window| window.closing.is_none() && window.presented_ready)?;
        window.presented_router.has_scene_pan_capture().then(|| window.presented_router.capture_pointer_id()).flatten()
    }

    /// 🧭 Returns the requested pointer's pan window and whether another pan was observed.
    pub fn presented_scene_pan_lookup(&self, pointer_id: u64) -> (Option<&str>, bool) {
        let mut other = false;
        for window_id in self.windows.ids().map(AsRef::as_ref) {
            if let Some(owner) = self.presented_scene_pan_capture_owner(window_id) {
                if owner == pointer_id { return (Some(window_id), other); }
                other = true;
            }
        }
        (None, other)
    }

    pub fn any_pointer_capture(&self) -> Option<(&str, u64)> {""")
    edits[path] = text

    path, text = source("🧩️retained-ui-engine/📕️close-scene-pointer-and-dispatch/🦀️.rs")
    text = once(text, """        if pan.is_none() && matches!(event, UiEvent::PointerDown { .. }) {""",
        """        if pan.is_none() && matches!(event, UiEvent::PointerDown { .. }) && engine.presented_scene_pan_capture_owner(window_id).is_none() {""")
    text = once(text, "/// 📐️ The SOLVED content height of one retained surface",
        """/// 🎛️ Identifies how the held scene pan routes a button transition.
pub enum RetainedScenePanButtonRoute {
    Ordinary,
    Ignore,
    Release(String),
}

/// 📍 Resolves a button against the exact presented pan owner, including a foreign hit on its window.
pub fn route_retained_scene_pan_button(
    pointer_id: ui_render::PointerId, down: bool, button: i16, hit_window: impl FnOnce() -> Option<String>,
) -> RetainedScenePanButtonRoute {
    UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        let (window, other) = engine.presented_scene_pan_lookup(pointer_id.0);
        if let Some(window) = window {
            return if !down && button == 0 { RetainedScenePanButtonRoute::Release(window.to_owned()) } else { RetainedScenePanButtonRoute::Ignore };
        }
        if other && hit_window().is_some_and(|window| engine.presented_scene_pan_capture_owner(&window).is_some()) {
            return RetainedScenePanButtonRoute::Ignore;
        }
        RetainedScenePanButtonRoute::Ordinary
    })
}

/// 📐️ The SOLVED content height of one retained surface""")
    edits[path] = text

    path, text = source("🧩️retained-ui-engine/🦀️.rs")
    text = once(text, "    retained_pointer_capture_window, retained_scene_target,",
        "    route_retained_scene_pan_button, RetainedScenePanButtonRoute, retained_pointer_capture_window, retained_scene_target,")
    edits[path] = text

    path, text = source("🍱️view-chrome/🖱️pointer-input/🦀️.rs")
    text = once(text, """        if !down && self.input.chrome_pointer_owner.is_some_and(|owner| owner != pointer_id) {""",
        """        use semio_renderer_wgpu_ui_engine::retained_ui_engine::{route_retained_scene_pan_button, RetainedScenePanButtonRoute};
        match route_retained_scene_pan_button(pointer_id, down, button, || {
            input.hit_at(x, y).and_then(|hit| self.input.retained_hit_window(hit)).map(|(window, _)| window)
        }) {
            RetainedScenePanButtonRoute::Ordinary => {}
            RetainedScenePanButtonRoute::Ignore => return Ok(()),
            RetainedScenePanButtonRoute::Release(window_id) => {
                input.pointer_x = x;
                input.pointer_y = y;
                input.pointer_down = false;
                input.pointer_button = button;
                if let Some(body) = self.input.retained_window_body_rect(&window_id) {
                    return self.as_pointer().route_retained_pointer_press(&window_id, body, x, y, false, button, HitKind::ComponentScene, None, pointer_id, input).await;
                }
                self.as_pointer().handle_pointer_cancel_for(pointer_id, input);
                return Ok(());
            }
        }
        if !down && self.input.chrome_pointer_owner.is_some_and(|owner| owner != pointer_id) {""")
    edits[path] = text

assert edits.keys() == bases.keys()
index = dict(version=1, id=name, lane="agent",
    parent=dict(name=packed.name, sha256=parent_sha), bases=bases, dependencies=dependencies,
    requires=["exercise same-device chord, foreign pointer and physical cancel in the real presented Canvas"])
members = {"stage.json": json.dumps(index, ensure_ascii=False, sort_keys=True).encode(),
           **{"tree/" + path: after.encode() for path, after in edits.items()}}
destination = generated / (name + ".zip")
with ZipFile(destination, "x") as archive:
    for key, data in sorted(members.items()):
        archive.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
print(destination.name, digest(destination.read_bytes()))
