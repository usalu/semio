# 🌡️ Validate the production correction dispatcher against independently evaluated SQLite vectors.
import csv, sqlite3, subprocess, tempfile
from pathlib import Path
root=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'
ticket=Path(__file__).parent
source=root/'🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs'
fixture=root/'🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part27-module-connection.tsv'
rows=[r for r in csv.DictReader(fixture.open(),delimiter='\t') if r['family']=='710.03']
program='''#[path="SOURCE"] mod corrections;
fn main(){for l in std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap().lines().skip(1){let r:Vec<_>=l.split('\\t').collect();if r[3]!="710.03"{continue}let f:Vec<_>=r[4].split('|').map(str::to_string).collect();let out=match corrections::published_record_fields(r[1].parse().unwrap(),r[3],&f,r[2].parse().unwrap()){None=>"none".into(),Some(v)=>v.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")};println!("{}\\t{}",r[0],out)}}'''.replace('SOURCE',str(source))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi27-variant-',dir=generated) as work:
 p=Path(work);(p/'main.rs').write_text(program);subprocess.run(['rustc','--edition=2021','-Awarnings',str(p/'main.rs'),'-o',str(p/'witness')],check=True)
 actual=dict(l.split('\t',1) for l in subprocess.check_output([str(p/'witness'),str(fixture)],text=True).splitlines())
 db=sqlite3.connect(':memory:')
 for row in rows:
  f=(row['fields'].split('|')+['']*7)[:7]
  parts=db.execute('''SELECT CASE WHEN ?<>27 OR ?<202507 THEN 'none' ELSE trim(
  CASE WHEN ?<>'710.03' THEN '1,' ELSE '' END ||
  CASE WHEN ?='' OR ? GLOB '*[^0-9]*' OR CAST(? AS INTEGER) NOT BETWEEN 1 AND 99999 THEN '2,' ELSE '' END ||
  CASE WHEN ? NOT IN ('1','2','3','4','5','99') THEN '4,' ELSE '' END ||
  CASE WHEN ?='' OR ? GLOB '*[^0-9]*' OR CAST(? AS INTEGER)<1 OR CAST(? AS INTEGER)>2147483647 THEN '5,' ELSE '' END ||
  CASE WHEN ?='' OR ? GLOB '*[^0-9]*' OR CAST(? AS INTEGER)>2147483647 THEN '6,' ELSE '' END ||
  CASE WHEN ?<>'' AND NOT json_valid('['||?||']') THEN '7,' ELSE '' END, ',') END''',
  (int(row['sheet']),int(row['date']),f[0],f[1],f[1],f[1],f[3],f[4],f[4],f[4],f[4],f[5],f[5],f[5],f[6],f[6])).fetchone()[0]
  assert actual[row['case']]==parts==row['invalid'],(row,parts,actual[row['case']])
print(f'Actual Rust and SQLite agree on {len(rows)} connection-variant vectors')
