# 🌡️ Validate the actual collector correction dispatcher against neutral cases and SQLite.
import csv,sqlite3,subprocess,tempfile
from pathlib import Path
root=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any';ticket=Path(__file__).parent
source=root/'🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs';fixture=root/'🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part27-collector.tsv';rows=list(csv.DictReader(fixture.open(),delimiter='\t'))
program='''#[path="SOURCE"] mod corrections;
fn main(){for l in std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap().lines().skip(1){let r:Vec<_>=l.split('\\t').collect();let f:Vec<_>=r[4].split('|').map(str::to_string).collect();let out=match corrections::published_record_fields(r[1].parse().unwrap(),r[3],&f,r[2].parse().unwrap()){None=>"none".into(),Some(v)=>v.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")};println!("{}\\t{}",r[0],out)}}'''.replace('SOURCE',str(source))
g=ticket/'🗑️generated';g.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi27-collector-',dir=g) as work:
 p=Path(work);(p/'main.rs').write_text(program);subprocess.run(['rustc','--edition=2021','-Awarnings',str(p/'main.rs'),'-o',str(p/'witness')],check=True)
 actual=dict(l.split('\t',1) for l in subprocess.check_output([str(p/'witness'),str(fixture)],text=True).splitlines());db=sqlite3.connect(':memory:')
 for row in rows:
  f=(row['fields'].split('|')+['']*10)[:10]
  if int(row['sheet'])!=27 or int(row['date'])<202507: independent='none'
  else:
   bad=[]
   if f[0]!='710.31':bad.append(1)
   if not db.execute("SELECT ?<>'' AND ? NOT GLOB '*[^0-9]*' AND CAST(? AS INTEGER) BETWEEN 1 AND 2147483647",(f[1],f[1],f[1])).fetchone()[0]:bad.append(2)
   if f[2] not in ('1','2'):bad.append(3)
   for pos in range(4,9):
    value=f[pos-1]
    if value and not db.execute("SELECT json_valid('['||?||']')",(value,)).fetchone()[0]:bad.append(pos)
   if f[9] and f[9] not in ('0','1'):bad.append(10)
   independent=','.join(map(str,bad))
  assert actual[row['case']]==independent==row['invalid'],(row,independent,actual[row['case']])
print(f'Actual Rust and SQLite agree on {len(rows)} dated collector vectors')
