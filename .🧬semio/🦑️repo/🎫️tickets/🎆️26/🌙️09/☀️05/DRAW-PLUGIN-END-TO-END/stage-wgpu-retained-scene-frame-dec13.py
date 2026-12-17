"""🎞️ Stage the mounted retained scene output lifecycle in the actual frame owner."""

from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).resolve().parent
wgpu = Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu')
engine = wgpu / '⚙️engine'
slots = wgpu / '📨️scene_slots'
paths = {
    'slots': slots / '🦀️.rs',
    'effects': slots / '🎁️frame-output/🦀️.rs',
    'owner': engine / '🪟️surfaces/🚶️retained-paint-walk-and-hits/🦀️.rs',
    'mounted': engine / '🖥️frame-into-step-and-frame/🦀️.rs',
    'window': engine / '🎞️frame-step/🦀️.rs',
    'close': engine / '🏁️ui-state-and-presented-input/🦀️.rs',
}
assert all(len(str(path.resolve())) <= 256 for path in paths.values())
raw = {key: path.read_bytes() for key, path in paths.items() if key != 'effects'}
assert not paths['effects'].exists()
sources = {key: data.decode() for key, data in raw.items()}
sources['effects'] = (ticket / 'wgpu-retained-scene-frame-output-dec13.rs').read_text()

def replace(key, anchor, update, count=1):
    """🔏 Replace a unique authored span."""
    body = sources[key]
    if '\r\n' in body:
        anchor, update = (s.replace('\n', '\r\n') for s in (anchor, update))
    assert body.count(anchor) == count, (key, anchor)
    sources[key] = body.replace(anchor, update)

replace('slots', 'use semio_ui_retained_tree::tree::UiTree;', '''use semio_ui_retained_tree::tree::UiTree;

#[path = "🎁️frame-output/🦀️.rs"]
mod frame_output;
pub use frame_output::{SceneFrameEffects, SceneFrameOutput};
use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};''')
replace('slots', '    #[cfg(test)]\n    fn paint_slot(', '''    /// 🎞️ Paints into the mounted frame and may retain private effects across opportunities.
    fn paint_retained_slot_step(
        &mut self, slot: &SceneSlot<'_>, cursor: &mut ScenePaintCursor, output: &mut SceneFrameOutput,
        draw: &mut DrawList, atlas: &mut FontAtlas, icons: Option<&IconAtlas>,
        grant: RetainedCloneGrant, progress: &mut RetainedCloneProgress,
    ) -> ScenePaintStep {
        let _ = (output, grant, progress);
        self.paint_slot_step(slot, cursor, draw, atlas, icons)
    }

    /// 📋 Completes private preflight before drawing starts its append into the enclosing frame.
    fn prepare_retained_frame_step(
        &mut self, output: &mut SceneFrameOutput, grant: RetainedCloneGrant,
        progress: &mut RetainedCloneProgress,
    ) -> ScenePaintStep {
        let _ = (grant, progress);
        if output.is_empty() { ScenePaintStep::Complete } else { ScenePaintStep::Fault }
    }

    /// 📤 Transfers prepared effects to the enclosing unpublished frame after append succeeds.
    fn handoff_retained_frame(&mut self, _output: &mut SceneFrameOutput) {}

    #[cfg(test)]
    fn paint_slot(''')
replace('owner', '    pub scene_paint: ScenePaintCursor,', '''    pub scene_paint: ScenePaintCursor,
    pub scene_output: semio_ui_wgpu_hosting::scene_slots::SceneFrameOutput,''')
for key in ('mounted', 'window'):
    replace(key, '                scene_paint: ScenePaintCursor::default(),', '''                scene_paint: ScenePaintCursor::default(),
                scene_output: Default::default(),''')

