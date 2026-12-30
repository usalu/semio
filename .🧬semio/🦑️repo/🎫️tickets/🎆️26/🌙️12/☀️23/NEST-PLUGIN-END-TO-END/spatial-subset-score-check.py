from pathlib import Path
import json
import re
import sqlite3
import subprocess
import tempfile

plugin = Path('✏️s/🔌️plugins/🪺️nest')
fixture = json.loads((plugin / '🧪️tests/🧫️fixtures/subset-score.json').read_text())
engine = plugin / '⚙️engine/🧊️spatial'
subset = (engine / '🔢️subset-sum/🦀️.rs').read_text()
search = (engine / '🔁️search/🦀️.rs').read_text()
epsilon = re.search(r'pub\(crate\) fn epsilon\(.*?\n\}', subset, re.S)[0]
exceeds = re.search(r'pub\(crate\) fn exceeds_limit\(.*?\n\}', subset, re.S)[0]
comparison = re.search(r'pub fn better\(.*?\n\}', search, re.S)[0]
call = 'better(&context, &a, &b)' if 'context: &Context' in comparison else 'better(&a, &b)'
code = '''
mod subset_sum { EPSILON EXCEEDS }
type Score = [f64; 6];
struct Context { model: Model }
struct Model { problem: Problem }
struct Problem { rules: Rules }
struct Rules { limit: Option<f64> }
impl Rules { fn volume_limit(&self) -> Option<f64> { self.limit } }
COMPARISON
fn main() {
    let a: Vec<_> = std::env::args().skip(1).collect();
    let limit = a[1].parse().ok();
    let context = Context { model: Model { problem: Problem { rules: Rules { limit } } } };
    let a_score = |offset: usize| std::array::from_fn(|i| a[offset+i].parse().unwrap());
    if a[0] == "epsilon" {
        println!("{}", subset_sum::epsilon(limit.unwrap()));
    } else if a[0] == "limit" {
        println!("{}", subset_sum::exceeds_limit(a[2].parse().unwrap(), limit.unwrap()));
    } else {
        let a_values = a_score(2);
        let b_values = a_score(8);
        let (a, b) = (a_values, b_values);
        println!("{}", CALL);
    }
}
'''.replace('EPSILON', epsilon).replace('EXCEEDS', exceeds).replace('COMPARISON', comparison).replace('CALL', call)

generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(':memory:') as oracle:
    source = Path(scratch) / 'probe.rs'
    binary = Path(scratch) / 'probe'
    source.write_text(code)
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '-A', 'dead_code', '-A', 'unused_variables', '-A', 'private_interfaces', str(source), '-o', str(binary)], check=True)
    for case in fixture['scores']:
        limit, left, right = case['limit'], case['left'], case['right']
        tol = None if limit is None else limit * (16 * 2.220446049250313e-16)
        oracle.execute('create table if not exists columns(rank, left_value, right_value, tolerance)')
        oracle.execute('delete from columns')
        oracle.executemany('insert into columns values (?, ?, ?, ?)', (
            (i, a, b, (0 if i == 0 else tol) if tol is not None and i < 2 else 1e-7)
            for i, (a, b) in enumerate(zip(left, right))
        ))
        row = oracle.execute(
            'select left_value < right_value from columns where abs(left_value-right_value) > tolerance order by rank limit 1'
        ).fetchone()
        expected = bool(row and row[0])
        actual = subprocess.check_output(
            [str(binary), 'score', str(limit), *map(str, left), *map(str, right)], text=True
        )
        assert json.loads(actual) == expected == case['leftWins'], (case, actual)
    for limit in fixture['epsilonLimits']:
        (expected,) = oracle.execute('select ? * (16 * 2.220446049250313e-16)', (limit,)).fetchone()
        actual = float(subprocess.check_output([str(binary), 'epsilon', str(limit)], text=True))
        assert actual == expected, (limit, actual, expected)
    for case in fixture['limits']:
        volume, limit = float(case['volume']), case['limit']
        (reference,) = oracle.execute(
            'select ? - ? > ? * (16 * 2.220446049250313e-16)', (volume, limit, limit)
        ).fetchone()
        actual = subprocess.check_output([str(binary), 'limit', str(limit), str(volume)], text=True)
        assert json.loads(actual) == bool(reference) == case['exceeds'], (case, actual)
print('Spatial subset scoring, finite tolerance and volume admission match the SQLite reference')
