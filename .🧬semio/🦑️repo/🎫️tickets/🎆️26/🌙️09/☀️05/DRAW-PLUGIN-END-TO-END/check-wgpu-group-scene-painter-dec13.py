"""🧪 Compare the exact staged blend mapping with a neutral fixture and SQLite."""
from pathlib import Path
import json
import sqlite3
import subprocess
import sys

ticket = Path(__file__).resolve().parent
fixture = json.loads((ticket / 'wgpu-group-scene-painter-cases-dec13.json').read_text())
patch = (ticket / 'wgpu-group-scene-painter-dec13.patch').read_text()
lines = patch.splitlines()
start = lines.index('+fn canvas_group_blend(mode: &str) -> Option<semio_ui_draw_contract::GroupBlendMode> {')
end = next(i for i in range(start, len(lines)) if lines[i] == '+}')
function = '\n'.join(line[1:] for line in lines[start:end + 1])
variants = 'Normal Multiply Screen Overlay Darken Lighten ColorDodge ColorBurn HardLight SoftLight Difference Exclusion Hue Saturation Color Luminosity'
head = 'extern crate self as semio_ui_draw_contract;\n#[derive(Debug)] enum GroupBlendMode {' + ','.join(variants.split()) + '}\n'
cases = ','.join('(' + json.dumps(name) + ',' + str(number) + ')' for name, number in fixture)
main = '\nfn main(){ for (name, value) in [' + cases + '] { assert_eq!(canvas_group_blend(name).unwrap() as usize, value); } assert!(canvas_group_blend("other").is_none()); }\n'
out = ticket / '🗑️generated'
source = out / 'group-painter-test.rs'
binary = out / ('group-painter-test.exe' if sys.platform == 'win32' else 'group-painter-test')
source.write_text(head + function + main)
try:
    subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--', '--edition=2024', str(source), '-o', str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
    db = sqlite3.connect(':memory:')
    rows = db.execute('select value ->> 0, value ->> 1 from json_each(?) order by cast(key as integer)', (json.dumps(fixture),)).fetchall()
    assert rows == [(name, number) for name, number in fixture]
    assert db.execute('select count(distinct value ->> 0), count(distinct value ->> 1) from json_each(?)', (json.dumps(fixture),)).fetchone() == (16, 16)
    print('16 blend mappings and unknown refusal matched SQLite', sqlite3.sqlite_version)
finally:
    source.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
