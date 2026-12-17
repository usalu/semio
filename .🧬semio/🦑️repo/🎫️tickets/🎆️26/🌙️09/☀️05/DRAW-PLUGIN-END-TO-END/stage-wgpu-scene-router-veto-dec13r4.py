"""🔒 Stage the read-only Canvas pointer target veto."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json

generated=Path(__file__).parent/"🗑️generated"
parent=generated/"wgpu-mounted-canvas-read-only-press-checked-candidate-dec13.zip"
assert sha256(parent.read_bytes()).hexdigest()=="6c386d5244a6cd10fe541c26bb9066b6d96059efbb71814a519ee1fb30bed093"
z=ZipFile(parent); manifest=json.loads(z.read("stage.json"))
paths=["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/🖱️accessibility-and-pointer-dispatch/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/📣️dispatch-and-overlay-api/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/⏱️tooltip-clock-and-overlay-api/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/🧭️event-model-and-focus/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/👆️cursor/🦀️.rs"]
original={p:z.read("tree/"+p) if "tree/"+p in z.namelist() else Path(p).read_bytes() for p in paths}
def replace(s,a,b):
 assert s.count(a)==1
 return s.replace(a,b)
event=original[paths[0]].decode()
needle="    pub fn dispatch_pointer(&mut self, tree: &mut UiTree, root: NodeId, pointer_id: u64, event: &UiEvent) -> Vec<UiCommand> {"
insert="""    /// 🔒 Checks the real pointer-down target without changing router or tree state.
    pub fn pointer_down_matches_scene(&self, tree: &UiTree, root: NodeId, expected: NodeId, event: &UiEvent) -> bool {
        let UiEvent::PointerDown { x, y, button: PointerButton::Primary, .. } = event else { return false };
        self.primary_press_scene_at(tree, root, *x, *y) == Some(expected)
    }

    /// 🛡️ Keeps an admitted scene pan distinct from widget capture.
    pub fn has_scene_pan_capture(&self) -> bool {
        matches!(self.capture.target, Some((_, _, CaptureKind::ScenePan)))
    }

    /// 🎯 Resolves a read-only primary press without mutating routing state.
    pub fn primary_press_scene_at(&self, tree: &UiTree, root: NodeId, x: f32, y: f32) -> Option<NodeId> {
        if self.capture.target.is_some() || self.would_dismiss_topmost_on_press(tree, x, y) { return None; }
        let target = self.pointer_down_target(tree, root, x, y)?;
        tree.node(target).filter(|node| matches!(&node.spec.0, UiNode::ComponentScene(_))).map(|_| target)
    }

    /// ✋ Captures only the admitted scene, preserving unrelated edit focus.
    pub fn dispatch_scene_only_press(&mut self, tree: &mut UiTree, root: NodeId, pointer_id: u64, event: &UiEvent, expected: NodeId) -> Vec<UiCommand> {
        if !self.pointer_down_matches_scene(tree, root, expected, event) { return Vec::new(); }
        let UiEvent::PointerDown { x, y, button, .. } = event else { return Vec::new() };
        let Some(command) = self.scene_command(tree, expected, event) else { return Vec::new() };
        self.press_origin = Some((*x, *y));
        self.note_press(*x, *y, *button);
        if let Some(node) = tree.node_mut(expected) { node.flags.set(NodeFlags::ACTIVE, true); }
        tree.mark_dirty(expected, NodeFlags::DIRTY_PAINT);
        self.capture.target = Some((pointer_id, expected, CaptureKind::ScenePan));
        vec![command]
    }

    fn pointer_down_target(&self, tree: &UiTree, root: NodeId, x: f32, y: f32) -> Option<NodeId> {
        let scroll = self.overlays.topmost().filter(|overlay| overlay.kind == OverlayKind::SelectPopup)
            .and_then(|overlay| tree.node(overlay.root).and_then(|node| node.state.select_popup).and_then(|popup| select::select_scroll_direction_at(popup, x, y)).map(|_| overlay.root));
        scroll.or_else(|| self.overlays.topmost().and_then(|overlay| self.hit_test_subtree(tree, overlay.root, x, y))).or_else(|| self.hit_test(tree, root, x, y))
    }

