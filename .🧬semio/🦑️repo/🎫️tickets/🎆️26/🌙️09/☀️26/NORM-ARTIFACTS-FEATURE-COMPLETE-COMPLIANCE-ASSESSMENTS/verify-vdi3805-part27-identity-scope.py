# 🪪 Compare the actual identity conflict applicability with SQLite.
import csv,sqlite3,subprocess,tempfile
from pathlib import Path
root=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any';ticket=Path(__file__).parent
source=root/'🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs';fixture=root/'🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part27-identity-scope.tsv'
program='''#![allow(dead_code)]\n#[path="SOURCE"] mod corrections;
fn main(){let f=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for l in f.lines().skip(1){let r:Vec<_>=l.split('\\t').collect();println!("{}",corrections::part27_identity_scope(r[0].parse().unwrap(),r[1],r[2].parse().unwrap()) as u8);}}'''.replace('SOURCE',str(source))
g=ticket/'🗑️generated';g.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi27-identity-scope-',dir=g) as work:
 p=Path(work);(p/'main.rs').write_text(program);subprocess.run(['rustc','--edition=2021',str(p/'main.rs'),'-o',str(p/'check')],check=True);actual=subprocess.check_output([str(p/'check'),str(fixture)],text=True).splitlines();rows=list(csv.DictReader(fixture.open(),delimiter='\t'));db=sqlite3.connect(':memory:')
 for row,observed in zip(rows,actual):
  expected=db.execute('SELECT ?=27 AND ?="100" AND ?>=202507',(int(row['sheet']),row['family'],int(row['date']))).fetchone()[0]
  assert expected==int(row['expected'])==int(observed),(row,observed)
print(f'Actual Rust and SQLite agree on {len(rows)} identity-scope vectors')
