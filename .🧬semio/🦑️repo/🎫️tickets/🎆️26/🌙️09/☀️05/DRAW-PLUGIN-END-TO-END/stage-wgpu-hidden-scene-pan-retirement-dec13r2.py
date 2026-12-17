"""🫥 Stage accepted-hide ScenePan retirement through existing terminal ownership."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json

g=Path(__file__).parent/"🗑️generated"
parent=g/"wgpu-mounted-canvas-scene-pan-dock-reuse-candidate-dec13.zip"
expected="709d9b60"
assert sha256(parent.read_bytes()).hexdigest().startswith(expected)
z=ZipFile(parent); manifest=json.loads(z.read("stage.json"))
keys=["accessibility-and-pointer-dispatch/🦀️.rs","ui-state-and-presented-input/🦀️.rs","canvas-gestures-input-kit-and-chrome/🦀️.rs","🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/🦀️.rs","🎯️chrome-ledger/🦀️.rs"]
paths=[]
for key in keys:
 names=[n for n in z.namelist() if n.startswith("tree/") and n.endswith(key)]; assert len(names)==1,(key,names); paths.append(names[0][5:])
original={p:z.read("tree/"+p) for p in paths}
def rep(s,a,b):
 assert s.count(a)==1,(a[:100],s.count(a)); return s.replace(a,b)
event=original[paths[0]].decode(); needle="    pub fn has_scene_pan_capture(&self) -> bool {"
helper="""    /// 🫥 Returns the pointer in a scene-only pan capture.
    pub fn scene_pan_pointer(&self) -> Option<u64> {
        match self.capture.target { Some((pointer, _, CaptureKind::ScenePan)) => Some(pointer), _ => None }
    }

    /// 🫥 Retires a ScenePan capture after a successful hide.
    pub fn retire_hidden_scene_pan(&mut self, tree: &mut UiTree) {
        let Some((pointer_id, node, CaptureKind::ScenePan)) = self.capture.target else { return };
        self.capture.release(pointer_id);
        if let Some(retained) = tree.node_mut(node) { retained.flags.set(NodeFlags::ACTIVE, false); }
        tree.mark_dirty(node, NodeFlags::DIRTY_PAINT);
    }

"""
event=rep(event,needle,helper+needle)
ui=original[paths[1]].decode(); needle="    /// ✅️ Swaps bounded move-owned tree/router revisions only after the matching pixels are accepted."
helper="""    /// 🫥 Checks the sealed visibility witness for an exact surface.
    pub fn candidate_hides_presented_window(&self, witness: u64, window_id: &str) -> bool {
        let Some(token) = self.windows.token(window_id) else { return false };
        self.sealed_visibility_candidate.as_ref().is_some_and(|candidate| candidate.witness == witness && candidate.surfaces.iter().flatten().any(|(surface, visible)| *surface == token && !*visible))
    }

    /// 🫥 Reads a presented ScenePan without changing capture.
    pub fn presented_scene_pan_pointer(&self, window_id: &str) -> Option<u64> {
        let window = self.windows.get(window_id).filter(|window| window.closing.is_none() && window.presented_ready)?;
        window.presented_router.scene_pan_pointer()
    }

"""
ui=rep(ui,needle,helper+needle)
ui=rep(ui,"                let presented_changed = window.presented_router.suspend_clock(&mut window.presented_tree);", "                window.presented_router.retire_hidden_scene_pan(&mut window.presented_tree);\n                let presented_changed = window.presented_router.suspend_clock(&mut window.presented_tree);")
gesture=original[paths[2]].decode(); needle="pub fn request_canvas_pointer_gesture_cancel_for_host(host_id: &str) {"
helper="""/// 🫥 Requests one exact pan's original terminal step after its surface hides.
pub fn request_hidden_canvas_pan_cancel(pointer_id: ui_render::PointerId, window_id: &str, host_id: &str, generation: u64) {
    CANVAS_GESTURE.with(|cell| {
        if let Some(active) = cell.borrow_mut().get_mut(pointer_id).filter(|active| active.window_id == window_id && active.host_id == host_id && active.document_generation == generation && active.kind == CanvasGestureKind::Pan) {
            active.cancellation_requested = true;
        }
    });
}

"""
gesture=rep(gesture,needle,helper+needle)
state=original[paths[3]].decode(); state=rep(state,"    canvas_active_utility, canvas_layers_utility, canvas_scene_layers, render_placeholder, request_canvas_pointer_gesture_cancel_for_host,","    canvas_active_utility, canvas_layers_utility, canvas_scene_layers, render_placeholder, request_canvas_pointer_gesture_cancel_for_host, request_hidden_canvas_pan_cancel,")
ledger=original[paths[4]].decode()
held="""#[derive(Default)]
struct HiddenScenePanRetirement { slots: [Option<semio_renderer_wgpu_contracts::ScenePointerOwner>; SCENE_POINTER_OWNER_CAPACITY] }
static HIDDEN_SCENE_PAN_RETIREMENT: WorkerCell<HiddenScenePanRetirement> = WorkerCell::new(Default::default);

