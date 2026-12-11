"""🛢️ Compare Part 20 variant codes using production Rust and SQLite."""
import csv,sqlite3,subprocess,tempfile
from pathlib import Path
root=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any';ticket=Path(__file__).parent
source=root/'🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs';fixture=root/'🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part20-installation-construction.tsv'
program='''#[path="SOURCE"] mod corrections;
fn main(){let f=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for l in f.lines().skip(1){let r:Vec<_>=l.split('\\t').collect();let mut v=vec![String::new();r[3].parse().unwrap()];v[0]=r[1].into();v[1]="1".into();for edit in r[4].split(';').filter(|s|!s.is_empty()){let (p,x)=edit.split_once('=').unwrap();v[p.parse::<usize>().unwrap()-1]=x.into();}let z=corrections::published_record_fields(20,r[1],&v,r[2].parse().unwrap());let outcome=match z{None=>"scope".into(),Some(v) if v.invalid.is_empty()=>"-".into(),Some(v)=>v.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")};println!("{}\\t{}",r[0],outcome);}}'''.replace('SOURCE',str(source))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi20-variants-',dir=generated) as work:
 p=Path(work);(p/'main.rs').write_text(program);subprocess.run(['rustc','--edition=2021',str(p/'main.rs'),'-o',str(p/'check')],check=True)
 observed=dict(line.split('\t',1) for line in subprocess.check_output([str(p/'check'),str(fixture)],text=True).splitlines())
 db=sqlite3.connect(':memory:');rows=list(csv.DictReader(fixture.open(),delimiter='\t'))
 def uint(s):
  try:
   if not s or not s.strip('+').isdigit():return 0
   return int(int(s)<=4294967295)
  except ValueError:return 0
 db.create_function('uint_value',1,uint)
 for row in rows:
  edits=dict(edit.split('=',1) for edit in row['edits'].split(';') if edit);value=edits.get('2','1').strip();date=int(row['date']);family=row['family']
  valid=db.execute('''SELECT uint_value(?) AND (CAST(? AS INTEGER) BETWEEN 1 AND CASE WHEN ?='300' AND ?>=201901 THEN 4 ELSE 3 END OR CAST(? AS INTEGER) BETWEEN 100 AND 999)''',(value,value,family,date,value)).fetchone()[0]
  active=date>=(201702 if family=='300' else 201901) and value!='';expected='scope' if not active else '-' if valid else '2'
  assert expected==row['expected']==observed[row['case']],(row,expected,observed[row['case']])
print(f'Actual Rust Part 20 dispatcher and SQLite agree on {len(rows)} variant vectors')
