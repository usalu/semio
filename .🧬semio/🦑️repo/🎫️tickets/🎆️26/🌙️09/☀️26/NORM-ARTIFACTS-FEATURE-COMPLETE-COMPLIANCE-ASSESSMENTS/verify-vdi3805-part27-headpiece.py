# 🌡️ Compare the actual dated headpiece dispatcher with independent SQLite interpretations.
import csv,sqlite3,subprocess,tempfile
from pathlib import Path
root=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'
ticket=Path(__file__).parent
source=root/'🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs'
fixture=root/'🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part27-headpiece.tsv'
rows=list(csv.DictReader(fixture.open(),delimiter='\t'))
program='''#[path="SOURCE"] mod corrections;
fn main(){for l in std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap().lines().skip(1){let r:Vec<_>=l.split('\\t').collect();let f:Vec<_>=r[4].split('|').map(str::to_string).collect();let out=match corrections::published_record_fields(r[1].parse().unwrap(),r[3],&f,r[2].parse().unwrap()){None=>"none".into(),Some(v)=>v.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")};println!("{}\\t{}",r[0],out)}}'''.replace('SOURCE',str(source))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi27-headpiece-',dir=generated) as work:
 p=Path(work);(p/'main.rs').write_text(program);subprocess.run(['rustc','--edition=2021','-Awarnings',str(p/'main.rs'),'-o',str(p/'witness')],check=True)
 actual=dict(l.split('\t',1) for l in subprocess.check_output([str(p/'witness'),str(fixture)],text=True).splitlines())
 db=sqlite3.connect(':memory:')
 for row in rows:
  f=(row['fields'].split('|')+['']*6)[:6]
  parts=db.execute('''SELECT CASE WHEN ?<>27 OR ?<202507 THEN 'none' ELSE trim(
  CASE WHEN ?<>'710.32' THEN '1,' ELSE '' END ||
  CASE WHEN ?='' OR ? GLOB '*[^0-9]*' OR CAST(? AS INTEGER) NOT BETWEEN 1 AND 2147483647 THEN '2,' ELSE '' END ||
  CASE WHEN ? NOT IN ('1','2') THEN '3,' ELSE '' END ||
  CASE WHEN ?<>'' AND (NOT json_valid('['||?||']') OR json_type('['||?||']','$[0]')<>'integer') THEN '4,' ELSE '' END ||
  CASE WHEN ?<>'' AND (NOT json_valid('['||?||']') OR json_type('['||?||']','$[0]')<>'integer') THEN '5,' ELSE '' END ||
  CASE WHEN ?<>'' AND NOT json_valid('['||?||']') THEN '6,' ELSE '' END, ',') END''',
  (int(row['sheet']),int(row['date']),f[0],f[1],f[1],f[1],f[2],f[3],f[3],f[3],f[4],f[4],f[4],f[5],f[5])).fetchone()[0]
  assert actual[row['case']]==parts==row['invalid'],(row,parts,actual[row['case']])
print(f'Actual Rust and SQLite agree on {len(rows)} dated headpiece vectors')