/// 🫥 Whether accepted hidden ScenePan owners await their funded retirement.
pub fn hidden_scene_pan_retirement_pending() -> bool {
    HIDDEN_SCENE_PAN_RETIREMENT.with(|cell| cell.borrow().slots.iter().any(Option::is_some))
}

"""
ledger=rep(ledger,"//#region 🎯️ChromeLedger",held+"//#region 🎯️ChromeLedger")
ledger=rep(ledger,"            let scene_intents = intent_cell.borrow();","            let mut scene_intents = intent_cell.borrow_mut();")
ledger=rep(ledger,"                let rebased: [Option<Option<NodeId>>; SCENE_POINTER_OWNER_CAPACITY] = std::array::from_fn(|index| {", "                let hidden_pan: [bool; SCENE_POINTER_OWNER_CAPACITY] = std::array::from_fn(|index| owners.slots.get(index).is_some_and(|owner| engine.candidate_hides_presented_window(witness, &owner.target.window_id) && engine.presented_scene_pan_pointer(&owner.target.window_id) == Some(owner.pointer_id.0)));\n                let rebased: [Option<Option<NodeId>>; SCENE_POINTER_OWNER_CAPACITY] = std::array::from_fn(|index| {")
a="""                owners.slots.retain_mut(|owner| {
                    let rebase = rebased[index];
                    index += 1;
                    match rebase {"""
b="""                owners.slots.retain_mut(|owner| {
                    let rebase = rebased[index];
                    index += 1;
                    let target = &owner.target;
                    if hidden_pan[index - 1] {
                        scene_intents.cancel_pointer(owner.pointer_id, std::slice::from_ref(owner));
                        semio_renderer_wgpu_scene_state::request_hidden_canvas_pan_cancel(owner.pointer_id, &target.window_id, &target.host_id, target.window_generation);
                        return false;
                    }
                    match rebase {"""
ledger=rep(ledger,a,b)
a="""                if !engine.acknowledge_presented_input_after_checked(witness, context, validate, present)? {
                    return Ok(false);
                }
                let mut index = 0;
                owners.slots.retain_mut(|owner| {
                    let rebase = rebased[index];
                    index += 1;
                    let target = &owner.target;
                    if hidden_pan[index - 1] {
                        scene_intents.cancel_pointer(owner.pointer_id, std::slice::from_ref(owner));
                        semio_renderer_wgpu_scene_state::request_hidden_canvas_pan_cancel(owner.pointer_id, &target.window_id, &target.host_id, target.window_generation);
                        return false;
                    }
                    match rebase {
                        None => true,
                        Some(Some(node)) => {
                            owner.target.node = node;
                            true
                        }
                        Some(None) => false,
                    }
                });
                Ok(true)"""
b="""                HIDDEN_SCENE_PAN_RETIREMENT.with(|cell| {
                    let mut held = cell.borrow_mut();
                    let needed = hidden_pan.iter().filter(|hidden| **hidden).count();
                    if held.slots.iter().filter(|slot| slot.is_none()).count() < needed { return Ok(false); }
                    if !engine.acknowledge_presented_input_after_checked(witness, context, validate, present)? {
                        return Ok(false);
                    }
                    let mut index = 0;
                    let mut slot = 0;
                    while slot < owners.slots.len() {
                        let rebase = rebased[index];
                        let hidden = hidden_pan[index];
                        index += 1;
                        if hidden {
                            let owner = owners.slots.remove(slot);
                            scene_intents.cancel_pointer(owner.pointer_id, std::slice::from_ref(&owner));
                            let target = &owner.target;
                            semio_renderer_wgpu_scene_state::request_hidden_canvas_pan_cancel(owner.pointer_id, &target.window_id, &target.host_id, target.window_generation);
                            let Some(free) = held.slots.iter_mut().find(|entry| entry.is_none()) else { unreachable!("retirement capacity was admitted") };
                            *free = Some(owner);
                        } else {
                            match rebase {
                                None => slot += 1,
                                Some(Some(node)) => { owners.slots[slot].target.node = node; slot += 1; }
                                Some(None) => { owners.slots.remove(slot); }
                            }
                        }
                    }
                    Ok(true)
                })"""
ledger=rep(ledger,a,b)
outputs=dict(zip(paths,[event.encode(),ui.encode(),gesture.encode(),state.encode(),ledger.encode()]))
index={"version":1,"id":"wgpu-hidden-scene-pan-retirement-dec13","lane":"agent","parent":{"name":parent.name,"sha256":sha256(parent.read_bytes()).hexdigest()},"bases":{p:manifest["bases"][p] for p in paths},"dependencies":{p:sha256(original[p]).hexdigest() for p in paths},"requires":["test accepted hide, rejected presentation, queued intents and terminal retry through real UI"]}
out=g/"wgpu-hidden-scene-pan-retirement-dec13r2.zip"
with ZipFile(out,"w",compression=ZIP_DEFLATED) as result:
 result.writestr("stage.json",json.dumps(index,ensure_ascii=False,sort_keys=True)); [result.writestr("tree/"+p,outputs[p]) for p in paths]
print(out.name,sha256(out.read_bytes()).hexdigest())
