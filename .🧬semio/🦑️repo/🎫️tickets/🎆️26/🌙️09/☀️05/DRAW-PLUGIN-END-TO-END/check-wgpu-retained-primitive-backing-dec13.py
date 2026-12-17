"""🧪 Exercise exact staged primitive backing and lane emitters without a renderer link."""

from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
with ZipFile(generated / 'wgpu-retained-primitive-backing-dec13.zip') as archive:
    manifest = json.loads(archive.read('stage.json'))

    def staged(fragment):
        """📄 Read one authoritative staged file."""
        key, = [name for name in manifest['bases'] if fragment in name]
        return archive.read('tree/' + key).decode()

    backing = staged('/🎟️primitive-backing/')
    push = staged('/🖊️draw-list-queries-and-push/')
    output = staged('/📋️draw-list-and-retained-output/')

def function(source, marker):
    """🔬 Extract one brace-balanced function for the native harness."""
    start = source.index(marker)
    index = source.index('{', start)
    depth = 1
    while depth:
        index += 1
        depth += int(source[index] == '{') - int(source[index] == '}')
    return source[start:index + 1]

rules = json.loads((ticket / 'wgpu-retained-primitive-backing-cases-dec13.json').read_text())
with sqlite3.connect(':memory:') as oracle:
    oracle.executescript('CREATE TABLE lane(id INTEGER PRIMARY KEY, used INTEGER, slots INTEGER);')
    remaining = rules['bytes']
    for lane, count, admitted, used, slots, expected_remaining in rules['steps']:
        oracle.execute('INSERT OR IGNORE INTO lane VALUES (?, 0, 0)', (lane,))
        before_length, before_capacity = oracle.execute('SELECT used, slots FROM lane WHERE id = ?', (lane,)).fetchone()
        desired_length = before_length + count
        desired_capacity, = oracle.execute('''
            SELECT CASE
                WHEN ? <= ? THEN ?
                WHEN ? > ? + ? / 8 THEN NULL
                ELSE MIN(MAX(?, ? * 2), ? + ? / 8) END
        ''', (desired_length, before_capacity, before_capacity, desired_length, before_capacity,
              remaining, desired_length, before_capacity, before_capacity, remaining)).fetchone()
        if desired_capacity is not None:
            oracle.execute('UPDATE lane SET used=?, slots=? WHERE id=?', (desired_length, desired_capacity, lane))
            remaining -= (desired_capacity - before_capacity) * 8
        actual = oracle.execute('SELECT used, slots FROM lane WHERE id = ?', (lane,)).fetchone()
        assert (desired_capacity is not None, *actual, remaining) == (admitted, used, slots, expected_remaining)
print(f"{len(rules['steps'])} primitive backing steps matched SQLite {sqlite3.sqlite_version}", flush=True)

markers = ('fn primitive_lane<', 'fn push_ui_instance(', 'fn vector_lane(', 'fn push_raster_instance(',
           'pub fn push_solid(', 'pub fn push_glyph_overlay(', 'pub fn push_line(',
           'pub fn push_line_overlay(', 'pub fn push_raster_quad_affine(',
           'pub fn push_rounded_raster_quad(', 'pub fn push_triangle_fan_overlay(',
           'fn collect_retained_clip(', 'pub(super) fn retained_layer_clip(',
           'fn begin_retained_scanline_clip(', 'pub fn begin_scanline_clip(')
source = f'mod backing {{\n{backing}\n}}\n'
source += output[output.index('#[derive(Clone, Copy)]\npub(super) struct RetainedOutputGrant'):].split('\n\nimpl Default for DrawList', 1)[0].replace('pub(super)', 'pub(crate)')
source += '\nimpl DrawList {\n' + '\n'.join(function(push, marker).replace('pub(super)', 'pub(crate)') for marker in markers)
source += '\n' + function(output, 'pub(super) fn claim_retained_output(').replace('pub(super)', 'pub(crate)')
source += '\n' + function(output, 'pub fn finish_retained_output(') + '\n}\n'
rows = ',\n'.join('(' + ', '.join(json.dumps(value) for value in row) + ')' for row in rules['steps'])
source += 'const SCENARIO: &[(usize, usize, bool, usize, usize, usize)] = &[\n' + rows + '\n];\n'
source += f"const SCENARIO_BYTES: usize = {rules['bytes']};\n"
source += (ticket / 'check-wgpu-retained-primitive-backing-dec13.rs').read_text()
out = generated / 'wpb'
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
print('primitive backing harness SHA-256', sha256(source.encode()).hexdigest())
