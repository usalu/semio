# 🚽 Compare the production Rust dispatcher with an independent SQLite interpretation.
import csv
from pathlib import Path
import sqlite3
import subprocess
import sys

root = Path.cwd() / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'
ticket = Path(__file__).parent
gen = ticket / '🗑️generated/vdi-part20-insulation'
gen.mkdir(parents=True, exist_ok=True)
source = root / '🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs'
fixture = root / '🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part20-insulation.tsv'
program = '''#[path="SOURCE"] mod corrections;
fn main(){let file=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for line in file.lines().skip(1){let row:Vec<_>=line.split('\\t').collect();let mut fields=vec![String::new();row[3].parse().unwrap()];fields[0]=row[1].into();fields[1]="1".into();for edit in row[4].split(';').filter(|s|!s.is_empty()){let (pos,value)=edit.split_once('=').unwrap();fields[pos.parse::<usize>().unwrap()-1]=value.into();}let result=corrections::published_record_fields(20,row[1],&fields,row[2].parse().unwrap());let outcome=match result{None=>"scope".into(),Some(v) if v.invalid.is_empty()=>"-".into(),Some(v)=>v.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")};println!("{}\\t{}",row[0],outcome);}}'''.replace('SOURCE', str(source))
(gen / 'witness.rs').write_text(program)
subprocess.run([sys.argv[1], '--edition=2021', str(gen / 'witness.rs'), '-o', str(gen / 'witness')], check=True)
actual = dict(line.split('\t', 1) for line in subprocess.check_output([str(gen / 'witness'), str(fixture)], text=True).splitlines())
db=sqlite3.connect(':memory:')
db.execute('CREATE TABLE sample (name TEXT, family TEXT, date INTEGER, f2 TEXT, f3 TEXT, f4 TEXT, f6 TEXT, f7 TEXT, f10 TEXT, expected TEXT) STRICT')
with fixture.open() as stream:
 for row in csv.DictReader(stream,delimiter='\t'):
  fields=['']*int(row['count']);fields[0],fields[1]=row['family'],'1'
  for edit in filter(None,row['edits'].split(';')):
   pos,value=edit.split('=',1);fields[int(pos)-1]=value.strip()
  fields+=['']*10
  db.execute('INSERT INTO sample VALUES (?,?,?,?,?,?,?,?,?,?)',(row['case'],row['family'],int(row['date']),*(fields[i-1] for i in (2,3,4,6,7,10)),row['expected']))
query="""SELECT name,expected,CASE WHEN date<201901 OR family NOT IN ('710.15','710.41') THEN 'scope' ELSE coalesce(nullif(trim(
(CASE WHEN f2='' OR f2 GLOB '*[^0-9]*' OR CAST(f2 AS INTEGER) NOT BETWEEN 1 AND 2147483647 THEN '2,' ELSE '' END)||
(CASE WHEN family='710.15' AND f3<>'' AND f3 NOT IN ('1','2','3','4','5','99') THEN '3,' ELSE '' END)||
(CASE WHEN family='710.15' AND f3='99' AND f4='' THEN '4,' WHEN family='710.41' AND f4<>'' AND NOT json_valid('['||f4||']') THEN '4,' ELSE '' END)||
(CASE WHEN family='710.15' AND f6<>'' AND NOT json_valid('['||f6||']') THEN '6,' ELSE '' END)||
(CASE WHEN family='710.15' AND f7<>'' AND NOT json_valid('['||f7||']') THEN '7,' ELSE '' END)||
(CASE WHEN family='710.15' AND f10<>'' AND f10 NOT IN ('0','1') THEN '10,' ELSE '' END),','),''),'-') END FROM sample"""
for name,expected,witness in db.execute(query):
 assert expected==witness==actual[name],(name,expected,witness,actual[name])
print(f'Production Rust and SQLite agree on {len(actual)} Part 20 vectors')
