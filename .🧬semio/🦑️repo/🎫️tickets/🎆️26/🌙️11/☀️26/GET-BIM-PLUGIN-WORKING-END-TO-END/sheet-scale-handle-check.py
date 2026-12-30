from pathlib import Path
import json
import math
import subprocess

ticket = Path(__file__).parent
base = Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🖼️viewports')
cases = json.loads((base / '🧪️tests/🔬️unit/🧫️scale-handle.json').read_text())
source = (ticket / '🗑️generated/sheet-objects/414c7545be9aac31483cc0a520ee2961514d0e4fa0404c0950e912ccfc7f062a').read_text()
series = [1, 2, 5, 10, 20, 25, 50, 75, 100, 125, 150, 200, 250, 500, 1000]
for case in cases:
    old = max(1, case['width'] - (0 if case['cropped'] else 10))
    wanted = case['scale'] * old / max(1, old + case['delta'])
    nearest = min(series, key=lambda x: abs(math.log(x / wanted)))
    result = nearest if abs(case['delta']) >= 2 and nearest != case['scale'] else None
    assert result == case['expected'], (case, result)
assert 'Drag::Scale { id, scale, to, travelled: true, .. } if to != scale => Step::write' in source
assert 'Drag::Scale { id, to, scale, travelled: true, .. } if to != scale => arranged_ghost' in source
scales = source[source.index('pub const SERIES:'):source.index('fn snapped(')]
drag = source[source.index('enum Drag {'):source.index('\n}\n', source.index('enum Drag {')) + 2]
follow = source[source.index('    fn follow(&mut self, pointer: &Pointer) {'):source.index('\n    fn release(', source.index('    fn follow(&mut self, pointer: &Pointer) {'))]
rows = ',\n'.join('(%s, %s, %s, %s, %s, %s, %s, %s)' % (float(c['width']), str(c['cropped']).lower(), c['scale'], float(c['grabOffset']), float(c['delta']), float(c.get('deltaY', 0)), float(c.get('excursion', 0)), -1 if c['expected'] is None else c['expected']) for c in cases)
program = '''type P = [f64; 2];
#[derive(Clone, Copy, Debug, Default, PartialEq)] struct PaperRect { x: f64, y: f64, width: f64, height: f64 }
#[derive(Default)] struct Modifiers { shift: bool }
struct Pointer { at: P, tolerance: f64, modifiers: Modifiers }
fn dist(a: P, b: P) -> f64 { (a[0]-b[0]).hypot(a[1]-b[1]) }
fn snapped(p: P, _: bool) -> P { p }
const DRAG_PIXELS: f64 = 4.0;
''' + scales + '#[derive(Clone, Debug, Default, PartialEq)]\n' + drag + '\nstruct Arrange { drag: Drag }\nimpl Arrange {\n' + follow + '\n}\nfn main() {\n' + '''
for (width, cropped, scale, offset, delta, delta_y, excursion, expected) in [
''' + rows + '''
] {
    let origin = [width + offset, 0.0];
    let mut tool = Arrange { drag: Drag::Scale { id: String::new(), window: PaperRect { width, ..PaperRect::default() }, pad: if cropped { 0.0 } else { 10.0 }, scale, to: scale, origin, travelled: false } };
    if excursion != 0.0 { tool.follow(&Pointer { at: [origin[0] + excursion, 0.0], tolerance: 0.5, modifiers: Modifiers::default() }); }
    tool.follow(&Pointer { at: [origin[0] + delta, delta_y], tolerance: 0.5, modifiers: Modifiers::default() });
    let Drag::Scale { travelled, to, .. } = tool.drag else { panic!("wrong drag") };
    let actual = if travelled && to != scale { to as i32 } else { -1 };
    assert_eq!(actual, expected);
}
println!("eight shared scale cases passed");
}
'''
generated = ticket / '🗑️generated'
rust = generated / 'sheet-scale-handle-check.rs'
binary = generated / 'sheet-scale-handle-check'
rust.write_text(program)
subprocess.run(['rustc', '--edition=2021', '-Awarnings', str(rust), '-o', str(binary)], check=True, timeout=20)
subprocess.run([str(binary)], check=True, timeout=5)
print('independent logarithmic oracle passed')