replace('window', '        let fresh = window\n', '''        if window.paint_frame.as_ref().is_some_and(|frame| !frame.scene_output.is_empty()) {
            return UiFrameStep::Fault;
        }
        let fresh = window
''')
replace('mounted', '// #region engine', '''fn retire_scene_output(
    frame: &mut RetainedPaintFrame, grant: semio_framework_job::RetainedCloneGrant,
    progress: &mut semio_framework_job::RetainedCloneProgress,
) -> bool {
    if frame.scene_output.is_empty() {
        return false;
    }
    if let Some(receipt) = frame.scene_output.close_step(grant) {
        *progress = receipt;
        frame.note_progress();
    }
    true
}

// #region engine''')
replace('mounted', '''        if let Some(token) = frame.append_token {
            if target.active_retained_append_token() != Some(token) { return Ok(Default::default()); }
            let fresh = frame.owner == owner && frame.revision == window.revision && frame.theme_revision == window.theme_revision && frame.viewport_revision == window.viewport_revision && window.viewport == (viewport.w, viewport.h) && frame.viewport_origin == [viewport.x, viewport.y] && frame.interaction_epoch == window.presented_interaction_epoch;
            return if !fresh''', '''        let fresh = frame.owner == owner && frame.revision == window.revision && frame.theme_revision == window.theme_revision && frame.viewport_revision == window.viewport_revision && window.viewport == (viewport.w, viewport.h) && frame.viewport_origin == [viewport.x, viewport.y] && frame.interaction_epoch == window.presented_interaction_epoch;
        if let Some(token) = frame.append_token {
            if target.active_retained_append_token() != Some(token) { return Ok(frame.scene_output.next_close_demand()); }
            return if !fresh''')
replace('mounted', '''        if matches!(frame.phase, RetainedPaintPhase::Publish) { Ok(DrawList::retained_append_begin_demand()) } else { Ok(Default::default()) }''', '''        if !fresh || matches!(frame.phase, RetainedPaintPhase::Fault) {
            return Ok(frame.scene_output.next_close_demand());
        }
        if matches!(frame.phase, RetainedPaintPhase::Publish) {
            return if frame.scene_output.is_empty() || frame.scene_output.is_sealed() {
                Ok(DrawList::retained_append_begin_demand())
            } else {
                Ok(frame.scene_output.next_prepare_demand())
            };
        }
        Ok(Default::default())''')
replace('mounted', '''        if window.paint_frame.as_ref().and_then(|frame| frame.append_token).is_some_and(|token| target.active_retained_append_token() != Some(token)) {
            window.paint_frame = None;
            return UiFrameStep::Pending;
        }''', '''        if let Some(frame) = window.paint_frame.as_mut() {
            if frame.append_token.is_some_and(|token| target.active_retained_append_token() != Some(token)) {
                if retire_scene_output(frame, grant, progress) { return UiFrameStep::Pending; }
                let Some(frame) = window.paint_frame.take() else { return UiFrameStep::Fault };
                window.retiring_draw = Some(frame.candidate);
                return UiFrameStep::Pending;
            }
        }''')
replace('mounted', '''            if let Some(frame) = window.paint_frame.as_mut() {
                frame.node_paint.cancel_draw_route(&mut frame.candidate);
            }''', '''            if let Some(frame) = window.paint_frame.as_mut() {
                if retire_scene_output(frame, grant, progress) { return UiFrameStep::Pending; }
                frame.node_paint.cancel_draw_route(&mut frame.candidate);
            }''')
replace('mounted', '''            frame.node_paint.cancel_draw_route(&mut frame.candidate);
            if !frame.node_sync.close_step()''', '''            if retire_scene_output(frame, grant, progress) { return UiFrameStep::Pending; }
            frame.node_paint.cancel_draw_route(&mut frame.candidate);
            if !frame.node_sync.close_step()''')
replace('mounted', '''                match host.paint_slot_step(&slot, &mut frame.scene_paint, &mut frame.candidate, atlas, icons) {''', '''                match host.paint_retained_slot_step(&slot, &mut frame.scene_paint, &mut frame.scene_output,
                    &mut frame.candidate, atlas, icons, grant, progress)
                {''')
