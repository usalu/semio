"""📤 Stage the offscreen export cut without modifying shared sources."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import json

ticket = Path(__file__).resolve().parent
engine = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine')
icon = engine / '🧱️elements/🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export'
paths = {
    'scene': icon / '🎬️scene/🦀️.rs',
    'gpu': icon / '🧊️gpu/🦀️.rs',
    'shell': engine / '🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/📤️icon-export/🦀️.rs',
}
expected = {
    'scene': '115269eb9ff3bcb204adb2a83a14e007035b55c3c3ab3508cc3014438dfd2c55',
    'gpu': 'b28c0f661ba028bf9cdcc71642ef85be0a62825c8ede88d7933c95bcc1e53ca7',
    'shell': '561b10a6e845bd57a78b24daca840594d3f915ee5538308107dbe7a3ff14fa73',
}
assert all(len(str(path.resolve())) <= 256 for path in paths.values())
raw = {name: path.read_bytes() for name, path in paths.items()}
assert all(sha256(raw[name]).hexdigest() == expected[name] for name in paths)
capture = ticket / '🗑️generated' / 'wgpu-group-renderer-peer-dec13.zip'
with ZipFile(capture) as archive:
    manifest = json.loads(archive.read('manifest.json'))
    for key, path in paths.items():
        name = path.as_posix()
        assert manifest['live'][name] == expected[key]
        old = manifest['entries'].get(name)
        entry = max([event for event in manifest['matches'] if event['path'] == name] + ([old] if old else []),
                    key=lambda event: event['hlc'])
        assert entry['operation'] == 'put'
        digest = entry['sha256']
        if digest != expected[key]:
            assert key == 'scene'
            peer = archive.read('peer/' + digest)
            assert sha256(peer).hexdigest() == digest
            assert b'use crate::request::{icon_render_shadow_profile,' in peer
            raw[key] = peer
            expected[key] = digest
sources = {name: data.decode() for name, data in raw.items()}

def replace(name, old, new):
    """🔏 Replace a unique source anchor."""
    assert sources[name].count(old) == 1, (name, old)
    sources[name] = sources[name].replace(old, new)

replace('scene', '    input: Option<PreparedRenderInput>,', '    group_cut: Option<semio_ui_prepared::PreparedGroupPhysicalCut>,\n    preparation_started: bool,\n    input: Option<PreparedRenderInput>,')
replace('scene', '            input: None,', '            group_cut: None,\n            preparation_started: false,\n            input: None,')
replace('scene', '    pub fn cancel(&mut self) {', '''    /// 📐 Binds the offscreen device cut before any preparation work.
    pub fn set_group_cut(&mut self, cut: Option<semio_ui_prepared::PreparedGroupPhysicalCut>) -> Result<(), &'static str> {
        if self.preparation_started { return Err("icon export preparation already started"); }
        self.group_cut = cut;
        Ok(())
    }

    pub fn cancel(&mut self) {''')
replace('scene', '        if self.phase == Phase::Complete {\n            return Ok(true);', '        self.preparation_started = true;\n        if self.phase == Phase::Complete {\n            return Ok(true);')
replace('scene', '                match PreparedRenderJob::try_new(input) {', '''                let prepared = match self.group_cut {
                    Some(cut) => PreparedRenderJob::try_new_with_group_cut(input, cut),
                    None => PreparedRenderJob::try_new(input),
                };
                match prepared {''')
replace('gpu', '''        let gate = PreparedRenderGate::default();''', '''        Self::from_offscreen(gpu, packet)
    }

    /// 📤 Transfers the same offscreen context that supplied the preparation cut.
    #[expect(clippy::result_large_err, reason = "Refusal returns the exact packet for bounded retirement.")]
    pub fn from_offscreen(mut gpu: GpuContext, packet: PreparedRenderPacket) -> Result<Self, IconGpuPngRejected> {
        let gate = PreparedRenderGate::default();''')
replace('gpu', '        let mut gpu = match source.offscreen(width, height) {', '        let gpu = match source.offscreen(width, height) {')
replace('shell', '            rendering: None, gpu_rejected: None,', '            offscreen: None, rendering: None, gpu_rejected: None,')
replace('shell', '''            Phase::Load => {
                let Some(answer)''', '''            Phase::Load => {
                if self.format == IconExportFormat::Png && self.source.is_none() {
                    if let Some(initializing) = self.initializing.as_ref() {
                        let Some(answer) = initializing.take() else { return Ok(()) };
                        self.initializing = None;
                        match answer {
                            Ok(mut source) => {
                                let grant = semio_renderer_wgpu_host_base::FRAME_GROUP_ATTACHMENT_GRANT;
                                match source.configure_prepared_groups(grant.bytes, grant.copy_bytes, grant.targets) {
                                    Ok(()) => self.source = Some(Box::new(source)),
                                    Err(fault) => self.fail(fault),
                                }
                            },
                            Err(fault) => self.fail(fault),
                        }
                    } else {
                        self.initializing = Some(ShellDetached::spawn(GpuContext::headless(1, 1)));
                    }
                    return Ok(());
                }
                let Some(answer)''')
replace('shell', '''                        Ok(preparation) => { self.preparing = Some(Box::new(preparation)); self.phase = Phase::Prepare; }''', '''                        Ok(mut preparation) => {
                            let (width, height) = preparation.dimensions();
                            let offscreen = self.source.as_deref().expect("accepted device").offscreen(width, height);
                            match offscreen {
                                Ok(gpu) => {
                                    let result = preparation.set_group_cut(gpu.prepared_group_cut());
                                    self.preparing = Some(Box::new(preparation));
                                    match result {
                                        Ok(()) => { self.offscreen = Some(Box::new(gpu)); self.phase = Phase::Prepare; }
                                        Err(fault) => self.fail(fault),
                                    }
                                }
                                Err(fault) => { self.preparing = Some(Box::new(preparation)); self.fail(fault); }
                            }
                        }''')
start = sources['shell'].index('        if self.source.is_none() {', sources['shell'].index('    pub fn device(&mut self)'))
end = sources['shell'].index('        let Some(packet)', start)
assert sources['shell'][start:end].endswith('        let (width, height) = scene.dimensions();\n')
sources['shell'] = sources['shell'][:start] + sources['shell'][end:]
replace('shell', '        let Some(packet) = scene.take_packet() else { return self.fail("icon export packet was already transferred") };', '''        let Some(gpu) = self.offscreen.take() else { return self.fail("icon export offscreen device was missing") };
        let Some(packet) = scene.take_packet() else { return self.fail("icon export packet was already transferred") };''')
replace('shell', '        match IconGpuPngExport::new(self.source.as_deref().expect("accepted device"), width, height, packet) {', '        match IconGpuPngExport::from_offscreen(*gpu, packet) {')
replace('shell', '''            if let Ok(source) = answer {
                self.source = Some(Box::new(source));
            }''', '''            drop(answer);''')
replace('shell', '''        if let Some(preparing) = self.preparing.as_mut() {''', '''        if self.offscreen.take().is_some() { return Ok(false); }
        if let Some(preparing) = self.preparing.as_mut() {''')
replace('shell', '            && self.scene.is_none() && self.initializing.is_none() && self.source.is_none() && self.rendering.is_none()', '            && self.scene.is_none() && self.initializing.is_none() && self.source.is_none() && self.offscreen.is_none() && self.rendering.is_none()')
replace('shell', '    pub rendering: Option<Box<IconGpuPngExport>>,', '    offscreen: Option<Box<GpuContext>>,\n    pub rendering: Option<Box<IconGpuPngExport>>,')

manifest = dict(version=1, id='wgpu-offscreen-group-cut-reconciled-dec13', lane='agent', title='Bind Export Preparation To Its Offscreen Device', bases={paths[k].as_posix(): expected[k] for k in paths})
out = ticket / '🗑️generated' / 'wgpu-offscreen-group-cut-reconciled-dec13.zip'
out.parent.mkdir(exist_ok=True)
with ZipFile(out, 'w', ZIP_DEFLATED) as archive:
    archive.writestr('stage.json', json.dumps(manifest, ensure_ascii=False))
    for key, path in paths.items(): archive.writestr('tree/' + path.as_posix(), sources[key])
with ZipFile(out) as archive: assert archive.testzip() is None
print(json.dumps({'stage': sha256(out.read_bytes()).hexdigest(), 'paths': len(paths)}))
