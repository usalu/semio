"""🧪 Verify staged input and platform commit order and exercise the exact guard methods."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
bases = {}
outputs = {}
for ident in ('wgpu-present-commit-authority-dec13', 'wgpu-final-present-input-commit-dec13'):
    with ZipFile(generated / (ident + '.zip')) as archive:
        assert archive.testzip() is None
        for key, base in json.loads(archive.read('stage.json'))['bases'].items():
            assert key not in bases or (bases[key] == base and any(x in key for x in ('/🛡️presentation-gate/', '/🎬️present-step-inner/')))
            bases[key] = base
            outputs[key] = archive.read('tree/' + key).decode()
(generated / 'wgpu-final-present-input-commit-scope-dec13.json').write_text(json.dumps(
    dict(snapshot='1797043018788-000000-g1-server', paths=bases), ensure_ascii=False))
if len(sys.argv) > 1:
    with ZipFile(Path(sys.argv[1])) as capture:
        state = json.loads(capture.read('manifest.json'))
        assert set(bases) == set(state['live'])
        local_different = []
        for key, base in bases.items():
            entry = max((candidate for candidate in state['matches'] if candidate['path'] == key),
                        key=lambda candidate: candidate['hlc'], default=state['entries'].get(key))
            peer = entry['sha256'] if entry and entry['operation'] == 'put' else None
            if peer:
                assert sha256(capture.read('peer/' + peer)).hexdigest() == peer
            assert base == peer, (key, base, peer)
            if state['live'][key] != peer:
                local_different.append(key)
        print(json.dumps(dict(bases=len(bases), events=state['eventCount'],
                              scopedEvents=len(state['matches']), localDifferences=local_different), ensure_ascii=False))
    sys.exit()

def staged(fragment):
    """📄 Read one authoritative staged file."""
    key, = [name for name in outputs if fragment in name]
    return outputs[key]

def body(code, marker):
    """🔬 Extract one brace-balanced staged function or type."""
    start = code.index(marker)
    index = code.index('{', start)
    depth = 1
    while depth:
        index += 1
        depth += int(code[index] == '{') - int(code[index] == '}')
    return code[start:index + 1]

presenter = staged('/🎬️present-step-inner/')
acceptance = presenter[presenter.index('AppPresentPhase::Acknowledge =>'):]
ordered = ('try_reserve_release', 'reserve_acknowledgement', 'acknowledge_presented_input_after',
           'self.gpu.prepared_present_step', 'gate_acknowledgement.commit()', 'raster_release.commit()',
           'cursor.phase = AppPresentPhase::CloseGpu;')
positions = [acceptance.index(item) for item in ordered]
assert positions == sorted(positions)
assert 'gpu.is_ready_for_platform_present()' in presenter
assert 'raster_operation_authority.matches' not in acceptance
ledger = staged('/🎯️chrome-ledger/')
acceptance_chain = body(ledger, 'pub fn acknowledge_presented_input_after<E>')
assert acceptance_chain.index('blocks_presented_candidate') < acceptance_chain.index('engine.acknowledge_presented_input_after')
shell = staged('/🪀️view-panels/🖱️pointer-input/')
shell_chain = body(shell, 'pub fn acknowledge_presented_input_after<E>')
assert shell_chain.index('presented_input_candidate_matches') < shell_chain.index('chrome_ledger::acknowledge_presented_input_after')
assert shell_chain.index('chrome_ledger::acknowledge_presented_input_after') < shell_chain.index('input.publish_hits()')

code = '\n'.join(f'mod stage_{idx} {{\n{text}\n}}' for idx, text in enumerate(outputs.values()))
subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--',
                '--edition=2024', '-Zparse-crate-root-only', '-'],
               input=code, stdout=subprocess.DEVNULL, text=True, check=True)
print(f'{len(outputs)} final presentation Rust sources parsed', flush=True)

cases = json.loads((ticket / 'wgpu-final-present-input-commit-cases-dec13.json').read_text())
with sqlite3.connect(':memory:') as oracle:
    for name, window_busy, witness, surface_ok, started, accepted in cases:
        actual = oracle.execute('SELECT NOT ? AND ?, NOT ? AND ? AND ?',
                                (window_busy, witness, window_busy, witness, surface_ok)).fetchone()
        assert tuple(map(bool, actual)) == (started, accepted), name
print(f'{len(cases)} final surface cases matched SQLite {sqlite3.sqlite_version}', flush=True)

gate = staged('/🛡️presentation-gate/')
source = body(gate, "pub struct PreparedRenderAcknowledgement<'a>") + '\n'
source += body(gate, "impl PreparedRenderAcknowledgement<'_>") + '\n'
source += 'impl PreparedRenderGate {\n' + '\n'.join(body(gate, marker) for marker in (
    'pub fn reserve_acknowledgement(', 'pub fn acknowledge_presented(', 'pub fn pending_presented(')) + '\n}\n'
raster = staged('/🎨️presentation-raster/')
source += body(raster, "pub struct RasterOperationRelease<'a>") + '\n'
source += body(raster, "impl RasterOperationRelease<'_>") + '\n'
source += 'impl RuntimeRasterOperationAuthority {\n' + body(raster, 'pub fn try_reserve_release(') + '\n}\n'
cursor = staged('/🎚️present-cursor-and-helpers/')
source += '#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n' + body(cursor, 'pub enum PreparedGpuPresentDiagnostic') + '\n'
source += body(cursor, 'pub(super) fn admit_prepared_gpu_opportunity(').removeprefix('pub(super) ') + '\n'
source += body(cursor, 'pub(super) fn measure_prepared_gpu_opportunity(').removeprefix('pub(super) ') + '\n'
input = staged('/🏁️ui-state-and-presented-input/')
checked_input = body(input, 'pub fn acknowledge_presented_input_after<E>')
prefix = checked_input[:checked_input.index('        for window')]
source += 'impl Ui {\n' + prefix + '        self.accepted = Some(witness);\n        Ok(true)\n    }\n}\n'
rows = ',\n'.join('(' + ', '.join(json.dumps(value) for value in row) + ')' for row in cases)
source += 'const CASES: &[(&str, bool, bool, bool, bool, bool)] = &[\n' + rows + '\n];\n'
threshold = Path('🧰️framework/🔨️modules/⏱️trace/📒️overrun-ledger/🦀️.rs').read_text().splitlines()
line, = [line for line in threshold if line.startswith('pub const SUSTAINED_OVERRUN_QUARANTINE_STEPS:')]
source += line + '\n'
source += (ticket / 'check-wgpu-final-present-input-commit-dec13.rs').read_text()
out = generated / 'wfc'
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
print('final-present harness SHA-256', sha256(source.encode()).hexdigest())
