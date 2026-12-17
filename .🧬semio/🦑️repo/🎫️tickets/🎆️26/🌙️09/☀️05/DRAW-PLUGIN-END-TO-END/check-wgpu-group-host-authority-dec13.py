"""🧪 Verify staged host attachment policy against exact renderer demand and SQLite."""

from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
with ZipFile(generated / 'wgpu-group-host-authority-dec13.zip') as archive:
    manifest = json.loads(archive.read('stage.json'))
    def staged(fragment):
        """📄 Read one authoritative staged file."""
        key, = [name for name in manifest['bases'] if fragment in name]
        return archive.read('tree/' + key).decode()
    policy = json.loads(staged('/🖼️frame/🔣️.json'))['groupAttachments']
    authority = staged('/🖼️frame/🎟️attachments.rs')
    native = staged('/🚀️native-winit-app/')
    browser = staged('/🌐️browser-worker/🦀️.rs')
    test = staged('/🔬️wgpu-frame-job-unit/')
    assert 'generation,None,cx)).expect("same original same-generation successor")' in test
    for host, later in [(native, 'let result = semio_renderer_wgpu_frame_transaction::boot_runtime'),
                        (browser, 'Ok(JsValue::from(BrowserRendererBootstrap')]:
        earlier = 'gpu.configure_prepared_groups(grant.bytes, grant.copy_bytes, grant.targets)'
        assert host.index(earlier) < host.index(later, host.index(earlier))
with ZipFile(generated / 'wgpu-prepared-group-builder-dec13.zip') as archive:
    path, = [key for key in archive.namelist() if '/🧮group-measure/' in key]
    measure = archive.read(path).decode()

cases = json.loads((ticket / 'wgpu-group-host-authority-cases-dec13.json').read_text())
grant = (policy['maximumBytes'], policy['maximumCopyBytesPerFrame'], policy['maximumTargetsPerFrame'])
with sqlite3.connect(':memory:') as oracle:
    for case in cases:
        args = {**case, **policy}
        actual, = oracle.execute('''
            WITH surface AS (SELECT :width * :height * 4 AS bytes),
            footprint AS (
                SELECT bytes * (:depth + 1) + 16 * (:depth + 1) AS retained,
                       bytes * :depth * :sequences AS copied FROM surface
            )
            SELECT CASE WHEN retained <= :maximumBytes AND copied <= :maximumCopyBytesPerFrame
                             AND :depth <= :maximumTargetsPerFrame THEN retained ELSE NULL END
            FROM footprint
        ''', args).fetchone()
        assert actual == case['admittedBytes'], case
print(f'{len(cases)} host budget cases matched SQLite {sqlite3.sqlite_version}', flush=True)

native_start = native.index('                let gpu = async move {')
native_seam = native[native_start:native.index('                let result = ', native_start)].replace('                let gpu = ', '                ', 1).rstrip()
native_seam = native_seam[:-1]
browser_start = browser.index('        let grant = semio_renderer_wgpu_host_base::FRAME_GROUP_ATTACHMENT_GRANT;')
browser_end = browser.index('        Ok(JsValue::from(BrowserRendererBootstrap', browser_start)
browser_seam = browser[browser_start:browser_end]
rows = ',\n'.join('(' + ', '.join([str(case[key]) for key in ('width','height','depth','sequences')]
                                   + ['None' if case['admittedBytes'] is None else f'Some({case["admittedBytes"]})']) + ')'
                  for case in cases)
source = f'mod semio_renderer_wgpu_host_base {{\n{authority}\n}}\n'
source += f'mod measure {{\n{measure}\n}}\n'
source += f'const EXPECTED_GRANT: (u64, u64, u64) = ({grant[0]}, {grant[1]}, {grant[2]});\n'
source += 'const CASES: &[(u32, u32, u8, usize, Option<u64>)] = &[\n' + rows + '\n];\n'
source += f'''
async fn native_grant(gpu: impl std::future::Future<Output = Result<MockGpu, String>>) -> Result<MockGpu, String> {{
{native_seam}.await
}}

fn browser_grant(mut gpu: MockGpu) -> Result<MockGpu, String> {{
{browser_seam}
    Ok(gpu)
}}
'''
source += (ticket / 'check-wgpu-group-host-authority-dec13.rs').read_text()
out = generated / 'wha'
out.mkdir(exist_ok=True)
binary = out / ('w.exe' if sys.platform == 'win32' else 'w')
try:
    subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--',
                    '--edition=2024', '--test', '-A', 'dead_code', '-', '-o', str(binary)],
                   input=source, text=True, check=True)
    subprocess.run([str(binary), '--nocapture'], check=True)
finally:
    binary.unlink(missing_ok=True)
    out.rmdir()
print('host grant harness SHA-256', sha256(source.encode()).hexdigest())
