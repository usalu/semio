"""🧾 Compare Part 18 editor labels and TGA scope with independent SQLite witnesses."""
import csv,sqlite3,subprocess,tempfile
from pathlib import Path
root=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any';ticket=Path(__file__).parent
p=root/'🖐️handcrafted/🪟️windows/🧾️attributes/🦀️.rs';source=p.read_text();function='fn source_field_detail'+source.split('fn source_field_detail',1)[1].split('\nfn identity_rows',1)[0]
checks=root/'🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs'; labels=root/'🧪️tests/🧫️fixtures/part18-source-labels.tsv'; scope=root/'🧪️tests/🧫️fixtures/part18-tga-scope.tsv'
program='''#[path="CHECKS"] mod corrections;
'''.replace('CHECKS',str(checks))+function+'''
fn main(){let args:Vec<_>=std::env::args().collect();let f=std::fs::read_to_string(&args[1]).unwrap();for l in f.lines().skip(1){let r:Vec<_>=l.split('\\t').collect();let x=source_field_detail(r[0].parse().unwrap(),r[1],r[2].parse().unwrap(),r[3].parse().unwrap());let (en,de)=x.unwrap_or(("-","-"));println!("L\\t{}\\t{}",en,de);}let f=std::fs::read_to_string(&args[2]).unwrap();for l in f.lines().skip(1){let r:Vec<_>=l.split('\\t').collect();println!("S\\t{}",corrections::part18_tga_scope(r[0].parse().unwrap(),r[1],r[2].parse().unwrap()) as u8);}}
'''
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi18-source-labels-',dir=generated) as work:
 p=Path(work);(p/'main.rs').write_text(program);subprocess.run(['rustc','--edition=2021',str(p/'main.rs'),'-o',str(p/'check')],check=True)
 lines=[line.split('\t') for line in subprocess.check_output([str(p/'check'),str(labels),str(scope)],text=True).splitlines()]
 db=sqlite3.connect(':memory:'); label_rows=list(csv.DictReader(labels.open(),delimiter='\t')); scope_rows=list(csv.DictReader(scope.open(),delimiter='\t'))
 for row,observed in zip(label_rows,lines[:len(label_rows)]):
  expected=db.execute('SELECT ?,?',(row['en'],row['de'])).fetchone(); assert observed==['L',*expected],(row,observed)
 for row,observed in zip(scope_rows,lines[len(label_rows):]):
  actual=db.execute('SELECT ?=18 AND ?="800" AND ?>=201408',(int(row['sheet']),row['family'],int(row['date']))).fetchone()[0]
  assert actual==int(row['expected'])==int(observed[1]),(row,observed)
print(f'Actual Rust and SQLite agree on {len(label_rows)} label and {len(scope_rows)} TGA scope vectors')
