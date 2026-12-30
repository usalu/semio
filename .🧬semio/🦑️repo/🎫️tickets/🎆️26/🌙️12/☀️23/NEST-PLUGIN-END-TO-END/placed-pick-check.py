from pathlib import Path
import json
import re
import sqlite3
import subprocess
import tempfile

scene = next(Path.cwd().glob('✏️s/*/🪺️nest/*/◻️2d/*/*/*/*/🖼️scene'))
source = (scene / '🦀️.rs').read_text()
fixture = json.loads((scene / '🧪️tests/🧫️fixtures/🔣️stock-hit.json').read_text())
overlap = json.loads((scene / '🧪️tests/🧫️fixtures/overlap-pick.json').read_text())
with sqlite3.connect(':memory:') as oracle:
    oracle.execute('create table material(seq, kind, size, x0, y0, x1, y1)')
    for rank, kind in enumerate(overlap['kinds']):
        oracle.execute('insert into material values (?, ?, ?, ?, ?, ?, ?)',
                       (rank, kind['id'], kind['size'], *kind.get('hole', [None] * 4)))
    for case in overlap['cases']:
        x, y = case['point']
        result = oracle.execute(
            'select kind, 0 from material where ? between 0 and size and ? between 0 and size '
            'and (x0 is null or not (? between x0 and x1 and ? between y0 and y1)) '
            'order by size * size, seq limit 1', (x, y, x, y)).fetchone()
        expected = (case['part'], case['copy']) if case['part'] is not None else None
        assert result == expected, (case, result)


def declaration(name):
    return re.search(r'^(?:pub )?' + name + r'\b.*?^\}', source, re.M | re.S).group(0)

units = '\n'.join(declaration(name) for name in [
    'struct Sheet', 'struct Shape', 'struct FlatPart', 'impl FlatPart', 'struct ShapeProjection',
    "impl<'a> ShapeProjection", 'fn hit_placement', 'fn bounds', 'struct BoundsAccumulator', 'impl BoundsAccumulator', 'struct RotateHandle', 'fn rotate_handle',
    'fn rotate_handle_from_bounds', 'fn contains', 'fn posed'
])
contains = declaration('fn contains')
units = units.replace(contains, contains.replace('{', '{\n    RING_CHECKS.with(|count| count.set(count.get() + 1));', 1), 1)
overlap_kinds = ',\n'.join(
    f'    ({json.dumps(row["id"])}, {float(row["size"])}, {row["count"]}, '
    + (f'Some({list(map(float, row["hole"]))})' if "hole" in row else 'None') + ')'
    for row in overlap['kinds']
)
overlap_vectors = '\n'.join(
    f'    assert_eq!(pick_overlap({list(map(float, row["point"]))}), '
    + (f'(Some(({json.dumps(row["part"])}, {row["copy"]})), {row["ringChecks"]})' if row["part"] is not None else f'(None, {row["ringChecks"]})')
    + ');'
    for row in overlap['cases']
)
vectors = '\n'.join(
    f'    assert_eq!(pick({list(map(float, c["point"]))}), {str(c["hit"]).lower()});'
    for c in fixture['cases']
)