replace('mounted', '''            RetainedPaintPhase::Publish => {
                if let Some(token) = frame.append_token {''', '''            RetainedPaintPhase::Publish => {
                if !frame.scene_output.is_empty() {
                    let Some(host) = scene_host.as_deref_mut() else {
                        frame.phase = RetainedPaintPhase::Fault;
                        frame.fault_site = Some("publish-scene-host");
                        return UiFrameStep::Pending;
                    };
                    if !frame.scene_output.is_sealed() {
                        if !frame.scene_output.prepare_admitted(grant) {
                            return UiFrameStep::Pending;
                        }
                        match host.prepare_retained_frame_step(&mut frame.scene_output, grant, progress) {
                            ScenePaintStep::Pending => {}
                            ScenePaintStep::Complete => {
                                if !frame.scene_output.seal() {
                                    frame.phase = RetainedPaintPhase::Fault;
                                    frame.fault_site = Some("publish-scene-seal");
                                }
                                frame.note_progress();
                            }
                            ScenePaintStep::Fault => {
                                frame.phase = RetainedPaintPhase::Fault;
                                frame.fault_site = Some("publish-scene-preflight");
                            }
                        }
                        return UiFrameStep::Pending;
                    }
                }
                if let Some(token) = frame.append_token {''')
replace('mounted', '''                window.hit_registry = std::mem::take(&mut frame.hit_candidates);
                window.paint_census = UiFramePaintCensus::of(target).since(frame.baseline);''', '''                if !frame.scene_output.is_empty() {
                    if let Some(host) = scene_host.as_deref_mut() {
                        host.handoff_retained_frame(&mut frame.scene_output);
                    }
                    if !frame.scene_output.is_empty() {
                        frame.phase = RetainedPaintPhase::Fault;
                        frame.fault_site = Some("publish-scene-handoff");
                        return UiFrameStep::Pending;
                    }
                }
                window.hit_registry = std::mem::take(&mut frame.hit_candidates);
                window.paint_census = UiFramePaintCensus::of(target).since(frame.baseline);''')
replace('close', '''                if let Some(frame) = window.paint_frame.as_mut() {
                    frame.node_paint.cancel_draw_route''', '''                if let Some(frame) = window.paint_frame.as_mut() {
                    if !frame.scene_output.is_empty() {
                        if let Some(progress) = frame.scene_output.close_step(cx.retained_grant()) {
                            if let Err(failure) = cx.consume_retained(progress) {
                                let refusal = window.retain_layout_close_failure("Paint.CloseSceneOutput", failure.into());
                                return UiSurfaceCloseStep::Refused(refusal);
                            }
                        }
                        return UiSurfaceCloseStep::Pending;
                    }
                    frame.node_paint.cancel_draw_route''')

with ZipFile(ticket / '🗑️generated' / 'wgpu-group-renderer-composed-dec13.zip') as archive:
    manifest = json.loads(archive.read('stage.json'))
    group_append, = [name for name in manifest['bases'] if '/📥️retained-append/' in name]
    paths['append'] = Path(group_append)
    original = paths['append'].read_bytes()
    assert sha256(original).hexdigest() == manifest['bases'][group_append]
    raw['append'] = original
    sources['append'] = archive.read('tree/' + group_append).decode()
replace('append', '''                    work.local_clip = layer.clip.take();''', '''                    if let (Some(scissor), Some(group)) = (self.scissor_stack.last(), &mut layer.group) {
                        group.bounds = group.bounds.intersect(scissor);
                    }
                    work.local_clip = layer.clip.take();''')

bases = {path.as_posix(): sha256(raw[key]).hexdigest() if key in raw else None for key, path in paths.items()}
manifest = dict(version=1, id='wgpu-retained-scene-frame-dec13', lane='agent',
                title='Retain Scene Effects Through Mounted Frame Append And Handoff', bases=bases)
entries = {'stage.json': json.dumps(manifest, ensure_ascii=False).encode()}
entries.update(('tree/' + path.as_posix(), sources[key].encode()) for key, path in paths.items())
out = ticket / '🗑️generated' / 'wgpu-retained-scene-frame-dec13.zip'
with ZipFile(out, 'w', ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
with ZipFile(out) as archive:
    assert archive.testzip() is None
print(json.dumps(dict(stage=sha256(out.read_bytes()).hexdigest(), paths=len(bases)), ensure_ascii=False))
