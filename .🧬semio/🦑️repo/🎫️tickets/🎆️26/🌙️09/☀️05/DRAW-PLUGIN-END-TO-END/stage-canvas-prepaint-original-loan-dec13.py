"""🪢 Stage the original caller loan and managed pre-paint slot gate."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json
p=Path(__file__).parent
g=p/"🗑️generated"
inputs=[("wgpu-document-producer-retirement-dec13","60eb8d41a921b9fa8f11d4de4155df8f710fd396528ef10e24fc3e9d2787eef6"),("wgpu-canvas-mounted-payload-install-dec13","22170fe827417473d02a1c37bd797ed2fab37bad449237a3b2090261a2b997a1")]
bodies={};bases={};deps={}
for name,digest in inputs:
 f=g/(name+".zip");assert sha256(f.read_bytes()).hexdigest()==digest
 with ZipFile(f) as z:
  m=json.loads(z.read("stage.json"))
  for path,base in m["bases"].items():
   assert path not in bodies
   bodies[path]=z.read("tree/"+path);bases[path]=base
   deps[path]={"stage":name,"sha256":sha256(bodies[path]).hexdigest()}
docpath=next(k for k in bodies if k.endswith("retained-document-consumer/🦀️.rs"))
hostpath=next(k for k in bodies if k.endswith("scene-interaction/🦀️.rs"))
def replace(s,a,b):
 assert s.count(a)==1,(a,s.count(a))
 return s.replace(a,b,1)
doc=bodies[docpath].decode()
host=bodies[hostpath].decode()
anchor="/// 🧹 Retires one source-facing document producer under its original job turn.\n"
enum="""/// 🧭 One source-owned producer opportunity at the exact retained slot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiDocumentProducerStep { Pending, Installed, Stale }

/// 🪪 Distinguishes an unrelated slot from a stale managed owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiDocumentProducerScope { Unmanaged, Managed, Stale }

