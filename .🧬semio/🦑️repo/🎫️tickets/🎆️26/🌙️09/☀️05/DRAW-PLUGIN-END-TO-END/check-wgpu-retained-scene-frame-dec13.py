"""🧪 Exercise mounted effect ownership from the exact guarded source."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
archive_path = generated / 'wgpu-retained-scene-frame-dec13.zip'
with ZipFile(archive_path) as archive:
    manifest = json.loads(archive.read('stage.json'))

    def staged(fragment):
        """📄 Read one authoritative staged file."""
        key, = [name for name in manifest['bases'] if fragment in name]
        return archive.read('tree/' + key).decode()

    effects = staged('/🎁️frame-output/')
    mounted = staged('/🖥️frame-into-step-and-frame/')
    opened = mounted.index('match host.prepare_retained_frame_step')
    appended = mounted.index('target.step_retained_append(token)', opened)
    handed = mounted.index('host.handoff_retained_frame', appended)
    assert opened < mounted.index('frame.scene_output.seal()', opened) < appended < handed
    assert mounted.index('return UiFrameStep::Pending;', appended) < handed
    assert handed < mounted.index('window.hit_registry =', handed)
    assert 'retire_scene_output(frame, grant, progress)' in mounted
    assert 'scene_output.close_step(cx.retained_grant())' in staged('/🏁️ui-state-and-presented-input/')
    assert 'group.bounds = group.bounds.intersect(scissor);' in staged('/📥️retained-append/')
    code = '\n'.join(f'mod stage_{idx} {{\n{archive.read("tree/" + key).decode()}\n}}'
                     for idx, key in enumerate(manifest['bases']))
(generated / 'wgpu-retained-scene-frame-scope-dec13.json').write_text(json.dumps(
    dict(snapshot='1797043018788-000000-g1-server', paths=manifest['bases']), ensure_ascii=False))
subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--',
                '--edition=2024', '-Zparse-crate-root-only', '-'],
               input=code, stdout=subprocess.DEVNULL, text=True, check=True)
print(f"{len(manifest['bases'])} staged frame sources parsed", flush=True)

steps = json.loads((ticket / 'wgpu-retained-scene-frame-cases-dec13.json').read_text())
with sqlite3.connect(':memory:') as oracle:
    oracle.executescript('''CREATE TABLE paint (id TEXT PRIMARY KEY, phase TEXT NOT NULL, effects INTEGER NOT NULL);
        INSERT INTO paint VALUES ('ready','open', 2), ('cancelled','open', 2);''')
    for owner, action, succeeded, effects_count in steps:
        if action == 'edit':
            success, = oracle.execute("SELECT phase = 'open' FROM paint WHERE id=?", (owner,)).fetchone()
        elif action == 'seal':
            success = oracle.execute("UPDATE paint SET phase='sealed' WHERE id=? AND phase='open'", (owner,)).rowcount
        elif action == 'handoff':
            success = oracle.execute("UPDATE paint SET phase='handed', effects=0 WHERE id=? AND phase='sealed'", (owner,)).rowcount
        elif action == 'underfund':
            oracle.execute("UPDATE paint SET phase='closing' WHERE id=? AND phase IN ('open','sealed')", (owner,))
            success = 0
        elif action == 'retire':
            success = oracle.execute("UPDATE paint SET effects=effects-1 WHERE id=? AND phase='closing' AND effects>0", (owner,)).rowcount
        else:
            assert action == 'release'
            success = oracle.execute("UPDATE paint SET phase='retired' WHERE id=? AND phase='closing' AND effects=0", (owner,)).rowcount
        observed, = oracle.execute("SELECT effects FROM paint WHERE id=?", (owner,)).fetchone()
        assert (bool(success), observed) == (succeeded, effects_count), (owner, action)
print(f"{len(steps)} frame effect transitions matched SQLite {sqlite3.sqlite_version}", flush=True)

rows = ',\n'.join('(' + ', '.join(json.dumps(value) for value in row) + ')' for row in steps)
source = f'mod effects {{\n{effects}\n}}\n'
source += 'const SCENARIO: &[(&str, &str, bool, usize)] = &[\n' + rows + '\n];\n'
source += (ticket / 'check-wgpu-retained-scene-frame-dec13.rs').read_text()
with ZipFile(generated / 'wgpu-frame-raster-admission-dec13.zip') as archive:
    manifest = json.loads(archive.read('stage.json'))

    def raster_file(fragment):
        """📄 Read one authoritative raster source."""
        key, = [name for name in manifest['bases'] if fragment in name]
        return archive.read('tree/' + key).decode()

    producer = raster_file('/🎞️raster-reservation-and-producer/')
    raster_input = raster_file('/📮️render-input-and-mailbox/')
    transaction = raster_file('/🧮️frame-transaction/')
    assert 'input.try_admit_frame_raster_producer(producer)' in transaction
    assert 'retain_rejected(producer)' in transaction
    raster_code = '\n'.join(f'mod stage_{idx} {{\n{archive.read("tree/" + key).decode()}\n}}'
                            for idx, key in enumerate(manifest['bases']))
    (generated / 'wgpu-frame-raster-admission-scope-dec13.json').write_text(json.dumps(
        dict(snapshot='1797043018788-000000-g1-server', paths=manifest['bases']), ensure_ascii=False))
subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--',
                '--edition=2024', '-Zparse-crate-root-only', '-'],
               input=raster_code, stdout=subprocess.DEVNULL, text=True, check=True)

def function(code, marker):
    """🔬 Extract one brace-balanced staged function."""
    start = code.index(marker)
    index = code.index('{', start)
    depth = 1
    while depth:
        index += 1
        depth += int(code[index] == '{') - int(code[index] == '}')
    return code[start:index + 1]

raster_cases = json.loads((ticket / 'wgpu-frame-raster-admission-cases-dec13.json').read_text())
with sqlite3.connect(':memory:') as oracle:
    for key, target, initial, pages, closed, full, allowed, expected in raster_cases:
        accepted, = oracle.execute('''SELECT :target > 0 AND NOT :closed AND NOT :full AND :allowed
                                    AND COALESCE(:pages = COALESCE(:initial, 0), 0)
                                    AND (:initial IS NULL OR :initial = :target)''',
                                  dict(target=target, initial=initial, pages=pages, closed=closed,
                                       full=full, allowed=allowed)).fetchone()
        assert bool(accepted) == expected, key
print(f'{len(raster_cases)} raster admission cases matched SQLite {sqlite3.sqlite_version}', flush=True)

raster_rows = ',\n'.join(
    '(' + ', '.join([json.dumps(key), str(target),
                    'None' if initial is None else f'Some({initial})',
                    'None' if pages is None else f'Some({pages})',
                    *(json.dumps(value) for value in (closed, full, allowed, expected))]) + ')'
    for key, target, initial, pages, closed, full, allowed, expected in raster_cases
)
source += '\nmod raster {\n' + (ticket / 'check-wgpu-frame-raster-admission-dec13.rs').read_text()
source += '\nconst RASTER_CASES: &[(&str, u64, Option<u64>, Option<u64>, bool, bool, bool, bool)] = &[\n' + raster_rows + '\n];\n'
source += '\nimpl PreparedRasterProducer {\n' + function(producer, 'pub fn can_bind_frame_generation(')
source += '\n' + function(producer, 'pub fn bind_frame_generation(') + '\n}\n'
source += '\nimpl PreparedRenderInput {\n' + function(raster_input, 'pub fn try_admit_frame_raster_producer(') + '\n}\n}'

out = generated / 'wsf'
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
print('retained scene harness SHA-256', sha256(source.encode()).hexdigest())
