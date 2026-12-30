from pathlib import Path
import json
import re
import sqlite3
import subprocess
import tempfile

scene = next(Path.cwd().glob('✏️s/*/🪺️nest/*/◻️2d/*/*/*/*/🖼️scene'))
paint = (scene / '🎨️paint/🦀️.rs').read_text()
layout = (scene / '🦀️.rs').read_text()
fixture = json.loads((scene / '🧪️tests/🧫️fixtures/finite-paint.json').read_text())

def declaration(source, name):
    return re.search(r'^(?:pub )?' + name + r'\b.*?^\}', source, re.M | re.S).group(0)

units = '\n'.join([
    declaration(layout, 'struct Fit'), declaration(layout, 'impl Fit'),
    declaration(layout, 'fn bounds'), declaration(paint, 'struct Painter'),
    declaration(paint, 'impl Painter'), declaration(paint, 'fn rounded'), declaration(paint, 'fn hatch'),
])
program = r'''
fn quoted(text: &str) -> String { format!("{text:?}") }
UNITS
fn main() {
    let mut painter = Painter { fit: Fit { scale: SCALE, offset: [0.0; 2] }, layers: Vec::new() };
    painter.path("overflow", &[&[[OVERFLOW_X, 0.0], [4.0, 0.0]]], false, "accent", 1.0, &[], None);
    painter.text("overflow-text", [OVERFLOW_X, 0.0], "overflow", 10.0);
    painter.path("finite", &[&[[FINITE_X, 0.0], [4.0, 0.0]]], false, "accent", 1.0, &[], None);
    let [finite] = painter.layers.as_slice() else { panic!("expected exactly one layer"); };
    let side = SIDE;
    let strokes = hatch(&[[0.0, 0.0], [side, 0.0], [side, side], [0.0, side]], STEP);
    assert_eq!(strokes.len(), MAXIMUM);
    assert!(strokes.iter().flatten().flatten().all(|coordinate| coordinate.is_finite()));
    println!("{finite}");
}
'''
for symbol, value in {
    "UNITS": units, "SCALE": fixture["scale"], "OVERFLOW_X": fixture["overflowX"], "FINITE_X": fixture["finiteX"],
    "SIDE": fixture["hatchSide"], "STEP": fixture["hatchStep"], "MAXIMUM": fixture["maxHatches"],
}.items():
    program = program.replace(symbol, str(value))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = Path(scratch)
    code = path / 'test.rs'
    code.write_text(program)
    executable = path / 'test'
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', '-Awarnings', str(code), '-o', str(executable)], check=True)
    layer = subprocess.check_output([executable], text=True)
with sqlite3.connect(':memory:') as oracle:
    valid, name, x = oracle.execute(
        "select json_valid(?), json_extract(?, '$.id'), json_extract(?, '$.segments[0].to[0]')",
        (layer, layer, layer),
    ).fetchone()
    assert valid == 1 and name == 'finite'
    assert abs(x / (fixture['scale'] * fixture['finiteX']) - 1.0) < 1e-12
print('Passed native finite paint and bounded hatch regressions; SQLite validated the emitted JSON layer.')
