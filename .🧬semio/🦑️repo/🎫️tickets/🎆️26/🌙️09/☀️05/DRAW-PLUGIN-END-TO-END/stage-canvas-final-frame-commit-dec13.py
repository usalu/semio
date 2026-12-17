from pathlib import Path
import re
r=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine")
i=r/"🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu"
s=r/"🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging"
w=r/"🎯️targets/🧊️wgpu/🧊️renderer"
t=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END")
def dump(p,regex,margin=4):
 a=p.read_text().splitlines(); ns=[n for n,l in enumerate(a) if re.search(regex,l)]; print(p.relative_to(r) if p.is_relative_to(r) else p)
 last=-1
 for n in ns:
  start=max(last,n-margin,0); end=min(n+margin+1,len(a)); print("\n".join(f"{j+1}: {a[j]}" for j in range(start,end))); last=end

from hashlib import sha256
import json
from zipfile import ZipFile, ZIP_DEFLATED

G=t/"🗑️generated"
name="wgpu-canvas-final-frame-commit-dec13"
transport="wgpu-mounted-scene-transport-dec13"
state="wgpu-scene-owned-camera-alarm-dec13"
ui=Path("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu")
registry=r/"🎯️targets/🧊️wgpu/🎭️scene-state"
driver=r/"🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/🧯️surface-state-and-retirement/🦀️.rs"
bases={}
sources={}
prerequisites={}

def digest(data):
    return sha256(data).hexdigest()

def read(p,stage=None):
    k=str(p)
    raw=p.read_bytes() if p.exists() else None
    h=digest(raw) if raw is not None else None
    if stage:
        with ZipFile(G/(stage+".zip")) as z:
            expected=json.loads(z.read("stage.json"))["bases"][k]
            assert h==expected,(k,h,expected)
            raw=z.read("tree/"+k)
            prerequisites[k]=dict(stage=stage,sha256=digest(raw))
    bases[k]=h
    return raw.decode()

def edit(src,old,new,n=1):
    assert src.count(old)==n,(old,src.count(old),n)
    return src.replace(old,new)

def put(p,src):
    assert str(p) in bases
    sources[str(p)]=src

p=ui/"📨️scene_slots/🎁️frame-output/🦀️.rs"
src=read(p,transport)
src=edit(src,"    /// 🧾 Quotes host preparation while the candidate is still private.",'''    fn prepared_mut<T: SceneFrameEffects>(&mut self) -> Option<&mut T> {
        if !self.sealed || self.retiring {
            return None;
        }
        (self.payload.as_deref_mut()? as &mut dyn Any).downcast_mut()
    }

    /// 🧾 Quotes host preparation while the candidate is still private.''')
src=edit(src,"    /// 📤 Transfers a prepared document payload",'''    /// 🔍 Reborrows each sealed document in paint order for final acceptance.
    pub fn prepared_documents_mut<T: SceneFrameEffects>(
        &mut self,
    ) -> Option<impl Iterator<Item = Option<&mut T>>> {
        if self.failed || self.retiring {
            return None;
        }
        Some(self.documents[..self.len].iter_mut().map(SceneFrameOutput::prepared_mut::<T>))
    }

    /// 📤 Transfers a prepared document payload''')
put(p,src)

p=registry/"🎬️canvas-frame-acceptance/🦀️.rs"
src=read(p,state)
src=edit(src,"    pub dispatch_pending: bool,\n","")
src=edit(src,"#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum CanvasSceneAdmission",'''/// 🧺 Borrows the exact prepared owners without moving their allocations.
#[derive(Default)]
pub struct CanvasSceneUpdates<'a> {
    entries: [Option<&'a mut CanvasSceneUpdate>; MAX_SCENES],
    len: usize,
}

impl<'a> CanvasSceneUpdates<'a> {
    pub fn push(&mut self, update: &'a mut CanvasSceneUpdate) -> Result<(), CanvasSceneAdmission> {
        let slot = self.entries.get_mut(self.len).ok_or(CanvasSceneAdmission::Capacity)?;
        *slot = Some(update);
        self.len += 1;
        Ok(())
    }

    fn iter(&self) -> impl Iterator<Item = &CanvasSceneUpdate> {
        self.entries[..self.len].iter().filter_map(Option::as_deref)
    }

    fn iter_mut(&mut self) -> impl Iterator<Item = &mut CanvasSceneUpdate> {
        self.entries[..self.len].iter_mut().filter_map(Option::as_deref_mut)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasSceneAdmission''')
