"""🎞️ Stage the paid document viewport handoff for retained scene output."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated=Path(__file__).resolve().parent/'🗑️generated'
parent=generated/'wgpu-mounted-canvas-read-charge-candidate-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='4a426bf08f6e488508a58889f4c101830c2800a07697b29823b37175e4a164c0'
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    def select(suffix):
        entry,=(n for n in archive.namelist() if n.startswith('tree/') and n.endswith(suffix))
        return entry,archive.read(entry).decode()

    entries={
        'output':select('/📨️scene_slots/🎁️frame-output/🦀️.rs'),
        'slots':select('/📨️scene_slots/🦀️.rs'),
        'paint':select('/🖥️frame-into-step-and-frame/🦀️.rs'),
        'candidate':select('/🏁️ui-state-and-presented-input/🦀️.rs'),
        'accept':select('/🖱️scene-interaction/🦀️.rs'),
    }

def replace(source,before,after):
    assert source.count(before)==1, before
    return source.replace(before,after,1)

out=entries['output'][1]
out=replace(out,'use std::any::Any;','''use std::any::Any;
use semio_ui_theme::{geometry::Rect, Level};

/// 📐 Carries the effective document viewport across the retained scene handoff.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneFrameViewport {
    pub rect: Rect,
    pub level: Level,
}

impl SceneFrameViewport {
    /// 🎨 Pins the finite viewport that the retained paint cursor is about to use.
    pub fn from_paint(rect: Rect, level: Level) -> Option<Self> {
        (rect.x.is_finite() && rect.y.is_finite() && rect.w.is_finite() && rect.h.is_finite()
            && rect.w > 0.0 && rect.h > 0.0).then_some(Self { rect, level })
    }
}
''')
out=replace(out,'    payload: Option<Box<dyn SceneFrameEffects>>,','''    payload: Option<Box<dyn SceneFrameEffects>>,
    painted_viewport: Option<SceneFrameViewport>,''')
out=replace(out,'impl SceneFrameOutput {\n','''impl SceneFrameOutput {
    /// 🧾 Quotes the viewport slot before it is initialized by retained painting.
    pub fn viewport_capture_demand() -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1,
            maximum_copy_bytes: std::mem::size_of::<Option<SceneFrameViewport>>(),
            maximum_depth: 1, ..RetainedCloneGrant::default() }
    }

    /// 🖼️ Creates the private output with the viewport paid by its caller.
    pub fn for_paint(viewport: SceneFrameViewport) -> Self {
        Self { painted_viewport: Some(viewport), ..Self::default() }
    }

''')
out=replace(out,'    /// 📤 Transfers a prepared document payload to the enclosing acceptance path.','''    /// 📐 Reborrows each sealed payload alongside its original paint viewport.
    pub fn painted_documents_mut<T: SceneFrameEffects>(
        &mut self,
    ) -> Option<impl Iterator<Item = Option<(SceneFrameViewport, &mut T)>>> {
        if self.failed || self.retiring {
            return None;
        }
        Some(self.documents[..self.len].iter_mut().map(|document| {
            let viewport = document.painted_viewport?;
            Some((viewport, document.prepared_mut::<T>()?))
        }))
    }

    /// 📤 Transfers a prepared document payload to the enclosing acceptance path.''')
slots=replace(entries['slots'][1],
    'pub use frame_output::{SceneFrameEffects, SceneFrameOutput, SceneFrameOutputBatch};',
    'pub use frame_output::{SceneFrameEffects, SceneFrameOutput, SceneFrameOutputBatch, SceneFrameViewport};')
paint=entries['paint'][1]
paint=replace(paint,'use super::*;','''use super::*;
use semio_ui_wgpu_hosting::scene_slots::{SceneFrameOutput, SceneFrameViewport};''')
paint=replace(paint,'        let Some(frame) = window.paint_frame.as_ref() else { return Ok(Default::default()); };','''        let Some(frame) = window.paint_frame.as_ref() else {
            let ready = window.viewport == (viewport.w, viewport.h)
                && window.tree.root.and_then(|root| window.tree.node(root)).is_some_and(|node| {
                    !node.flags.contains(NodeFlags::DIRTY_LAYOUT) && !node.flags.contains(NodeFlags::SUBTREE_DIRTY)
                });
            return Ok(if ready { SceneFrameOutput::viewport_capture_demand() } else { Default::default() });
        };''')
paint=replace(paint,'        let Some(root) = window.tree.root else { return UiFrameStep::Missing };','''        if window.viewport != (viewport_width, viewport_height) { return UiFrameStep::Fault; }
        let Some(root) = window.tree.root else { return UiFrameStep::Missing };''')
paint=replace(paint,'        if window.paint_frame.is_none() {\n            let Some(layout_witness)','''        if window.paint_frame.is_none() {
            let Some(viewport) = SceneFrameViewport::from_paint(viewport, owner) else { return UiFrameStep::Fault; };
            let capture = SceneFrameOutput::viewport_capture_demand();
            if !append_admitted(grant, capture) { return UiFrameStep::Pending; }
            let Some(layout_witness)''')
paint=replace(paint,'                scene_output: Default::default(),','                scene_output: SceneFrameOutput::for_paint(viewport),')
paint=replace(paint,'                progress: 0,\n            }));\n            return UiFrameStep::Pending;','''                progress: 0,
            }));
            *progress = semio_framework_job::RetainedCloneProgress {
                copied_items: capture.maximum_items, copied_bytes: capture.maximum_copy_bytes,
                ..Default::default()
            };
            return UiFrameStep::Pending;''')
candidate=entries['candidate'][1]
candidate=replace(candidate,'        &self, input_witness: u64, source: &UiComponentSceneWitness<\'_>,\n        node_id:', '''        &self, input_witness: u64, source: &UiComponentSceneWitness<'_>,
        painted_extent: (f32, f32), node_id:''')
candidate=replace(candidate,'            && window.revision == document_revision\n            && window.sealed_input_candidate', '''            && window.revision == document_revision && window.viewport == painted_extent
            && window.sealed_input_candidate''')
accept=entries['accept'][1]
accept=replace(accept,
'''    let Some(documents) = outputs.prepared_documents_mut::<CanvasMountedFrameEffects>() else { return false };
    for document in documents {
        let Some(document) = document.filter(|d| d.prepared && !d.failed && !d.closing) else { return false };''',
'''    let Some(documents) = outputs.painted_documents_mut::<CanvasMountedFrameEffects>() else { return false };
    for document in documents {
        let Some((viewport, document)) = document.filter(|(_, d)| d.prepared && !d.failed && !d.closing) else { return false };''')
accept=replace(accept,'witness, &source, claim.node, claim.document_generation,',
    'witness, &source, (viewport.rect.w, viewport.rect.h), claim.node, claim.document_generation,')

name='wgpu-canvas-paint-viewport-dec13'
outputs={entries[k][0]:s.encode() for k,s in dict(output=out,slots=slots,paint=paint,candidate=candidate,accept=accept).items()}
bases={entry.removeprefix('tree/'):manifest['bases'][entry.removeprefix('tree/')] for entry in outputs}
dependencies={entry.removeprefix('tree/'):sha256(original.encode()).hexdigest() for entry,original in entries.values()}
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases=bases,dependencies=dependencies,
    requires=['compare the carried viewport with current Shell route authority before enabling Canvas presentation'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),**outputs}.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
