"""🎞️ Charge viewport custody only on a nonempty scene output about to seal."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated=Path(__file__).resolve().parent/'🗑️generated'
parent=generated/'wgpu-mounted-canvas-dispatch-order-candidate-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='0aa37df4cc552bba925837cc293c6cdb4d38a59e571a3d10d1bd7c508febde46'
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    def select(suffix):
        entry,=(n for n in archive.namelist() if n.startswith('tree/') and n.endswith(suffix))
        return entry,archive.read(entry).decode()

    entries={
        'output':select('/📨️scene_slots/🎁️frame-output/🦀️.rs'),
        'paint':select('/🖥️frame-into-step-and-frame/🦀️.rs'),
    }

def replace(source,before,after):
    assert source.count(before)==1, before
    return source.replace(before,after,1)

out=entries['output'][1]
start=out.index('    /// 🖼️ Creates the private output')
end=out.index('    pub fn is_empty(',start)
out=out[:start]+'''    /// 🔒 Uses only the viewport quote after private output preparation has completed.
    pub fn seal_for_paint(&mut self, viewport: SceneFrameViewport, grant: RetainedCloneGrant) -> Option<RetainedCloneProgress> {
        let demand = Self::viewport_capture_demand();
        if self.is_empty() || self.is_sealed() || !covers(grant, demand) || !self.seal() { return None; }
        self.painted_viewport = Some(viewport);
        Some(RetainedCloneProgress { copied_items: demand.maximum_items,
            copied_bytes: demand.maximum_copy_bytes, ..RetainedCloneProgress::default() })
    }

    /// 📋 Quotes the child preparation and the retained viewport slot together.
    pub fn painted_prepare_demand(&self) -> Option<RetainedCloneGrant> {
        let mut demand = self.next_prepare_demand();
        if !self.is_empty() && !self.is_sealed() && !self.retiring {
            let capture = Self::viewport_capture_demand();
            demand.maximum_items = demand.maximum_items.checked_add(capture.maximum_items)?;
            demand.maximum_copy_bytes = demand.maximum_copy_bytes.checked_add(capture.maximum_copy_bytes)?;
            demand.maximum_depth = demand.maximum_depth.max(capture.maximum_depth);
        }
        Some(demand)
    }

    /// 🪙 Lends the child preparation its share while retaining the viewport quote.
    pub fn painted_prepare_grant(&self, grant: RetainedCloneGrant) -> Option<RetainedCloneGrant> {
        if self.is_empty() || self.is_sealed() || self.retiring || !covers(grant, self.painted_prepare_demand()?) {
            return None;
        }
        let capture = Self::viewport_capture_demand();
        Some(RetainedCloneGrant { maximum_items: grant.maximum_items - capture.maximum_items,
            maximum_copy_bytes: grant.maximum_copy_bytes - capture.maximum_copy_bytes, ..grant })
    }

'''+out[end:]
paint=entries['paint'][1]
paint=replace(paint,'''        let Some(frame) = window.paint_frame.as_ref() else {
            let ready = window.viewport == (viewport.w, viewport.h)
                && window.tree.root.and_then(|root| window.tree.node(root)).is_some_and(|node| {
                    !node.flags.contains(NodeFlags::DIRTY_LAYOUT) && !node.flags.contains(NodeFlags::SUBTREE_DIRTY)
                });
            return Ok(if ready { SceneFrameOutput::viewport_capture_demand() } else { Default::default() });
        };''','''        let Some(frame) = window.paint_frame.as_ref() else { return Ok(Default::default()); };''')
paint=replace(paint,'                Ok(frame.scene_output.next_prepare_demand())',
    '                frame.scene_output.painted_prepare_demand().ok_or(semio_ui_draw_contract::RetainedOutputError::Capacity)')
paint=replace(paint,'''        if window.paint_frame.is_none() {
            let Some((scene_output, receipt)) = SceneFrameOutput::for_paint(painted_viewport, grant) else { return UiFrameStep::Pending; };''','''        if window.paint_frame.is_none() {''')
paint=replace(paint,'                scene_output,','                scene_output: Default::default(),')
paint=replace(paint,'            *progress = receipt;\n            return UiFrameStep::Pending;', '            return UiFrameStep::Pending;')
paint=replace(paint,'''                        if !frame.scene_output.prepare_admitted(grant) {
                            return UiFrameStep::Pending;
                        }
                        match host.prepare_retained_frame_step(&mut frame.scene_output, grant, progress)''','''                        let Some(child_grant) = frame.scene_output.painted_prepare_grant(grant) else {
                            return UiFrameStep::Pending;
                        };
                        match host.prepare_retained_frame_step(&mut frame.scene_output, child_grant, progress)''')
paint=replace(paint,'''                                if !frame.scene_output.seal() {
                                    frame.phase = RetainedPaintPhase::Fault;
                                    frame.fault_site = Some("publish-scene-seal");
                                }
                                frame.note_progress();''','''                                let capture = SceneFrameOutput::viewport_capture_demand();
                                let next = progress.copied_items.checked_add(capture.maximum_items)
                                    .zip(progress.copied_bytes.checked_add(capture.maximum_copy_bytes));
                                match next {
                                    Some((items, bytes)) if items <= grant.maximum_items && bytes <= grant.maximum_copy_bytes => {
                                        if frame.scene_output.seal_for_paint(painted_viewport, capture).is_some() {
                                            progress.copied_items = items;
                                            progress.copied_bytes = bytes;
                                        } else {
                                            frame.phase = RetainedPaintPhase::Fault;
                                            frame.fault_site = Some("publish-scene-seal");
                                        }
                                    }
                                    _ => {
                                        frame.phase = RetainedPaintPhase::Fault;
                                        frame.fault_site = Some("publish-scene-receipt");
                                    }
                                }
                                frame.note_progress();''')

name='wgpu-canvas-viewport-seal-charge-dec13'
outputs={entries[k][0]:s.encode() for k,s in dict(output=out,paint=paint).items()}
bases={entry.removeprefix('tree/'):manifest['bases'][entry.removeprefix('tree/')] for entry in outputs}
dependencies={entry.removeprefix('tree/'):sha256(original.encode()).hexdigest() for entry,original in entries.values()}
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases=bases,dependencies=dependencies,
    requires=['prove current Shell viewport authority before final Canvas activation'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),**outputs}.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
