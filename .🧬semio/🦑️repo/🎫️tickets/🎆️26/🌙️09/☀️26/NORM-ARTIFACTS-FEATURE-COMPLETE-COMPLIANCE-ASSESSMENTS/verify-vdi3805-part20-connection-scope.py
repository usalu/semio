"""🔌 Compare Part 20 connection guidance scope with SQLite and the published code fixture."""
import csv,sqlite3,subprocess,tempfile
from pathlib import Path
root=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any';ticket=Path(__file__).parent
source=root/'🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs';base=root/'🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures';fixture=base/'part20-connection-scope.tsv';codes=base/'part20-connection-designations.tsv';report=(root/'🧬️schema/💡️inferences/🧱️sheet-checks/🦀️.rs').read_text()
program='''#![allow(dead_code)]\n#[path="SOURCE"] mod corrections;
fn main(){let f=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for l in f.lines().skip(1){let r:Vec<_>=l.split('\\t').collect();println!("{}",corrections::part20_connection_scope(r[0].parse().unwrap(),r[1],r[2].parse().unwrap()) as u8);}}'''.replace('SOURCE',str(source))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi20-connections-',dir=generated) as work:
 p=Path(work);(p/'main.rs').write_text(program);subprocess.run(['rustc','--edition=2021',str(p/'main.rs'),'-o',str(p/'check')],check=True)
 observed=subprocess.check_output([str(p/'check'),str(fixture)],text=True).splitlines();db=sqlite3.connect(':memory:');rows=list(csv.DictReader(fixture.open(),delimiter='\t'));code_rows=list(csv.DictReader(codes.open(),delimiter='\t'))
 for row,actual in zip(rows,observed):
  oracle=db.execute('SELECT ?=20 AND ?="970.01" AND ?>=201901',(int(row['sheet']),row['family'],int(row['date']))).fetchone()[0]
  assert oracle==int(row['expected'])==int(actual),(row,actual)
 for row in code_rows:
  assert db.execute('SELECT instr(?,?)>0 AND instr(?,?)>0 AND instr(?,?)>0',(report,row['code'],report,row['en'],report,row['de'])).fetchone()[0],row
print(f'Actual Rust and SQLite agree on {len(rows)} connection-scope and {len(code_rows)} designation vectors')
