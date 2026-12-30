from pathlib import Path
import json
import re
import sqlite3
import subprocess
import tempfile

plugin = Path('✏️s/🔌️plugins/🪺️nest')
fixture = json.loads((plugin / '🧪️tests/🧫️fixtures/held-publication.json').read_text())
code = '''
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, PartialEq, Eq)]
struct Placement3d { key: u32, container_id: String }
impl Placement3d {
    fn placement_key(&self) -> u32 { self.key }
}
struct Session {
    pending_held: Option<Vec<Placement3d>>, held: BTreeMap<u32, Placement3d>,
    pending_staged: BTreeSet<u32>, cancelled_reservation_grabs: BTreeSet<u32>, revoked: BTreeSet<u32>,
}
impl Session {
METHOD
}
fn row(key: u32) -> Placement3d { Placement3d { key, container_id: "target".into() } }
fn main() {
    let a: Vec<_> = std::env::args().skip(1).map(|s| s.parse::<u32>().unwrap()).collect();
    let mut session = Session {
        pending_held: match a[0] { 0 => None, 1 => Some(vec![]), n => Some(vec![row(n)]) },
        held: (a[1] != 0).then_some((9, row(9))).into_iter().collect(),
        pending_staged: (a[2] != 0).then_some(9).into_iter().collect(),
        cancelled_reservation_grabs: (a[3] != 0).then_some(9).into_iter().collect(),
        revoked: (a[3] != 0).then_some(9).into_iter().collect(),
    };
    let next = if a[4] == 0 { Vec::new() } else { vec![row(a[4])] };
    let targets_changed = a[5] != 0;
    let jobs = if !session.hold(next) && !targets_changed { 0 } else { 1 };
    println!("{jobs}");
}
'''
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
for variant, relative in [('2D', '◻️2d'), ('3D', '🧊️3d')]:
    editor = plugin / '🗿️artifacts' / relative
    origin = next(path for path in editor.rglob('🦀️.rs') if path.parent.name == '🧠️session' and '🧪️' not in str(path))
    job = next(path for path in editor.rglob('🦀️.rs') if path.parent.name == '🏃️job' and '🧪️' not in str(path))
    placement = 'Nest2dPlacement' if variant == '2D' else 'Placement3d'
    hold = re.search(r'    pub fn hold\(&mut self, rows: Vec<' + placement + r'>\).*?\n    \}', origin.read_text(), re.S)[0]
    wiring = {'2D': 'if self.session.hold(drag_rows(held)) || stock_changed { self.invalidate_preview(); }',
              '3D': 'if !self.session.hold(drag_rows(held)) && !targets_changed { return; }'}[variant]
    assert wiring in job.read_text(), f'{variant} must preserve its outbox on a redundant hold'
    with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(':memory:') as oracle:
        source = Path(scratch) / 'probe.rs'
        binary = Path(scratch) / 'probe'
        source.write_text(code.replace('METHOD', hold.replace(placement, 'Placement3d')))
        subprocess.run(['rustup', 'run', 'stable', 'rustc', '-A', 'dead_code', '--edition', '2021', str(source), '-o', str(binary)], check=True)
        for case in fixture:
            args = case['input']
            if variant == '2D' and args[2]:
                continue
            (expected,) = oracle.execute("""
                with intent(pending, live, staged, cancelled, incoming, target_changed) as (values (?, ?, ?, ?, ?, ?))
                select target_changed or case when pending = 0 then incoming != 0 or live or staged or cancelled
                  when pending = 1 then incoming != 0 else pending != incoming end from intent
            """, args).fetchone()
            actual = subprocess.check_output([str(binary), *map(str, args)], text=True)
            assert int(actual) == expected == case['restages'], (variant, case, actual)
print('Both hosted hold entries preserve publication for redundant input only')
