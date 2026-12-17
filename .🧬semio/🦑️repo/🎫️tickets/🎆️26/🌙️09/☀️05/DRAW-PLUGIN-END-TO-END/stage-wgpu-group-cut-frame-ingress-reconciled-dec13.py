"""🎞️ Capture one GPU attachment cut at frame admission."""

from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).resolve().parent
engine = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine')
wgpu = engine / '🎯️targets/🧊️wgpu'
paths = {
    'frame': wgpu / '🧊️renderer/🧾️frame-build/🦀️.rs',
    'job': wgpu / '🧵️frame-job/🦀️.rs',
    'host': wgpu / '🪟️winit-app/🎞️frame-generation-and-os-host/🦀️.rs',
    'tests': engine / '🧪️tests/🔬️wgpu-frame-job-unit/🦀️.rs',
}
assert all(len(str(path.resolve())) <= 256 for path in paths.values())
raw = {name: path.read_bytes() for name, path in paths.items()}
capture = ticket / '🗑️generated' / 'wgpu-group-runtime-current-peer-dec13.zip'
with ZipFile(capture) as archive:
    peer = json.loads(archive.read('manifest.json'))
    test_path = paths['tests'].as_posix()
    assert sha256(raw['tests']).hexdigest() == peer['live'][test_path]
    current = max((event for event in peer['matches'] if event['path'] == test_path),
                  key=lambda event: event['hlc'], default=peer['entries'][test_path])
    assert current['operation'] == 'put'
    upstream = archive.read('peer/' + current['sha256'])
    assert sha256(upstream).hexdigest() == current['sha256']
    raw['tests'] = upstream
sources = {name: body.decode() for name, body in raw.items()}

def replace(name, old, updated, count=1):
    """🔏 Apply an anchored source transformation."""
    source = sources[name]
    if old not in source:
        old, updated = (body.replace('\n', '\r\n') for body in (old, updated))
    assert source.count(old) == count, (name, old)
    sources[name] = source.replace(old, updated)

cut_type = 'Option<semio_ui_prepared::PreparedGroupPhysicalCut>'
replace('frame', 'pub fn into_preparation(self) -> AppFramePreparation {',
        f'pub fn into_preparation(self, group_cut: {cut_type}) -> AppFramePreparation {{')
replace('frame', '        let (job, job_rejected) = match semio_ui_prepared::PreparedRenderJob::try_new(input) {',
        '''        let prepared = match group_cut {
            Some(cut) => semio_ui_prepared::PreparedRenderJob::try_new_with_group_cut(input, cut),
            None => semio_ui_prepared::PreparedRenderJob::try_new(input),
        };
        let (job, job_rejected) = match prepared {''')
replace('job', '    preview_sequence: u64,\n    phase: ActiveFramePhase,',
        f'    preview_sequence: u64,\n    group_cut: {cut_type},\n    phase: ActiveFramePhase,')
replace('job', 'presentation_generation:generation, preview_sequence: 0, phase,',
        'presentation_generation:generation, preview_sequence: 0, group_cut: None, phase,')
replace('job', 'frame.into_preparation()', 'frame.into_preparation(self.group_cut)', 2)
for input_type in ('FrameBuildInputs', '&FrameBuildInputs'):
    replace('job', f'inputs:{input_type},presentation_generation:Generation,cx:',
            f'inputs:{input_type},presentation_generation:Generation,group_cut:{cut_type},cx:')
replace('job', 'self.poll_runtime_unit(&runtime,&inputs,presentation_generation,cx)',
        'self.poll_runtime_unit(&runtime,&inputs,presentation_generation,group_cut,cx)')
replace('job', '                job.presentation_generation = presentation_generation;\n',
        '                job.presentation_generation = presentation_generation;\n                job.group_cut = group_cut;\n')
replace('host', '            let inputs=self.runtime.frame_inputs(semio_renderer_wgpu_host_base::app_now_ms());\n',
        '            let inputs=self.runtime.frame_inputs(semio_renderer_wgpu_host_base::app_now_ms());\n'
        '            let group_cut = self.presenter.gpu.prepared_group_cut();\n')
replace('host', 'frame_build.poll_runtime_on_original_caller(runtime, inputs, generation, cx)',
        'frame_build.poll_runtime_on_original_caller(runtime, inputs, generation, group_cut, cx)')
replace('tests', 'build.into_preparation()', 'build.into_preparation(None)', 2)
replace('tests', 'handle.poll_runtime_unit(&runtime,&inputs,generation,cx)',
        'handle.poll_runtime_unit(&runtime,&inputs,generation,None,cx)')

manifest = dict(version=1, id='wgpu-group-cut-frame-ingress-reconciled-dec13', lane='agent',
                title='Carry The Live GPU Attachment Cut Into Frame Preparation',
                bases={paths[name].as_posix(): sha256(original).hexdigest() for name, original in raw.items()})
entries = {'stage.json': json.dumps(manifest, ensure_ascii=False).encode()}
entries.update(('tree/' + path.as_posix(), sources[name].encode()) for name, path in paths.items())
output = ticket / '🗑️generated' / 'wgpu-group-cut-frame-ingress-reconciled-dec13.zip'
with ZipFile(output, 'w', ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
with ZipFile(output) as archive:
    assert archive.testzip() is None
print(json.dumps(dict(stage=sha256(output.read_bytes()).hexdigest(), paths=len(paths)), ensure_ascii=False))