src=edit(src,"updates: &[CanvasSceneUpdate]", "updates: &CanvasSceneUpdates<'_>")
src=edit(src,"updates.len() > MAX_SCENES", "!camera_deadline_ms.is_finite()")
src=edit(src,"    retiring_host: Option<&str>,\n) -> Result", "    retiring_host: Option<&str>, camera_deadline_ms: f64,\n) -> Result")
src=edit(src,"    if states.closing || !camera_deadline_ms.is_finite() {",'''    if !camera_deadline_ms.is_finite() {
        return Err(CanvasSceneAdmission::Invalid);
    }
    if states.closing {''')
src=edit(src,"updates[..index].iter().any", "updates.iter().take(index).any")
src=edit(src," || update.dispatch_pending","")
src=edit(src,"    if owner.host_id.len() > SCENE_SURFACE_ID_BYTE_CAPACITY {",'''    if owner.host_id.len() > SCENE_SURFACE_ID_BYTE_CAPACITY
        || owner.surface_id.len() > SCENE_SURFACE_ID_BYTE_CAPACITY
    {''')
src=edit(src,"        let framing_changed = update.revision != current.revision;",'''        if update.controller.as_ref().is_some_and(|id| id.is_empty() || id.len() > SCENE_SURFACE_ID_BYTE_CAPACITY) {
            return Err(CanvasSceneAdmission::Capacity);
        }
        let framing_changed = update.revision != current.revision;''')
src=edit(src,"fn apply_update(states: &mut AdmittedSurfaceMap<SceneSurfaceState>, update: &mut CanvasSceneUpdate) {",'''fn apply_update(states: &mut AdmittedSurfaceMap<SceneSurfaceState>, update: &mut CanvasSceneUpdate, camera_deadline_ms: f64) {''')
src=edit(src,"        update.dispatch_pending = true;", "        state.pending_canvas_camera_deadline = Some(camera_deadline_ms);")
src=edit(src,"    states: &mut AdmittedSurfaceMap<SceneSurfaceState>, updates: &mut [CanvasSceneUpdate],\n    retiring_host: Option<&str>, present: impl FnOnce() -> Result<(), E>,",'''    states: &mut AdmittedSurfaceMap<SceneSurfaceState>, updates: &mut CanvasSceneUpdates<'_>,
    retiring_host: Option<&str>, camera_deadline_ms: f64, present: impl FnOnce() -> Result<(), E>,''')
src=edit(src,"validate_batch(states, updates, retiring_host)", "validate_batch(states, updates, retiring_host, camera_deadline_ms)")
src=edit(src,"    for update in updates {\n        apply_update(states, update);","    for update in updates.iter_mut() {\n        apply_update(states, update, camera_deadline_ms);")
src=edit(src,"    updates: &mut [CanvasSceneUpdate], present: impl FnOnce() -> Result<(), E>,",'''    updates: &mut CanvasSceneUpdates<'_>, platform_now_ms: f64, present: impl FnOnce() -> Result<(), E>,''')
src=edit(src,"    if updates.is_empty() {","    if updates.len == 0 {")
src=edit(src,"accept_batch(&mut states, updates, retiring, present)", "accept_batch(&mut states, updates, retiring, platform_now_ms + 120.0, present)")
src += "\n" + t.joinpath("canvas-scene-update-retirement-dec13.rs").read_text()
put(p,src)

p=registry/"🦀️.rs"
src=read(p,state)
src=edit(src,"CanvasSceneAcceptance, CanvasSceneAdmission, CanvasSceneBase, CanvasSceneUpdate};","CanvasSceneAcceptance, CanvasSceneAdmission, CanvasSceneBase, CanvasSceneUpdate, CanvasSceneUpdates};")
src=edit(src,"            state.canvas_framing_revision = None;","            state.canvas_framing_revision = None;\n            state.pending_canvas_camera_deadline = None;")
put(p,src)

src=read(driver,state)
src=edit(src,"    pub pending_canvas_camera_deadline: Option<f64>,","    pub(crate) pending_canvas_camera_deadline: Option<f64>,")
put(driver,src)

for path in [
    r/"🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/📷️scene-camera-dispatch/🦀️.rs",
    r/"🧱️elements/🎞️Scenes/⏱️camera/🦀️.rs",
]:
    put(path,read(path,state))

