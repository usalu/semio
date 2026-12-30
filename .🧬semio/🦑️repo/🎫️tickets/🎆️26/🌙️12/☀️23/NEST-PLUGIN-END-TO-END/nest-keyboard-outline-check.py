from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

plugin = Path('✏️s/🔌️plugins/🪺️nest')
fixture_path = next(plugin.rglob('keyboard-selection.json'))
fixture = json.loads(fixture_path.read_text())
dispatch = (fixture_path.parents[2] / '🧭️dispatch/🦀️.rs').read_text()
a = dispatch.index('fn selection_step(')
selection = dispatch[a:dispatch.index('\nfn guard_transform', a)]
geometry = next(path for path in plugin.rglob('🦀️.rs') if path.parent.name == '🪡️contour-handles').read_text()
a = geometry.index('pub fn target_id(')
targets = geometry[a:geometry.index('/// 📍️ Retrieves one authored point', a)]
program = r'''
use std::collections::BTreeSet;
struct Nest2dSnapshot { rules: Rules, parts: Vec<Part>, stock: Vec<Nest2dStock> }
struct Rules { linear: Option<Plan> }
struct Plan { elements: Vec<Key> }
struct Key { part_id: String, copy: u32 }
struct Part { id: String, quantity: u32 }
struct Nest2dStock { id: String, outline: Nest2dStockOutline }
enum Nest2dStockOutline { Rectangle, Contour(Nest2dContour) }
struct Nest2dContour { start: [f64; 2], segments: Vec<Segment> }
struct Segment([f64; 2]);
impl Segment { fn to(&self) -> [f64; 2] { self.0 } }
mod scene {
    pub mod contour_handles { use crate::Nest2dContour; TARGETS }
    pub mod interaction {
        pub fn copy_id(part: &str, copy: u32) -> String { format!("copy:{part}#{copy}") }
        pub fn linear_id(part: &str, copy: u32) -> String { format!("linear:copy:{part}#{copy}") }
        pub fn parse_linear(id: &str) -> Option<(&str, u32)> {
            let (part, copy) = id.strip_prefix("linear:copy:")?.rsplit_once('#')?;
            Some((part, copy.parse().ok()?))
        }
    }
}
mod operations {
    pub fn parse_instance(id: &str) -> Option<crate::Key> {
        let (part_id, copy) = id.strip_prefix("copy:")?.rsplit_once('#')?;
        Some(crate::Key { part_id: part_id.into(), copy: copy.parse().ok()? })
    }
}
SELECTION
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let number = |i: usize| args[i].parse().unwrap();
    let outline = if args[0] == "planar" { Nest2dStockOutline::Rectangle } else {
        Nest2dStockOutline::Contour(Nest2dContour { start: [number(3), number(4)],
            segments: (5..args.len()).step_by(2).map(|i| Segment([number(i), number(i+1)])).collect() })
    };
    let document = Nest2dSnapshot {
        rules: Rules { linear: None }, parts: vec![Part { id: "a".into(), quantity: 3 }, Part { id: "b".into(), quantity: 1 }],
        stock: vec![Nest2dStock { id: "board".into(), outline }],
    };
    let selected = if args[1].is_empty() { &[][..] } else { std::slice::from_ref(&args[1]) };
    print!("{}", selection_step(&document, selected, args[2] == "1").unwrap());
}
'''
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(':memory:') as oracle:
    path = Path(scratch)
    check = path / 'test.rs'
    check.write_text(program.replace('TARGETS', targets).replace('SELECTION', selection))
    exe = path / 'test'
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(check), '-o', str(exe)], check=True)
    total = 0
    for mode in ('planar', 'contourPlanar'):
        ids = fixture[mode]
        outline = fixture['contour']
        points = [str(n) for point in (outline['start'], *outline['points']) for n in point]
        oracle.execute('create table ring(position integer, id text)')
        oracle.executemany('insert into ring values (?, ?)', enumerate(ids))
        for index, key in enumerate(ids):
            for forward, delta in [('1', 1), ('0', -1)]:
                expected = oracle.execute(
                    'select id from ring where position = (? + ? + ?) % ?', (index, delta, len(ids), len(ids))
                ).fetchone()[0]
                actual = subprocess.check_output([str(exe), mode, key, forward, *points], text=True)
                assert actual == expected, (mode, key, forward, expected, actual)
                total += 1
        assert subprocess.check_output([str(exe), mode, '', '1', *points], text=True) == ids[0]
        oracle.execute('drop table ring')
print(f'{total} keyboard navigation steps and both starting positions passed')