"""
doc=replace(doc,anchor,enum+anchor)
anchor="pub trait UiDocumentProducerRetirement: Send {\n"
trait="""    /// 🪪 Names a managed slot before any legacy scene painter is entered.
    fn scope(&self, slot: &semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>, window_id: &str, window_generation: u64) -> UiDocumentProducerScope;

    /// 📊 Reports monotonic progress across bounded producer opportunities.
    fn progress_witness(&self) -> u64;

    /// 🪙 Advances or installs under this exact original source turn, settling retained receipts here.
    fn prepare_original_step(&mut self, slot: &semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>, output: &mut semio_ui_wgpu_hosting::scene_slots::SceneFrameOutput, window_id: &str, window_generation: u64, cx: &mut semio_framework_job::StepContext<'_>) -> Result<UiDocumentProducerStep, semio_framework_job::OriginalTurnFailure>;

"""
doc=replace(doc,anchor,anchor+trait)
anchor="    /// 🧹 Whether no pre-install producer remains in this cursor.\n"
admit="""    /// 📥 Admits the already-funded producer while preserving the original owner on refusal.
    pub fn install_producer(&mut self, incoming: &mut Option<Box<dyn UiDocumentProducerRetirement>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_job::RetainedCloneProgress>, semio_framework_value::ValueError> {
        use semio_framework_job::RetainedCloneProgress;
        if self.producer.is_some() || incoming.is_none() { return Ok(None); }
        let bytes = std::mem::size_of::<Option<Box<dyn UiDocumentProducerRetirement>>>();
        let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || !effect.performed(1)? { return Ok(None); }
        self.producer = incoming.take();
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

"""
doc=replace(doc,anchor,admit+anchor)
# Capture the grant and quote before lending the same step to the temporary scene host.
anchor="""                let mut scene_host = FrameworkSceneHost {
                    frame_effects,"""
replace_anchor="""                let viewport = semio_ui_theme::geometry::Rect { x: bounds.x, y: bounds.y, w: viewport_w, h: viewport_h };
                let Ok(demand) = engine.frame_into_next_retained_demand(window_id, viewport, owner, ctx.draw) else {
                    cursor.phase = UiDocumentFramePhase::Fault;
                    return false;
                };
                let grant = step.retained_grant();
                if demand.maximum_items > grant.maximum_items || demand.maximum_copy_bytes > grant.maximum_copy_bytes || demand.maximum_capacity_bytes > grant.maximum_capacity_bytes || demand.maximum_release_bytes > grant.maximum_release_bytes || demand.maximum_depth > grant.maximum_depth {
                    return false;
                }
                let mut scene_host = FrameworkSceneHost {
                    producer: &mut cursor.producer,
                    original_step: &mut *step,
                    frame_effects,"""
doc=replace(doc,anchor,replace_anchor)
old="""                let viewport = semio_ui_theme::geometry::Rect { x: bounds.x, y: bounds.y, w: viewport_w, h: viewport_h };
                let Ok(demand) = engine.frame_into_next_retained_demand(window_id, viewport, owner, ctx.draw) else {
                    cursor.phase = UiDocumentFramePhase::Fault;
                    return false;
                };
                let grant = step.retained_grant();
                if demand.maximum_items > grant.maximum_items || demand.maximum_copy_bytes > grant.maximum_copy_bytes || demand.maximum_capacity_bytes > grant.maximum_capacity_bytes || demand.maximum_release_bytes > grant.maximum_release_bytes || demand.maximum_depth > grant.maximum_depth {
                    return false;
                }
                let (paint, receipt) = engine.frame_into_step(window_id, viewport, owner, ctx.atlas, ctx.icons, Some(&mut scene_host), ctx.draw, grant);"""
doc=replace(doc,old,"""                let (paint, receipt) = engine.frame_into_step(window_id, viewport, owner, ctx.atlas, ctx.icons, Some(&mut scene_host), ctx.draw, grant);
                drop(scene_host);""")
host=replace(host,"pub struct FrameworkSceneHost<'ctx> {","pub struct FrameworkSceneHost<'ctx, 'job> {\n    pub producer: &'ctx mut Option<Box<dyn crate::retained_document_consumer::UiDocumentProducerRetirement>>,\n    pub original_step: &'ctx mut semio_framework_job::StepContext<'job>,")
host=replace(host,"impl semio_ui_wgpu_hosting::scene_slots::SceneHost for FrameworkSceneHost<'_> {",(p/"canvas-prepaint-original-gate-dec13.rs").read_text()+"\nimpl semio_ui_wgpu_hosting::scene_slots::SceneHost for FrameworkSceneHost<'_, '_> {")
host=replace(host,"""        let Some(effects) = output.get_mut::<CanvasMountedFrameEffects>().filter(|effects| effects.matches(slot)) else {
            return self.paint_slot_step(slot, cursor, draw, atlas, icons);
        };""","""        let already_installed = output.get_mut::<CanvasMountedFrameEffects>().is_some_and(|effects| effects.matches(slot));
        if !already_installed {
            if let Some(step) = prepare_mounted_scene_slot(self.producer, slot, output, cursor, self.window_id, self.window_generation, self.original_step) {
                return step;
            }
            return self.paint_slot_step(slot, cursor, draw, atlas, icons);
        }
        let Some(effects) = output.get_mut::<CanvasMountedFrameEffects>() else { return ScenePaintStep::Fault; };""")
out=g/"wgpu-canvas-prepaint-original-loan-dec13.zip"
manifest={"version":1,"id":"wgpu-canvas-prepaint-original-loan-dec13","lane":"agent","title":"Loan Original Turn To Managed Scene Preparation","bases":{k:bases[k] for k in (docpath,hostpath)},"dependencies":{k:deps[k] for k in (docpath,hostpath)}}
entries={"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(),"tree/"+docpath:doc.encode(),"tree/"+hostpath:host.encode()}
with ZipFile(out,"w",ZIP_DEFLATED) as z:
 for k,v in sorted(entries.items()):z.writestr(ZipInfo(k),v,compress_type=ZIP_DEFLATED)
with ZipFile(out) as z:assert z.testzip() is None
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"paths":2}))