p=i/"🖱️scene-interaction/🦀️.rs"
src=read(p,transport)
hook='''    fn paint_retained_slot_step(
        &mut self,
        slot: &semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>,
        cursor: &mut semio_ui_wgpu_hosting::scene_slots::ScenePaintCursor,
        output: &mut semio_ui_wgpu_hosting::scene_slots::SceneFrameOutput,
        draw: &mut semio_ui_draw_contract::DrawList,
        atlas: &mut semio_ui_text::FontAtlas,
        icons: Option<&semio_ui_draw_contract::IconAtlas>,
        grant: semio_framework_job::RetainedCloneGrant,
        progress: &mut semio_framework_job::RetainedCloneProgress,
    ) -> semio_ui_wgpu_hosting::scene_slots::ScenePaintStep {
        use semio_ui_wgpu_hosting::scene_slots::ScenePaintStep;
        let Some(effects) = output.get_mut::<CanvasMountedFrameEffects>().filter(|effects| effects.matches(slot)) else {
            return self.paint_slot_step(slot, cursor, draw, atlas, icons);
        };
        match cursor.bind(slot.node) {
            Ok(true) => {}
            Ok(false) => return ScenePaintStep::Pending,
            Err(_) => return ScenePaintStep::Fault,
        }
        let viewport_height = draw.screen_height();
        let mut ctx = framework_widget_context(draw, None, atlas, icons, self.input, self.theme, self.scroll_offsets, self.collapsed_sections, self.open_selects, None, viewport_height);
        effects.paint_slot(slot, cursor, &mut ctx, grant, progress)
    }

'''
marker="    fn admit_retained_frame_handoff(&mut self)"
src=edit(src,marker,hook+marker)
owner=t/"canvas-mounted-frame-effects-dec13.rs"
aggregate=owner.read_text().split("\n",1)[1]
aggregate=edit(aggregate,"pub trait CanvasMountedPayload: Any + Send {",'''pub trait CanvasMountedPayload: Any + Send {
    /// 🪪 Reborrows the exact private state assembled during scene preparation.
    fn acceptance_update(&self) -> Option<&semio_renderer_wgpu_scene_state::CanvasSceneUpdate>;

    fn acceptance_update_mut(&mut self) -> Option<&mut semio_renderer_wgpu_scene_state::CanvasSceneUpdate>;''')
start=aggregate.index("    /// 🔓 Transfers a prepared scene")
end=aggregate.index("\n}\n",start)
aggregate=aggregate[:start]+'''    pub fn matches(&self, slot: &semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>) -> bool {
        self.slots.iter().flatten().any(|payload| payload.matches_slot(slot))
    }

    fn prepared_updates(&mut self) -> Option<impl Iterator<Item = Option<&mut semio_renderer_wgpu_scene_state::CanvasSceneUpdate>>> {
        if !self.prepared || self.failed || self.closing || self.len == 0 {
            return None;
        }
        Some(self.slots[..self.len].iter_mut().map(|slot| slot.as_mut()?.acceptance_update_mut()))
    }'''+aggregate[end:]
aggregate=edit(aggregate,"impl SceneFrameEffects for CanvasMountedFrameEffects {",'''impl SceneFrameEffects for CanvasMountedFrameEffects {
    fn prepare_step(&mut self, grant: RetainedCloneGrant) -> (Result<bool, ()>, RetainedCloneProgress) {
        CanvasMountedFrameEffects::prepare_step(self, grant)
    }
''')
aggregate=edit(aggregate,"        } else { payload.next_close_demand() }",'''        } else if let Some(demand) = payload.acceptance_update().and_then(|update| update.next_close_demand()) {
            demand
        } else {
            payload.next_close_demand()
        }''')
aggregate=edit(aggregate,'''        let (empty, progress) = self.slots[index].as_deref_mut().expect("occupied scene slot").close_step(grant);''','''        let payload = self.slots[index].as_deref_mut().expect("occupied scene slot");
        if let Some(update) = payload.acceptance_update_mut().filter(|update| update.next_close_demand().is_some()) {
            return (false, update.close_step(grant).unwrap_or_default());
        }
        let (empty, progress) = payload.close_step(grant);''')
