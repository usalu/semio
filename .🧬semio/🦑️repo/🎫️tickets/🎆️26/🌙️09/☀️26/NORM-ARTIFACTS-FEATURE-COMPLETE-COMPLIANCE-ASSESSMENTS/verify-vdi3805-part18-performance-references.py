"""🌡️ Compare Part 18 performance reference checks using Rust and SQLite."""
import csv,sqlite3,subprocess,tempfile
from pathlib import Path
root=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any';ticket=Path(__file__).parent
source=root/'🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs';fixture=root/'🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part18-performance-references.tsv'
program='''#[path="SOURCE"] mod corrections;
fn main(){let f=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for l in f.lines().skip(1){let r:Vec<_>=l.split('\\t').collect();let mut v=vec![String::new();r[3].parse().unwrap()];v[0]=r[1].into();v[1]="1".into();for edit in r[4].split(';').filter(|s|!s.is_empty()){let (p,x)=edit.split_once('=').unwrap();v[p.parse::<usize>().unwrap()-1]=x.into();}let z=corrections::published_record_fields(18,r[1],&v,r[2].parse().unwrap());let outcome=match z{None=>"scope".into(),Some(v) if v.invalid.is_empty()=>"-".into(),Some(v)=>v.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")};println!("{}\\t{}",r[0],outcome);}}'''.replace('SOURCE',str(source))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi18-performance-',dir=generated) as work:
 p=Path(work);(p/'main.rs').write_text(program);subprocess.run(['rustc','--edition=2021',str(p/'main.rs'),'-o',str(p/'check')],check=True)
 observed=dict(line.split('\t',1) for line in subprocess.check_output([str(p/'check'),str(fixture)],text=True).splitlines())
 db=sqlite3.connect(':memory:');db.execute('CREATE TABLE fields(pos INTEGER PRIMARY KEY, value TEXT)')
 def integer(s):
  try:
   if not s or not s.strip('+').isdigit():return 0
   return int(int(s)<=4294967295)
  except ValueError:return 0
 db.create_function('integer_value',1,integer);rows=list(csv.DictReader(fixture.open(),delimiter='\t'))
 for row in rows:
  fields={1:row['family'],2:'1'}
  for edit in filter(None,row['edits'].split(';')):
   pos,value=edit.split('=',1);fields[int(pos)]=value.strip()
  db.execute('DELETE FROM fields');db.executemany('INSERT INTO fields VALUES (?,?)',fields.items())
  bad=[r[0] for r in db.execute('''SELECT pos FROM fields WHERE pos IN (22,23) AND value<>'' AND (NOT integer_value(value) OR CAST(value AS INTEGER) NOT BETWEEN 1 AND 99999) ORDER BY pos''')]
  active=any(fields.get(i,'') for i in [22,23]);expected='scope' if int(row['date'])<201610 or not active else ','.join(map(str,bad)) or '-'
  assert expected==row['expected']==observed[row['case']],(row,expected,observed[row['case']])
print(f'Actual Rust Part 18 dispatcher and SQLite agree on {len(rows)} performance-reference vectors')
valid=next(row for row in rows if row['case']=='valid')
values=['']*int(valid['count']);values[0]=valid['family'];values[1]='1'
for edit in valid['edits'].split(';'):
 pos,value=edit.split('=',1);values[int(pos)-1]=value
array='[]'
for value in values:array=db.execute("SELECT json_insert(?, '$[#]', ?)",(array,value)).fetchone()[0]
assert db.execute("SELECT json_extract(?, '$[10]'),json_extract(?, '$[21]'),json_extract(?, '$[22]'),json_array_length(?)",(array,array,array,array)).fetchone()==('', '1','99999',23)
print('SQLite JSON1 preserves sparse values at corrected positions 22 and 23')
