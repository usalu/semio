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
from zipfile import ZipFile, ZIP_DEFLATED
import json

G=t/"🗑️generated"
name="wgpu-canvas-staged-hit-custody-dec13"
commit="wgpu-canvas-final-frame-commit-dec13"
transport="wgpu-mounted-scene-transport-dec13"
ui=Path("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu")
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

p=ui/"📥️input/🦀️.rs"
src=read(p)
addon=t.joinpath("canvas-staged-hit-reservation-dec13.rs").read_text()
section,impl=addon.split("\nimpl<E> HitRegistry<E> {",1)
src=edit(src,"    resolved: Vec<HitTarget<E>>,\n    generation: u64,",'''    resolved: Vec<HitTarget<E>>,
    reservations: [Option<ReservedHit>; 16],
    next_reservation: u64,
    reservation_count: usize,
    generation: u64,''')
src=edit(src,"resolved: Vec::with_capacity(HIT_TARGET_CAPACITY), generation: 0", "resolved: Vec::with_capacity(HIT_TARGET_CAPACITY), reservations: [None; 16], next_reservation: 0, reservation_count: 0, generation: 0")
src=edit(src,"impl<E> HitRegistry<E> {",section+"\n\nimpl<E> HitRegistry<E> {"+impl.rsplit("\n}",1)[0])
src=edit(src,"    fn publish(&mut self) -> u64 {",'''    fn publish(&mut self) -> u64 {
        if self.has_reservations() {
            return self.generation;
        }''')
src=edit(src,'''    fn retire_step(&mut self) -> bool {
        self.staging.pop().is_some()
    }''','''    fn retire_step(&mut self) -> bool {
        if self.staging.pop().is_none() {
            return false;
        }
        if self.has_reservations() {
            let removed = self.staging.len();
            if let Some(slot) = self.reservations.iter_mut().find(|entry| entry.is_some_and(|entry| entry.index == removed)) {
                *slot = None;
                self.reservation_count -= 1;
            }
        }
        true
    }''')
src=edit(src,"        self.staging.pop().is_some() || self.resolved.pop().is_some()", "        self.retire_step() || self.resolved.pop().is_some()")
src=edit(src,"    /// 🏁️ Promotes the frame build's freshly minted registry",'''    /// 📥 Stages an owned hit at its paint order while keeping its rectangle inactive.
    pub fn reserve_staged_hit(&mut self, target: HitTarget<E>) -> Result<StagedHitReservation, HitTarget<E>> {
        self.hits.reserve(target)
    }

    /// 🪪 Revalidates the whole set before activating any of the staged rectangles.
    pub fn activate_staged_hits(&mut self, reservations: &[Option<StagedHitReservation>]) -> bool {
        self.hits.activate(reservations)
    }

    pub fn has_staged_hit_reservations(&self) -> bool {
        self.hits.has_reservations()
    }

    /// 🏁️ Promotes the frame build's freshly minted registry''')
put(p,src)

p=ui/"📨️scene_slots/🎁️frame-output/🦀️.rs"
src=read(p,commit)
src=edit(src,"    fn prepared_mut<T: SceneFrameEffects>",'''    /// 🔍 Reborrows a sealed effect owner at its enclosing frame handoff.
    pub fn prepared_mut<T: SceneFrameEffects>''')
put(p,src)

p=i/"🖱️scene-interaction/🦀️.rs"
src=read(p,commit)
src=edit(src,'''        if let Some(effects) = self.frame_effects.as_mut() {
            effects.push_prepared(output);
        }''','''        let Some(effects) = self.frame_effects.as_mut() else { return };
        if !effects.admit_document() { return; }
        if let Some(canvas) = output.prepared_mut::<CanvasMountedFrameEffects>() {
            let Some(reservations) = canvas.prepared_hits() else {
                effects.reject_document();
                return;
            };
            if !self.input.activate_staged_hits(&reservations) {
                effects.reject_document();
                return;
            }
        }
        effects.push_prepared(output);''')
src=edit(src,"    fn acceptance_update(&self) -> Option<&semio_renderer_wgpu_scene_state::CanvasSceneUpdate>;",'''    fn acceptance_update(&self) -> Option<&semio_renderer_wgpu_scene_state::CanvasSceneUpdate>;

    fn staged_hit(&self) -> Option<semio_ui_wgpu_input::StagedHitReservation>;''')
src=edit(src,"    fn prepared_updates(&mut self)",'''    pub(super) fn prepared_hits(&self) -> Option<[Option<semio_ui_wgpu_input::StagedHitReservation>; CANVAS_FRAME_SLOTS]> {
        if !self.prepared || self.failed || self.closing || self.len == 0 {
            return None;
        }
        let mut hits = [None; CANVAS_FRAME_SLOTS];
        for (index, payload) in self.slots[..self.len].iter().enumerate() {
            hits[index] = Some(payload.as_ref()?.staged_hit()?);
        }
        Some(hits)
    }

    fn prepared_updates(&mut self)''')
src=edit(src,"        effects.paint_slot(slot, cursor, &mut ctx, grant, progress)",'''        let painted = effects.paint_slot(slot, cursor, &mut ctx, grant, progress);
        if matches!(painted, ScenePaintStep::Fault) {
            if let Some(effects) = self.frame_effects.as_mut() {
                effects.reject_document();
            }
        }
        painted''')
put(p,src)

p=w/"🧠️app-runtime/🦀️.rs"
src=read(p,transport)
src=edit(src,"                if complete {\n                    let input_candidate = match",'''                if complete {
                    if interaction.input.has_staged_hit_reservations() {
                        return FrameBuildBoundaryStep::Fault("retained frame still owns an inactive scene hit");
                    }
                    let input_candidate = match''')
put(p,src)

assert sources.keys()==bases.keys()
with ZipFile(G/(name+".zip"),"w",ZIP_DEFLATED) as z:
    z.writestr("stage.json",json.dumps(dict(version=1,id=name,lane="agent",title="Preserve Canvas Hit Order Until Document Handoff",bases=bases,dependencies=prerequisites),ensure_ascii=False,indent=2))
    for p,src in sources.items():
        z.writestr("tree/"+p,src)
(G/(name+"-scope.json")).write_text(json.dumps(dict(snapshot="1797043018788-000000-g1-server",paths=bases),ensure_ascii=False))
print(len(bases),digest((G/(name+".zip")).read_bytes()))
