"""🧪 Exercise exact checked Canvas registry updates and verify guarded paths."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
archive_path = generated / 'wgpu-canvas-scene-acceptance-dec13.zip'
with ZipFile(archive_path) as archive:
    assert archive.testzip() is None
    bases = json.loads(archive.read('stage.json'))['bases']
    output = {key: archive.read('tree/' + key).decode() for key in bases}
if len(sys.argv) > 1:
    with ZipFile(Path(sys.argv[1])) as capture:
        state = json.loads(capture.read('manifest.json'))
        assert capture.testzip() is None and set(bases) == set(state['live'])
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
(generated / 'wgpu-canvas-scene-acceptance-scope-dec13.json').write_text(json.dumps(
    dict(snapshot='1797043018788-000000-g1-server', paths=bases), ensure_ascii=False))

root, = [value for key, value in output.items() if 'canvas-frame-acceptance/' not in key]
retirement = root[root.index('pub fn retire_scene_identity('):root.index('pub fn scene_state(')]
assert retirement.index('let retained = SCENE_SURFACE_RETIREMENT.with') < retirement.index('states.take_exact_to_retirement(token)')
assert retirement.index('states.take_exact_to_retirement(token)') < retirement.index('*slot = Some(SceneSurfaceRetirement')
code = '\n'.join(f'mod stage_{idx} {{\n{text}\n}}' for idx, text in enumerate(output.values()))
subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--',
                '--edition=2024', '-Zparse-crate-root-only', '-'],
               input=code, stdout=subprocess.DEVNULL, text=True, check=True)

cases = json.loads((ticket / 'wgpu-canvas-scene-acceptance-cases-dec13.json').read_text())
with sqlite3.connect(':memory:') as oracle:
    for name, duplicate, stale, retiring, available, surface, expected, invoked in cases:
        row, = oracle.execute('''SELECT CASE WHEN :duplicate OR :stale OR :retiring THEN 'stale'
                       WHEN NOT :available THEN 'capacity' WHEN NOT :surface THEN 'surface' ELSE 'accepted' END''',
                              dict(duplicate=duplicate, stale=stale, retiring=retiring, available=available, surface=surface)).fetchone()
        assert row == expected and (row in ('surface', 'accepted')) == invoked, name
print(f'{len(cases)} Canvas registry cases matched SQLite {sqlite3.sqlite_version}', flush=True)

module, = [value for key, value in output.items() if 'canvas-frame-acceptance/' in key]
rows = ',\n'.join('(' + ', '.join(json.dumps(value) for value in row) + ')' for row in cases)
source = f'mod acceptance {{\n{module}\n}}\n'
source += 'const CASES: &[(&str, bool, bool, bool, bool, bool, &str, bool)] = &[\n' + rows + '\n];\n'
source += (ticket / 'check-wgpu-canvas-scene-acceptance-dec13.rs').read_text()
out = generated / 'wca'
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
print('Canvas acceptance harness SHA-256', sha256(source.encode()).hexdigest())
