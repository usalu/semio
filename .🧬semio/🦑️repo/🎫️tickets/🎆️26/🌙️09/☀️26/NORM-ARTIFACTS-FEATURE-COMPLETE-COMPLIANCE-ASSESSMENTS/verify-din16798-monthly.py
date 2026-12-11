import calendar
import csv
import pathlib
import sqlite3
import subprocess
import sys

ticket = pathlib.Path(__file__).resolve().parent
root = next(p.parent for p in ticket.parents if p.name == '.🧬semio')
fixture = next(root.glob('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/**/🌀️vent-and-envelope-evaluation/slovenia-monthly.tsv'))
with fixture.open(encoding='utf-8', newline='') as f:
    rows = list(csv.DictReader(f, delimiter='\t'))
generated = ticket / '🗑️generated'
generated.mkdir(exist_ok=True)
source = generated / 'din16798-monthly.rs'
binary = source.with_suffix('.exe')
source.write_text('#[path = ' + repr(str(fixture.with_name('slovenia-monthly.rs'))).replace("'", '"') + '] mod production;\n' + r'''
use std::io::{self, BufRead};
fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap(); let f: Vec<_> = line.split('\t').collect();
        match production::monthly_energy_kwh(f[0], f[1], f[2].parse().unwrap(), f[3].parse().unwrap(), f[4].parse().ok(), f[5].parse().ok(), f[6].parse().ok(), f[7].parse().ok()) {
            Some(v) => println!("{v:.8}"), None => println!("invalid")
        }
    }
}
''', encoding='utf-8')
compiler = sys.argv[1:] or ['repo', 'tools', 'exec', '--light', 'rustc', '--']
subprocess.run(compiler + ['--edition', '2021', str(source), '-o', str(binary)], check=True, cwd=root)
keys = ('scope', 'reference', 'year', 'month', 'hours', 'supply_kw', 'extract_kw', 'factor')
actual = subprocess.check_output([str(binary)], input=''.join('\t'.join(r[k] for k in keys)+'\n' for r in rows), text=True).splitlines()
assert len(rows) == len(actual)
db = sqlite3.connect(':memory:')
for row, observed in zip(rows, actual):
    if row['energy_kwh'] == 'invalid':
        assert observed == 'invalid', row['id']
        continue
    assert int(row['hours'].split('.')[0]) <= 24 * calendar.monthrange(int(row['year']), int(row['month']))[1]
    h, p, q, f = (float(row[k]) for k in ('hours','supply_kw','extract_kw','factor'))
    independent = db.execute('SELECT ? * (? + ?) * ?', (h,p,q,f)).fetchone()[0]
    assert abs(float(observed) - independent) < 1e-8
    assert abs(independent - float(row['energy_kwh'])) < 1e-8
direct, sfp = db.execute("SELECT 720 * (0.4 + 0.2) * 0.85, 720 * ((1.0 * 400.0 / 1000.0) + (0.5 * 400.0 / 1000.0)) * 0.85").fetchone()
assert abs(direct - sfp) < 1e-10 and abs(direct - 367.2) < 1e-10
print('Production Rust and SQLite agree on', len(rows), 'monthly cases; direct and equivalent SFP units agree.')
