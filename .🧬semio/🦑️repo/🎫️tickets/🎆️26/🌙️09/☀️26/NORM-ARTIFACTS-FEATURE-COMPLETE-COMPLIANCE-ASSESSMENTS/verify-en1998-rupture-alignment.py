from csv import reader
from pathlib import Path
import re
import sqlite3
import subprocess

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
artifact = next((root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998').glob('🏅*/🔖*/🪆*/✳*'))
with (artifact / '🧪️tests/🧫️fixtures/🛤️rupture-alignment.tsv').open() as stream:
    records = reader(stream, delimiter='\t')
    fields = next(records)[1:-1]
    cases = list(records)
with sqlite3.connect(':memory:') as db:
    for name, basis, route, fittings, expected in cases:
        result = db.execute("""SELECT CASE WHEN ? <> 'confirmed' THEN 'U' ELSE
          CASE ? WHEN 'aligned' THEN 'I' WHEN 'concern' THEN 'W' ELSE 'U' END ||
          CASE ? WHEN 'avoided' THEN 'I' WHEN 'concern' THEN 'W' ELSE 'U' END END""",
          (basis, route, fittings)).fetchone()[0]
        assert result == expected, name
source_text = (artifact / '🧬️schema/📐️formulas/📇️catalogue/🧮️evaluators/🦀️.rs').read_text()
production = []
for name in ('pipe_basis', 'pipe_rupture_alignment'):
    match = re.search(rf'(?:pub )?fn {name}\(.*?^}}', source_text, re.S | re.M)
    assert match, name
    production.append(match[0])
row_model = source_text.split('pub struct Row {', 1)[1].split('/// 🧾', 1)[0]
directory = ticket / '🗑️generated/en1998-alignment'
directory.mkdir(parents=True, exist_ok=True)
source, binary = directory / 'assess.rs', directory / 'assess'
source.write_text(r'''
use std::{collections::BTreeMap, io::{self, BufRead}};
pub enum QuantityKind { Dimensionless }
pub enum CheckStatus { UnverifiedBasis, Info, Warning }
pub struct Inputs<'a>(BTreeMap<&'a str, &'a str>);
impl Inputs<'_> { fn t(&self, key: &str) -> Result<&str, String> { self.0.get(key).copied().ok_or_else(||key.to_string()) } }
pub type Outcome = Result<Vec<Row>, String>;
pub struct Row {''' + row_model + '\n'.join(production) + r'''
fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let fields = line.split('|').map(|token| token.split_once('=').unwrap()).collect();
        for row in pipe_rupture_alignment(&Inputs(fields)).unwrap() {
            print!("{}", match row.status { Some(CheckStatus::UnverifiedBasis) => 'U', Some(CheckStatus::Info) => 'I', Some(CheckStatus::Warning) => 'W', None => panic!() });
        }
        println!();
    }
}
''')
subprocess.run(['rustc', '--edition', '2024', str(source), '-o', str(binary)], check=True, cwd=root)
submitted = ''.join('|'.join(f'{key}={value}' for key, value in zip(fields, case[1:-1])) + '\n' for case in cases)
actual = subprocess.check_output([binary], input=submitted, text=True).splitlines()
assert actual == [case[-1] for case in cases], actual
print(f'EN 1998-4 alignment: SQLite and extracted production Rust matched {len(cases)} cases')