"""
event=replace(event,needle,insert+needle)
event=replace(event, needle+"\n        let before = self.focus.focused;", needle+"\n        if let Some((owner, id, CaptureKind::ScenePan)) = self.capture.target {\n            if owner != pointer_id { return Vec::new(); }\n            return match event {\n                UiEvent::PointerMove { .. } => self.scene_command(tree, id, event).into_iter().collect(),\n                UiEvent::PointerUp { .. } => {\n                    let command = self.scene_command(tree, id, event);\n                    self.capture.release(pointer_id);\n                    if let Some(node) = tree.node_mut(id) { node.flags.set(NodeFlags::ACTIVE, false); }\n                    tree.mark_dirty(id, NodeFlags::DIRTY_PAINT);\n                    command.into_iter().collect()\n                }\n                UiEvent::PointerCancel => {\n                    self.capture.release(pointer_id);\n                    if let Some(node) = tree.node_mut(id) { node.flags.set(NodeFlags::ACTIVE, false); }\n                    tree.mark_dirty(id, NodeFlags::DIRTY_PAINT);\n                    Vec::new()\n                }\n                _ => Vec::new(),\n            };\n        }\n        let before = self.focus.focused;")
event=replace(event,"                        CaptureKind::Drag => commands.extend(self.commit_drag(tree, root, active_id, *x, *y)),","                        CaptureKind::ScenePan => {},\n                        CaptureKind::Drag => commands.extend(self.commit_drag(tree, root, active_id, *x, *y)),")
a="""                let scroll_target = self
                    .overlays
                    .topmost()
                    .filter(|overlay| overlay.kind == OverlayKind::SelectPopup)
                    .and_then(|overlay| tree.node(overlay.root).and_then(|node| node.state.select_popup).and_then(|popup| select::select_scroll_direction_at(popup, *x, *y)).map(|_| overlay.root));
                let target = scroll_target.or_else(|| self.overlays.topmost().and_then(|overlay| self.hit_test_subtree(tree, overlay.root, *x, *y))).or_else(|| self.hit_test(tree, root, *x, *y));"""
event=replace(event,a,"                let target = self.pointer_down_target(tree, root, *x, *y);")
engine=original[paths[1]].decode()
needle="    pub fn dispatch_pointer_event(&mut self, window_id: &str, pointer_id: u64, event: UiEvent) -> Vec<UiCommand> {"
replacement="""    pub fn dispatch_pointer_event(&mut self, window_id: &str, pointer_id: u64, event: UiEvent) -> Vec<UiCommand> {
        self.dispatch_pointer_event_with_scene_guard(window_id, pointer_id, event, None)
    }

    /// 🎯 Resolves the presented router primary press target without changing it.
    pub fn primary_press_scene_at(&self, window_id: &str, _pointer_id: u64, x: f32, y: f32) -> Option<NodeId> {
        let window = self.windows.get(window_id).filter(|window| window.closing.is_none() && window.presented_ready)?;
        let tree = &window.presented_tree;
        window.presented_router.primary_press_scene_at(tree, tree.root?, x, y)
    }

    /// 🔒 Routes a primary press only when the presented router hits the expected scene.
    pub fn dispatch_pointer_event_to_scene(&mut self, window_id: &str, pointer_id: u64, event: UiEvent, expected: NodeId) -> Vec<UiCommand> {
        self.dispatch_pointer_event_with_scene_guard(window_id, pointer_id, event, Some(expected))
    }

    fn dispatch_pointer_event_with_scene_guard(&mut self, window_id: &str, pointer_id: u64, event: UiEvent, expected: Option<NodeId>) -> Vec<UiCommand> {"""
engine=replace(engine,needle,replacement)
needle="""            let Some(root) = tree.root else { return Vec::new() };
            let inline = router.flow().inline;
            router.set_control_border(self.theme.stroke_hairline);
            router.set_control_gap(self.theme.gap_standard);
            let mut commands = router.set_tree_drag_policy(tree, driver_drag, metrics.with_inline(inline));
            commands.extend(router.dispatch_pointer(tree, root, pointer_id, &event));"""
replacement="""            let Some(root) = tree.root else { return Vec::new() };
            if expected.is_some_and(|expected| !router.pointer_down_matches_scene(tree, root, expected, &event)) {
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
            }"""
engine=replace(engine,needle,replacement)
head, tail = engine.split("    fn dispatch_pointer_event_with_scene_guard(", 1)
tail=replace(tail, "            router.synchronize_retained_caret(tree, reset_caret);\n            semio_ui_wgpu_paint::sync_input_refusal_rows(tree, root);", "            if !scene_only {\n                router.synchronize_retained_caret(tree, reset_caret);\n                semio_ui_wgpu_paint::sync_input_refusal_rows(tree, root);\n            }")
engine=head+"    fn dispatch_pointer_event_with_scene_guard("+tail
prefix, engine = engine.split("    fn dispatch_pointer_event_with_scene_guard(", 1)
engine=replace(engine, "        let presented = window.presented_ready;\n        #[cfg(not(any(test, feature = \"testkit\")))]\n        if !presented {\n            return Vec::new();\n        }\n        let (commands, layout_changed) = {", "        let presented = window.presented_ready;\n        if expected.is_some() && !presented { return Vec::new(); }\n        #[cfg(not(any(test, feature = \"testkit\")))]\n        if !presented {\n            return Vec::new();\n        }\n        let (commands, layout_changed) = {")
engine=prefix+"    fn dispatch_pointer_event_with_scene_guard("+engine
overlay=original[paths[2]].decode()
a="""        let top = self.overlays.topmost()?;
        if !top.dismiss.outside_press_swallow {
            return None;
        }
        if top.veto.outside_press {
            return None;
        }
        let overlay_root = top.root;
        if self.hit_test_subtree(tree, overlay_root, x, y).is_some() {
            return None;
        }
        Some(self.close_topmost_overlay(tree))"""
b="""        if !self.would_dismiss_topmost_on_press(tree, x, y) { return None; }
        Some(self.close_topmost_overlay(tree))"""
overlay=replace(overlay,a,b)
needle="    pub(super) fn dismiss_topmost_if_outside_press(&mut self, tree: &mut UiTree, x: f32, y: f32) -> Option<Vec<UiCommand>> {"
helper="""    pub(super) fn would_dismiss_topmost_on_press(&self, tree: &UiTree, x: f32, y: f32) -> bool {
        self.overlays.topmost().is_some_and(|top| top.dismiss.outside_press_swallow && !top.veto.outside_press && self.hit_test_subtree(tree, top.root, x, y).is_none())
    }

"""
overlay=replace(overlay,needle,helper+needle)
model=replace(original[paths[3]].decode(), "pub enum CaptureKind {\n    Press,", "pub enum CaptureKind {\n    ScenePan,\n    Press,")
cursor=replace(original[paths[4]].decode(), "            CaptureKind::Press => {}", "            CaptureKind::Press | CaptureKind::ScenePan => {}")
outputs={paths[0]:event.encode(),paths[1]:engine.encode(),paths[2]:overlay.encode(),paths[3]:model.encode(),paths[4]:cursor.encode()}
index={"version":1,"id":"wgpu-scene-router-veto-dec13","lane":"agent","parent":{"name":parent.name,"sha256":sha256(parent.read_bytes()).hexdigest()},"bases":{p:manifest.get("bases",{}).get(p,sha256(original[p]).hexdigest()) for p in paths},"dependencies":{p:sha256(original[p]).hexdigest() for p in paths if p in manifest.get("outputs",{})},"requires":["native linked router tests", "compose interpreter guarded dispatch caller"]}
out=generated/"wgpu-scene-router-veto-dec13r4.zip"
with ZipFile(out,"w",compression=ZIP_DEFLATED) as result:
 result.writestr("stage.json",json.dumps(index,ensure_ascii=False,sort_keys=True)); [result.writestr("tree/"+p,outputs[p]) for p in paths]
print(out.name,sha256(out.read_bytes()).hexdigest())
