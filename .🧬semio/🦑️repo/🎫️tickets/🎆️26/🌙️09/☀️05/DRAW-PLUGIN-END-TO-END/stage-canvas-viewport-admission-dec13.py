"""🎫️ Admit the viewport at the boundary that owns its paid metadata."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated=Path(__file__).resolve().parent/'🗑️generated'
parent=generated/'wgpu-mounted-canvas-paint-viewport-candidate-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='8c7cf6c2013c14bbdcf4c4a947d5ad5c956c87851fe4f32cbdea134cb542f0b8'
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    def select(suffix):
        entry,=(n for n in archive.namelist() if n.startswith('tree/') and n.endswith(suffix))
        return entry,archive.read(entry).decode()

    entries={
        'output':select('/📨️scene_slots/🎁️frame-output/🦀️.rs'),
        'paint':select('/🖥️frame-into-step-and-frame/🦀️.rs'),
        'accept':select('/🖱️scene-interaction/🦀️.rs'),
    }

def replace(source,before,after):
    assert source.count(before)==1, before
    return source.replace(before,after,1)

out=entries['output'][1]
out=replace(out,'    pub rect: Rect,\n    pub level: Level,','    rect: Rect,\n    level: Level,')
out=replace(out,
    '            && rect.w > 0.0 && rect.h > 0.0).then_some(Self { rect, level })\n    }',
    '''            && rect.w > 0.0 && rect.h > 0.0
            && (rect.x + rect.w).is_finite() && (rect.y + rect.h).is_finite()).then_some(Self { rect, level })
    }

    pub fn rect(self) -> Rect { self.rect }

    pub fn level(self) -> Level { self.level }''')
out=replace(out,'''    /// 🖼️ Creates the private output with the viewport paid by its caller.
    pub fn for_paint(viewport: SceneFrameViewport) -> Self {
        Self { painted_viewport: Some(viewport), ..Self::default() }
    }''','''    /// 🖼️ Creates the private output only under a grant for its viewport.
    pub fn for_paint(viewport: SceneFrameViewport, grant: RetainedCloneGrant) -> Option<(Self, RetainedCloneProgress)> {
        let demand = Self::viewport_capture_demand();
        if !covers(grant, demand) { return None; }
        let output = Self { painted_viewport: Some(viewport), ..Self::default() };
        let progress = RetainedCloneProgress { copied_items: demand.maximum_items,
            copied_bytes: demand.maximum_copy_bytes, ..RetainedCloneProgress::default() };
        Some((output, progress))
    }''')
paint=entries['paint'][1]
paint=replace(paint,'        let semio_ui_theme::geometry::Rect { x: offset_x, y: offset_y, w: viewport_width, h: viewport_height } = viewport;',
    '''        let Some(painted_viewport) = SceneFrameViewport::from_paint(viewport, owner) else { return UiFrameStep::Fault; };
        let semio_ui_theme::geometry::Rect { x: offset_x, y: offset_y, w: viewport_width, h: viewport_height } = viewport;''')
paint=replace(paint,'''        self.set_viewport(window_id, viewport_width, viewport_height);
        self.publish_overlay_origins(window_id);
        let overlay_chrome = self.retained_overlay_chrome(window_id);''','''        let Some(surface) = self.windows.token(window_id) else { return UiFrameStep::Missing };
        self.set_viewport(window_id, viewport_width, viewport_height);
        let Some(window) = self.windows.get(window_id).filter(|window| window.closing.is_none()) else { return UiFrameStep::Missing };
        if window.viewport != (viewport_width, viewport_height) { return UiFrameStep::Fault; }
        self.publish_overlay_origins(window_id);
        let overlay_chrome = self.retained_overlay_chrome(window_id);''')
paint=replace(paint,'''        let theme = self.theme;
        let Some(surface) = self.windows.token(window_id) else { return UiFrameStep::Missing };
        let presentation =''','''        let theme = self.theme;
        let presentation =''')
paint=replace(paint,'        if window.viewport != (viewport_width, viewport_height) { return UiFrameStep::Fault; }\n        let Some(root)', '        let Some(root)')
paint=replace(paint,'''            let Some(viewport) = SceneFrameViewport::from_paint(viewport, owner) else { return UiFrameStep::Fault; };
            let capture = SceneFrameOutput::viewport_capture_demand();
            if !append_admitted(grant, capture) { return UiFrameStep::Pending; }''',
    '''            let Some((scene_output, receipt)) = SceneFrameOutput::for_paint(painted_viewport, grant) else { return UiFrameStep::Pending; };''')
paint=replace(paint,'                scene_output: SceneFrameOutput::for_paint(viewport),','                scene_output,')
paint=replace(paint,'''            *progress = semio_framework_job::RetainedCloneProgress {
                copied_items: capture.maximum_items, copied_bytes: capture.maximum_copy_bytes,
                ..Default::default()
            };''','''            *progress = receipt;''')
accept=replace(entries['accept'][1],'(viewport.rect.w, viewport.rect.h)',
    '(viewport.rect().w, viewport.rect().h)')

name='wgpu-canvas-viewport-admission-dec13'
outputs={entries[k][0]:s.encode() for k,s in dict(output=out,paint=paint,accept=accept).items()}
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