program = r'''
use std::collections::{BTreeMap, BTreeSet};
const HANDLE_RISE: f64 = 24.0;
thread_local! { static RING_CHECKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
pub struct Nest2dPose { x: f64, y: f64, angle: f64, mirrored: bool }
pub struct Nest2dPlacement { part_id: String, stock_id: String, stock_copy: u32, copy: u32, pose: Nest2dPose, pinned: bool }
pub type Nest2dInstanceKey = (String, u32);
impl Nest2dPlacement { fn key(&self) -> Nest2dInstanceKey { (self.part_id.clone(), self.copy) } }
struct Nest2dPart { id: String, quantity: u32, outline: Vec<[f64; 2]>, holes: Vec<Vec<[f64; 2]>> }
struct Stock { id: String }
pub struct Nest2dSnapshot { parts: Vec<Nest2dPart>, stock: Vec<Stock> }
fn ring(contour: &Vec<[f64; 2]>) -> Vec<[f64; 2]> { contour.clone() }
fn area(ring: &[[f64; 2]]) -> f64 {
    let count = ring.len();
    let twice = (0..count).map(|i| {
        let j = (i + 1) % count;
        ring[i][0] * ring[j][1] - ring[j][0] * ring[i][1]
    }).sum::<f64>();
    twice.abs() * 0.5
}

UNITS

fn main() {
    let document = Nest2dSnapshot {
        parts: vec![Nest2dPart { id: "part".into(), quantity: 1, outline: OUTLINE.to_vec(), holes: vec![HOLE.to_vec()] }],
        stock: vec![Stock { id: "sheet".into() }],
    };
    let sheets = [Sheet { stock: 0, copy: 1, offset: OFFSET, local: [0.0, 0.0, 20.0, 20.0] }];
    let pose = Nest2dPose { x: POSE_X, y: POSE_Y, angle: ANGLE, mirrored: true };
    let displayed = [Nest2dPlacement { part_id: "part".into(), stock_id: "sheet".into(), stock_copy: 1, copy: 0, pose, pinned: false }];
    let pick = |point| {
        let at = posed(&[point], &displayed[0].pose)[0];
        let offset = sheets[0].offset;
        hit_placement(&document, &sheets, &displayed, [at[0] + offset[0], at[1] + offset[1]]).is_some()
    };
VECTORS

    let mut document = Nest2dSnapshot { parts: Vec::new(), stock: vec![Stock { id: "sheet".into() }] };
    let mut placements = Vec::new();
    let rectangle = |[left, bottom, right, top]: [f64; 4]| vec![[left,bottom], [right,bottom], [right,top], [left,top]];
    for (id, size, quantity, hole) in [
KINDS_OVERLAP
    ] {
        document.parts.push(Nest2dPart { id: id.into(), quantity, outline: rectangle([0.0,0.0,size,size]), holes: hole.into_iter().map(rectangle).collect() });
        placements.extend((0..quantity).map(|copy| Nest2dPlacement { part_id: id.into(), stock_id: "sheet".into(), stock_copy: 1, copy, pose: Nest2dPose { x: 0.0, y: 0.0, angle: 0.0, mirrored: false }, pinned: false }));
    }
    let at = |point: [f64;2]| [point[0] + sheets[0].offset[0], point[1] + sheets[0].offset[1]];
    let pick_overlap = |point| {
        RING_CHECKS.with(|count| count.set(0));
        let target = hit_placement(&document, &sheets, &placements, at(point));
        (target.map(|row| (row.part_id.as_str(), row.copy)), RING_CHECKS.with(std::cell::Cell::get))
    };
OVERLAP_ASSERTIONS
    let mut translated = ShapeProjection::new(&document, &sheets);
    let mut wide = translated.shape(&placements[0]).unwrap();
    let mut small = translated.shape(placements.last().unwrap()).unwrap();
    for p in &mut wide.outline { p[0] += 91.0; }
    for p in &mut small.outline { p[1] -= 27.0; }
    let selected = BTreeSet::from([wide.key.clone(), small.key.clone()]);
    let mut streamed = BoundsAccumulator::new();
    streamed.extend(&wide.outline);
    streamed.extend(&small.outline);
    let from_bounds = rotate_handle_from_bounds(streamed.finish().unwrap(), 2.0);
    let from_shapes = rotate_handle(&[wide, small], &selected, 2.0).unwrap();
    assert_eq!(from_bounds.pivot, from_shapes.pivot);
    assert_eq!(from_bounds.knob, from_shapes.knob);
    assert_eq!(from_bounds.pivot, at([55.5,-3.5]));
    assert_eq!(from_bounds.top, at([55.5,20.0]));
    assert_eq!(from_bounds.knob, at([55.5,32.0]));
}
'''
def points(name):
    return repr([list(map(float, p)) for p in fixture[name]])
for symbol, value in {
    'OUTLINE': points('outline'), 'HOLE': points('hole'), 'OFFSET': repr(list(map(float, fixture['copyOffset']))),
    'POSE_X': str(float(fixture['copyPose']['x'])), 'POSE_Y': str(float(fixture['copyPose']['y'])),
    'ANGLE': str(float(fixture['copyPose']['angle'])), 'UNITS': units, 'VECTORS': vectors,
    'KINDS_OVERLAP': overlap_kinds, 'OVERLAP_ASSERTIONS': overlap_vectors,
}.items():
    program = program.replace(symbol, value)
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = Path(scratch)
    code = path / 'test.rs'
    code.write_text(program)
    executable = path / 'test'
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', '-Awarnings', str(code), '-o', str(executable)], check=True)
    subprocess.run([executable], check=True)
print('Passed placed outline and cutout picks for mirrored, rotated stock copies.')
print('SQLite agrees with smallest-material and stable-tie selection; Rust checks at most four rings among 4,100 overlapping rows.')