aggregate=edit(aggregate,"RetainedCloneProgress { released_bytes: demand.maximum_release_bytes,","RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes,")
bridge=t/"canvas-final-frame-commit-bridge-dec13.rs"
src += "\nmod canvas_mounted_frame_effects {\n"+aggregate+"\n"+bridge.read_text()+"\n}\n"
src += "pub use canvas_mounted_frame_effects::{CanvasMountedFrameEffects, CanvasMountedPayload, CanvasFrameCommitError, commit_prepared_canvas_frame};\npub use semio_renderer_wgpu_scene_state::next_canvas_camera_wake_ms;\n"
put(p,src)

p=w/"🖥️frame-presentation/🎬️present-step-inner/🦀️.rs"
src=read(p,transport)
src=edit(src,'''                if !cursor.frame.frame_effects.is_empty() {
                    cursor.phase = AppPresentPhase::Aborted;
                    return Err("prepared frame scene effects require platform acceptance".to_owned());
                }
''',"")
old='''                let result = semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(shell)
                    .acknowledge_presented_input_after(input, input_candidate, || {
                        if self.gpu.prepared_present_step(gate_acknowledgement.packet(), gpu_cursor)? {
                            Ok(())
                        } else {
                            Err("prepared GPU final opportunity did not complete".to_owned())
                        }
                    });
                match result {
                    Ok(false) => return Ok(AppPresentStep::Pending),
                    Err(error) => {
                        drop(gate_acknowledgement);
                        drop(raster_release);
                        cursor.frame.packet = self.gate.abort_pending();
                        cursor.phase = AppPresentPhase::Aborted;
                        return Err(format!("prepared frame submit step: {error}"));
                    }
                    Ok(true) => {}
                }'''
new='''                use semio_renderer_wgpu_ui_engine::scene_interaction::{commit_prepared_canvas_frame, CanvasFrameCommitError};
                let result = semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(shell)
                    .acknowledge_presented_input_after(input, input_candidate, || {
                        commit_prepared_canvas_frame(&mut cursor.frame.frame_effects, app_now_ms(), || {
                            if self.gpu.prepared_present_step(gate_acknowledgement.packet(), gpu_cursor)? {
                                Ok(())
                            } else {
                                Err("prepared GPU final opportunity did not complete".to_owned())
                            }
                        })
                    });
                match result {
                    Ok(false) | Err(CanvasFrameCommitError::Pending) => return Ok(AppPresentStep::Pending),
                    Err(error) => {
                        drop(gate_acknowledgement);
                        drop(raster_release);
                        cursor.frame.packet = self.gate.abort_pending();
                        cursor.phase = AppPresentPhase::Aborted;
                        if matches!(error, CanvasFrameCommitError::Superseded) {
                            return Ok(AppPresentStep::Pending);
                        }
                        return Err(format!("prepared frame commit step: {error:?}"));
                    }
                    Ok(true) => {}
                }'''
src=edit(src,old,new)
put(p,src)

p=w/"🛎️frame-actions/🎮️interaction-state/🦀️.rs"
src=read(p)
src=edit(src,'''        let touch_ms = [world_touch::next_deadline_ms(), text_touch::next_deadline_ms()].into_iter().flatten().min_by(f64::total_cmp);
        world_touch::merge_wake(chrome, monotonic_now_seconds, wall_now_ms, touch_ms)''','''        let event_ms = [
            world_touch::next_deadline_ms(),
            text_touch::next_deadline_ms(),
            semio_renderer_wgpu_ui_engine::scene_interaction::next_canvas_camera_wake_ms(wall_now_ms),
        ].into_iter().flatten().min_by(f64::total_cmp);
        world_touch::merge_wake(chrome, monotonic_now_seconds, wall_now_ms, event_ms)''')
put(p,src)

assert sources.keys()==bases.keys()
with ZipFile(G/(name+".zip"),"w",ZIP_DEFLATED) as z:
    z.writestr("stage.json",json.dumps(dict(version=1,id=name,lane="agent",title="Commit Typed Canvas State With The Presented Surface",bases=bases,dependencies=prerequisites),ensure_ascii=False,indent=2))
    for p,src in sources.items():
        z.writestr("tree/"+p,src)
(G/(name+"-scope.json")).write_text(json.dumps(dict(snapshot="1797043018788-000000-g1-server",paths=bases),ensure_ascii=False))
print(len(bases),digest((G/(name+".zip")).read_bytes()))
